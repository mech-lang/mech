//! Exact column spans of a source-proved, runtime-selected row.
use super::*;
use crate::native_artifact::program::{
    codegen::numeric_map::fixed_geometry,
    prepare::numeric_phase::masks::{Axis, Comparison, Mask},
};
use NativeScalarOp::{U64Add, U64Eq, U64Ge, U64Gt, U64Le, U64Lt, U64Ne, U64Sub};

#[derive(PartialEq, Eq)]
struct RowIndex {
    index: Index,
    limit: u64,
    pitch: u64,
    relative: Option<RelativeRow>,
}

#[derive(PartialEq, Eq)]
struct RelativeRow {
    minimum: u64,
    maximum: u64,
    byte_offset: i64,
}

impl RowIndex {
    fn new(index: &Index, limit: u64, pitch: u64) -> Self {
        Self {
            index: index.clone(),
            limit,
            pitch,
            relative: RelativeRow::derive(index, limit, pitch),
        }
    }
}

impl RelativeRow {
    /// A single checked shift of the row coordinate. Admitting the shifted
    /// result to 1..=limit also proves the original U64 operation succeeds.
    fn derive(index: &Index, limit: u64, pitch: u64) -> Option<Self> {
        let delta = match &index.expr {
            Expr::Coordinate(1) => 0,
            Expr::Binary { op, left, right } if matches!(left.expr, Expr::Coordinate(1)) => {
                let Expr::Constant(amount) = right.expr else { return None };
                let amount = i64::try_from(amount).ok()?;
                match op {
                    U64Add => amount,
                    U64Sub => -amount,
                    _ => return None,
                }
            }
            _ => return None,
        };
        let minimum = (-delta.min(0)) as u64;
        let maximum = u64::try_from(i128::from(limit.checked_sub(1)?) - i128::from(delta)).ok()?;
        let byte_offset = delta.checked_mul(i64::try_from(pitch).ok()?)?;
        Some(Self { minimum, maximum, byte_offset })
    }
}

struct Read {
    matrix: usize,
    row: Option<RowIndex>,
    column: [i32; 2],
}

impl Read {
    fn derive(operand: &Operand, [start, count]: [u64; 2], geometry: &[[u64; 3]]) -> Option<Self> {
        let [cells, rows, columns] = geometry[operand.matrix];
        let (index, extent, row) = match operand.indices.as_slice() {
            [y, x] if !y.dependencies[0] => {
                let row = RowIndex::new(y, rows, columns * 8);
                (Some(x), columns, Some(row))
            }
            [linear] if rows == 1 || columns == 1 => {
                if linear.dependencies[0] {
                    (Some(linear), cells, None)
                } else {
                    let row = RowIndex::new(linear, cells, 8);
                    (None, cells, Some(row))
                }
            }
            _ => return None,
        };
        let column = if let Some(index) = index {
            let [first, step] = fixed_rows::span(index, 0, [start, count], extent, None)?;
            i32::try_from((first + step * (count - 1)).checked_mul(8)?).ok()?;
            [(first * 8) as i32, (step * 8) as i32]
        } else {
            [0, 0]
        };
        Some(Self {
            matrix: operand.matrix,
            row,
            column,
        })
    }
}

struct Span {
    path: usize,
    start: u64,
    count: u64,
    reads: Vec<Read>,
}

pub(in crate::native_artifact::program::codegen) struct Recipe {
    paths: Vec<CellPath>,
    spans: Vec<Span>,
    geometry: Vec<[u64; 3]>,
    rows: u64,
    row_interval: [u64; 2],
    columns: u64,
    selector: u32,
}

fn compares(op: NativeScalarOp, left: u64, right: u64) -> Option<bool> {
    Some(match op {
        U64Eq => left == right,
        U64Ne => left != right,
        U64Lt => left < right,
        U64Le => left <= right,
        U64Gt => left > right,
        U64Ge => left >= right,
        _ => return None,
    })
}

// Exact spans have a non-null base and a non-wrapping end. A single
// unsigned interval rejects zero and every base that would overflow.
fn span_fits(b: &mut FunctionBuilder<'_>, base: Value, bytes: u64) -> Value {
    let before = b.ins().iadd_imm(base, -1);
    b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, before, (u64::MAX - bytes - 1) as i64)
}

fn exact_words(
    b: &mut FunctionBuilder<'_>,
    values: [Value; 3],
    expected: [u64; 3],
) -> Value {
    let [first, second, third] = core::array::from_fn(|i| {
        b.ins().bxor_imm(values[i], expected[i] as i64)
    });
    let differences = b.ins().bor(first, second);
    let any = b.ins().bor(differences, third);
    b.ins().icmp_imm(IntCC::Equal, any, 0)
}

