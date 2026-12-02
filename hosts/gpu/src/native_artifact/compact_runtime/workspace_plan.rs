//! Size an optional bounded workspace from the compact compiler's F64
//! allocation graph and the current call's input descriptors.
use super::{INVALID, WorkspaceRequirements};
use std::collections::BTreeMap;

pub enum F64WorkspaceStep {
    Copy(usize),
    Product(usize, usize),
    Broadcast(usize, usize),
}

pub struct F64ProductPlacement {
    pub operands: [usize; 2],
    pub output: usize,
    /// Optional shared dimension ordinal, inclusive minimum, inclusive maximum.
    pub axes: [(Option<u32>, usize, Option<usize>); 2],
    /// A physical intermediate names a private color. In a fused product
    /// epilogue all preceding operations are SSA cells and only the final
    /// operation materializes a result.
    pub scratch: Option<usize>,
}

pub struct F64StackPlan<'a> {
    pub tier_bytes: usize,
    pub slots: usize,
    /// Canonical value, packet word offset, and any exact source geometry.
    pub inputs: &'a [(usize, usize, Option<[usize; 2]>)],
    /// Source-ordered product and any compiler-proved pointwise epilogue.
    pub products: &'a [F64ProductPlacement],
}

pub struct F64WorkspacePlan<'a> {
    /// Value, input packet word offset, and whether the port is a matrix.
    pub inputs: &'a [(usize, usize, bool)],
    /// Source instruction, output value, and the conservative materialization.
    pub steps: &'a [(usize, usize, F64WorkspaceStep)],
    pub automatic: Option<F64StackPlan<'a>>,
}

type Shapes = BTreeMap<usize, [usize; 2]>;

fn input_shape(input: &[u64], at: usize, check_span: bool) -> Result<[usize; 2], u64> {
    let descriptor = input
        .get(at..)
        .and_then(|words| words.first_chunk::<5>())
        .ok_or(INVALID)?;
    let [data, len, capacity, rows, columns] = descriptor.map(usize::try_from);
    let (rows, columns, cells) = (
        rows.map_err(|_| INVALID)?,
        columns.map_err(|_| INVALID)?,
        len.map_err(|_| INVALID)?,
    );
    if rows.checked_mul(columns) != Some(cells) || cells > capacity.map_err(|_| INVALID)? {
        return Err(INVALID);
    }
    if check_span {
        let address = data.map_err(|_| INVALID)?;
        let bytes = cells.checked_mul(size_of::<f64>()).ok_or(INVALID)?;
        if bytes > isize::MAX as usize
            || address % align_of::<f64>() != 0
            || (cells != 0 && address == 0)
            || address.checked_add(bytes).is_none()
        {
            return Err(INVALID);
        }
    }
    Ok([rows, columns])
}

fn broadcast_axis(a: usize, b: usize) -> Result<usize, u64> {
    let extent = if a == 1 {
        b
    } else if b == 1 || b == a {
        a
    } else {
        return Err(INVALID);
    };
    u32::try_from(extent).map_err(|_| INVALID)?;
    Ok(extent)
}

impl F64StackPlan<'_> {
    fn result_shape(&self, input: &[u64], source: &F64WorkspacePlan<'_>) -> Option<[usize; 2]> {
        let ports: BTreeMap<_, _> = source
            .inputs
            .iter()
            .map(|&(id, offset, matrix)| (id, (offset, matrix)))
            .collect();
        let ops: BTreeMap<_, _> = source.steps.iter().map(|(_, id, op)| (*id, op)).collect();
        let mut shapes = BTreeMap::new();
        for &(id, offset, exact) in self.inputs {
            let &(source_offset, matrix) = ports.get(&id)?;
            if source_offset != offset {
                return None;
            }
            let shape = if matrix {
                input_shape(input, offset, true).ok()?
            } else {
                input.get(offset)?;
                [1, 1]
            };
            if exact.is_some_and(|fixed| fixed != shape) {
                return None;
            }
            shapes.insert(id, (shape, matrix));
        }
        let mut capacities = vec![0; self.slots];
        let mut result = None;
        for product in self.products {
            let (left, lhs_matrix) = *shapes.get(&product.operands[0])?;
            let (right, rhs_matrix) = *shapes.get(&product.operands[1])?;
            let shape = match ops.get(&product.output)? {
                F64WorkspaceStep::Product(_, _)
                    if lhs_matrix && rhs_matrix && left[1] == right[0] =>
                {
                    [left[0], right[1]]
                }
                F64WorkspaceStep::Broadcast(_, _) => {
                    let out = [
                        broadcast_axis(left[0], right[0]).ok()?,
                        broadcast_axis(left[1], right[1]).ok()?,
                    ];
                    // A scalar is an inline word, including when an axis has
                    // extent zero. A singleton matrix is still a matrix.
                    if lhs_matrix && left != out || rhs_matrix && right != out {
                        return None;
                    }
                    out
                }
                _ => return None,
            };
            let [rows, columns] = shape;
            let bytes = rows.checked_mul(columns)?.checked_mul(size_of::<f64>())?;
            if bytes > isize::MAX as usize {
                return None;
            }
            for (extent, (_, minimum, maximum)) in shape.into_iter().zip(product.axes) {
                if extent < minimum || maximum.is_some_and(|n| extent > n) {
                    return None;
                }
            }
            let [a, b] = product.axes;
            if a.0.is_some() && a.0 == b.0 && rows != columns {
                return None;
            }
            if let Some(slot) = product.scratch {
                let capacity = capacities.get_mut(slot)?;
                *capacity = (*capacity).max(bytes);
            } else {
                result = Some(shape);
            }
            shapes.insert(product.output, (shape, true));
        }
        let stack_bytes = capacities
            .into_iter()
            .try_fold(0usize, usize::checked_add)?;
        if stack_bytes > self.tier_bytes {
            return None;
        }
        result
    }
}

impl F64WorkspacePlan<'_> {
    /// Return the successful entry's storage bound for the supplied descriptor
    /// packet. The query reads no matrix cells. Compiler-owned stack scratch
    /// consumes no caller payload or owner records.
    pub fn requirements(&self, input: &[u64]) -> Result<WorkspaceRequirements, u64> {
        let mut requirements = WorkspaceRequirements::default();
        if let Some([r, c]) = self
            .automatic
            .as_ref()
            .and_then(|plan| plan.result_shape(input, self))
        {
            requirements.require_f64_matrix(r, c)?;
            return Ok(requirements);
        }
        let mut shapes = Shapes::new();
        for &(id, offset, matrix) in self.inputs {
            let shape = if matrix {
                input_shape(input, offset, false)?
            } else {
                input.get(offset).ok_or(INVALID)?;
                [1, 1]
            };
            if shapes.insert(id, shape).is_some() {
                return Err(INVALID);
            }
        }
        for (_, output, step) in self.steps {
            let get = |id: &usize| shapes.get(id).copied().ok_or(INVALID);
            let shape = match step {
                F64WorkspaceStep::Copy(src) => get(src)?,
                F64WorkspaceStep::Product(lhs, rhs) => {
                    requirements.require_f64_product(get(lhs)?, get(rhs)?)?
                }
                F64WorkspaceStep::Broadcast(lhs, rhs) => {
                    let (a, b) = (get(lhs)?, get(rhs)?);
                    let axis = [broadcast_axis(a[0], b[0])?, broadcast_axis(a[1], b[1])?];
                    requirements.require_f64_matrix(axis[0], axis[1])?;
                    axis
                }
            };
            if shapes.insert(*output, shape).is_some() {
                return Err(INVALID);
            }
        }
        Ok(requirements)
    }
}