impl Recipe {
    pub(in crate::native_artifact::program::codegen) fn derive(
        plan: &Plan,
        region: &Region,
        mask: &Mask,
    ) -> Option<Self> {
        if !mask.rectangular()
            || mask.axis() != Axis::Row
            || mask.comparison() != Comparison::Eq
            || region.transpose.is_some()
            || mask.columns() > fixed_rows::NODE_BUDGET
        {
            return None;
        }
        let [1, _, rows] = region.rectangle.as_ref()?.fixed()? else {
            return None;
        };
        if rows != mask.rows() || rows.checked_mul(mask.columns())? > isize::MAX as u64 / 8 {
            return None;
        }
        let recipe = CellProgram::derive(plan, region)?;
        let constants: BTreeMap<_, _> = plan
            .constants()
            .iter()
            .filter_map(|item| {
                let mech_core::ValueData::U64(value) = item.constant().data() else {
                    return None;
                };
                Some((item.value().get(), *value))
            })
            .collect();
        let geometry = region
            .matrices
            .iter()
            .map(|matrix| {
                let shape = fixed_geometry(
                    plan.values()
                        .get(matrix.value as usize)?
                        .definition()
                        .body(),
                )?;
                (matrix.width == 8 && shape[0] > 0 && shape[0] <= isize::MAX as u64 / 8)
                    .then_some(shape)
            })
            .collect::<Option<Vec<_>>>()?;
        let mut spans: Vec<Span> = Vec::new();
        for column in 1..=mask.columns() {
            let mut selected = None;
            for (at, path) in recipe.paths.iter().enumerate() {
                let mut active = true;
                for predicate in &path.predicates {
                    active &= match predicate.axis {
                        0 => compares(predicate.op, column, *constants.get(&predicate.bound)?)?,
                        1 if predicate.bound == mask.bound() => compares(predicate.op, 1, 1)?,
                        _ => return None,
                    };
                }
                if active && selected.replace(at).is_some() {
                    return None;
                }
            }
            let path = selected?;
            if let Some(previous) = spans.last_mut()
                && previous.path == path
            {
                previous.count += 1;
            } else {
                spans.push(Span {
                    path,
                    start: column,
                    count: 1,
                    reads: Vec::new(),
                });
            }
        }
        let mut cost = 0;
        for span in &mut spans {
            let path = &recipe.paths[span.path];
            cost += span.count.div_ceil(2) * (path.values.len() as u64 + 4);
            if cost > fixed_rows::NODE_BUDGET {
                return None;
            }
            span.reads = path
                .reads
                .iter()
                .map(|read| Read::derive(read, [span.start, span.count], &geometry))
                .collect::<Option<Vec<_>>>()?;
        }
        let mut minimum = 0;
        let mut maximum = rows.checked_sub(1)?;
        for read in spans.iter().flat_map(|span| &span.reads) {
            if let Some(relative) = read.row.as_ref().and_then(|row| row.relative.as_ref()) {
                minimum = minimum.max(relative.minimum);
                maximum = maximum.min(relative.maximum);
            }
        }
        if minimum > maximum {
            return None;
        }
        Some(Self {
            paths: recipe.paths,
            spans,
            geometry,
            rows,
            row_interval: [minimum, maximum],
            columns: mask.columns(),
            selector: mask.bound(),
        })
    }

    /// An active result can be replayed after its row is overwritten
    /// when its inputs are on other rows. An identity span stores exactly
    /// the bits already present. No active path can read those new words.
    pub(in crate::native_artifact::program::codegen) fn replayable_in_place(
        &self,
        matrix: usize,
    ) -> bool {
        let Some(&geometry) = self.geometry.get(matrix) else { return false };
        if geometry != [self.rows * self.columns, self.rows, self.columns] {
            return false;
        }
        let pitch = self.columns * 8;
        self.spans.iter().all(|span| {
            let path = &self.paths[span.path];
            let identity = matches!(path.values.as_slice(), [CellValue::Read(0)])
                && path.result == 0 && span.reads.len() == 1;
            span.reads.iter().filter(|read| read.matrix == matrix).all(|read| {
                let Some(axis) = &read.row else { return false };
                let Some(relative) = &axis.relative else { return false };
                axis.pitch == pitch && (relative.byte_offset != 0
                    || identity && read.column[0] as u64 == (span.start - 1) * 8
                        && (span.count == 1 || read.column[1] == 8))
            })
        })
    }

    pub(in crate::native_artifact::program::codegen) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        plan: &Plan,
        captures: &BTreeMap<u32, Value>,
        views: &[[Value; 4]],
        [first, count]: [Value; 2],
        [output, bytes]: [Value; 2],
        in_place: Option<(usize, Value)>,
        decline: Block,
    ) -> Result<(), NativeCompileError> {
        let row = captures[&self.selector];
        let ordinal = b.ins().iadd_imm(row, -1);
        // The one unsigned range covers every proved shifted row. Wrapping
        // selectors below its start also land outside the admitted interval.
        let [minimum, maximum] = self.row_interval;
        let in_interval = b.ins().iadd_imm(ordinal, -(minimum as i64));
        let row_valid = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual, in_interval, (maximum - minimum) as i64,
        );
        let output_bytes = self.rows * self.columns * 8;
        let exact = exact_words(b, [first, count, bytes], [1, self.columns, output_bytes]);
        let geometry = b.ins().band(row_valid, exact);
        let span_valid = span_fits(b, output, output_bytes);
        let admitted = b.ins().band(geometry, span_valid);
        require(b, admitted, decline);

        // A proved replay can use its own exact bank. Other inputs must
        // be disjoint from the destination even if they have borrowed views.
        for (matrix, (&[pointer, cells, rows, columns], expected))
            in views.iter().zip(&self.geometry).enumerate()
        {
            let input_bytes = expected[0] * 8;
            let admitted = exact_words(b, [cells, rows, columns], *expected);
            let fits = span_fits(b, pointer, input_bytes);
            let distance = b.ins().isub(pointer, output);
            // For two admitted spans, the wrapping distance must leave the
            // output's size in one direction and the input's in the other.
            let outside = b.ins().iadd_imm(distance, -(output_bytes as i64));
            let limit = (output_bytes + input_bytes).wrapping_neg();
            let mut disjoint = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, outside, limit as i64);
            if let Some((_, reuse)) = in_place.filter(|(base, _)| *base == matrix) {
                let same = b.ins().icmp_imm(IntCC::Equal, distance, 0);
                let replayable = b.ins().band(same, reuse);
                disjoint = b.ins().bor(disjoint, replayable);
            }
            let safe = b.ins().band(fits, disjoint);
            let valid = b.ins().band(admitted, safe);
            require(b, valid, decline);
        }

        let arithmetic = b.create_block();
        b.append_block_param(arithmetic, types::I64);
        let context = Context {
            plan,
            captures,
            slow: decline,
            arithmetic,
            maximum: None,
            loops: std::cell::RefCell::new(Vec::new()),
        };
        let zero = b.ins().iconst(types::I64, 0);
        let mut origins: Vec<(&Read, Value)> = Vec::new();
        let mut row_offsets = BTreeMap::new();
        let mut bases = Vec::new();
        for span in &self.spans {
            let mut inputs = Vec::new();
            for read in &span.reads {
                if let Some((_, base)) = origins
                    .iter()
                    .find(|(earlier, _)| earlier.matrix == read.matrix && earlier.row == read.row)
                {
                    inputs.push(*base);
                    continue;
                }
                let mut base = views[read.matrix][0];
                if let Some(axis) = &read.row {
                    let displacement = if let Some(relative) = &axis.relative {
                        let current = *row_offsets.entry(axis.pitch)
                            .or_insert_with(|| b.ins().imul_imm(ordinal, axis.pitch as i64));
                        // Combine the word offsets before forming the address.
                        // The admitted interval puts the sum in the input span.
                        b.ins().iadd_imm(current, relative.byte_offset)
                    } else {
                        let y = streams::expression(b, &context, &axis.index, [zero, row])?;
                        let physical = b.ins().iadd_imm(y, -1);
                        let valid = b.ins().icmp_imm(
                            IntCC::UnsignedLessThan, physical, axis.limit as i64,
                        );
                        require(b, valid, decline);
                        b.ins().imul_imm(physical, axis.pitch as i64)
                    };
                    base = b.ins().iadd(base, displacement);
                }
                origins.push((read, base));
                inputs.push(base);
            }
            bases.push(inputs);
        }

        let output_pitch = self.columns * 8;
        let displacement = row_offsets.get(&output_pitch).copied()
            .unwrap_or_else(|| b.ins().imul_imm(ordinal, output_pitch as i64));
        let target = b.ins().iadd(output, displacement);
        let masks = ResultMasks::new(b);
        let mut loaded = BTreeMap::new();
        for (span, inputs) in self.spans.iter().zip(bases) {
            let path = &self.paths[span.path];
            for at in (0..span.count).step_by(2) {
                let vector = at + 1 < span.count;
                let value = evaluate(b, context.captures, path, vector, |b, index| {
                    let [first, step] = span.reads[index].column;
                    let offset = first + step * at as i32;
                    let packed = vector && step == 8;
                    let base = inputs[index];
                    let fetched = *loaded.entry((base, offset, packed)).or_insert_with(|| {
                        let ty = if packed { types::F64X2 } else { types::F64 };
                        b.ins().load(ty, MemFlags::new(), base, offset)
                    });
                    if vector && !packed {
                        b.ins().splat(types::F64X2, fetched)
                    } else {
                        fetched
                    }
                })?;
                masks.push(b, value, vector);
                b.ins().store(
                    MemFlags::new(),
                    value,
                    target,
                    ((span.start - 1 + at) * 8) as i32,
                );
            }
        }
        masks.validate(b, decline);
        let done = b.create_block();
        b.ins().jump(done, &[]);
        b.switch_to_block(arithmetic);
        b.ins().jump(decline, &[]);
        b.switch_to_block(done);
        Ok(())
    }
}
