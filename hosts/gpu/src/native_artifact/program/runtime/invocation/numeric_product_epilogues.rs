//! One checked source-closed product/cell-expression or producer/sum loan. No intermediate
//! canonical matrix owner exists; only the final initialized bank publishes.
use super::numeric_binary::{cells, dims, fits};
use super::{Error, Invocation, invalid};
use crate::native_artifact::iteration_abi::Progress;
use crate::native_artifact::program::{
    prepare::{
        numeric_binary::Kind,
        numeric_product_epilogues::{
            InputValidation, MAX_INPUTS, MAX_NODES, PRODUCT_TILE_ROWS, Source, Step,
        },
    },
    protocol::{
        GlobalHelper,
        abi::{NumericBinaryFrame, NumericProductFrame},
    },
};
use mech_core::{
    ManagedMemoryReservation, ManagedNodeReservation, ShapeInstance, Value,
    snapshot::F64Bits,
};
use mech_engine::native_artifact::NativeScalarKind;

const ALIAS_BYTE_WORK: u64 = 4;
const COMPUTE_CREDIT: u64 = 3;

// Old epilogues retain only their immutable leaves. A product tree also
// owns disjoint initialized storage for the right product and the left tile.
enum InputOwners {
    Leaves { _inputs: Vec<Option<Value>> },
    Tiles(Box<TileStorage>),
}
/// Admit a whole left product if the extra bank fits within the space of the
/// already required right product and both live memory budgets. A rejected
/// growth leaves the original tile and its reservation available.
fn tree_scratch_length(
    base: (usize, usize),
    rows: u64,
    inner: u64,
    live_bytes: u64,
    cap: Option<u64>,
    reservation: &mut ManagedMemoryReservation,
) -> Result<usize, mech_core::MemoryRuntimeError> {
    let (right_cells, tiled_length) = base;
    let expanded = || {
        let full_left = usize::try_from(rows.checked_mul(inner)?).ok()?;
        let length = right_cells.checked_add(full_left)?;
        let added = length.checked_sub(tiled_length)?;
        if added == 0 || added > right_cells {
            return None;
        }
        core::alloc::Layout::array::<F64Bits>(length).ok()?;
        let added_bytes = u64::try_from(added).ok()?.checked_mul(size_of::<F64Bits>() as u64)?;
        let bytes = reservation.capacity_bytes().checked_add(added_bytes)?;
        fits(live_bytes.checked_add(bytes)?, cap).then_some((length, bytes))
    };
    let Some((length, bytes)) = expanded() else {
        return Ok(tiled_length);
    };
    match reservation.resize_capacity(bytes) {
        Ok(()) => Ok(length),
        Err(mech_core::MemoryRuntimeError::BudgetExceeded { .. }) => Ok(tiled_length),
        Err(error) => Err(error),
    }
}

#[cfg(all(test, feature = "canonical-native-program"))]
#[test]
fn numeric_product_tiles_whole_schedule_preserves_a_tight_memory_reservation() {
    use mech_core::ManagedMemoryBudget;
    // Four rows fit in the old tile; four more need 8 * 8 bytes.
    let base = (10, 18);
    for (limit, cap, rows, inner, expected, bytes) in [
        (164, Some(184), 8, 2, 26, 164),
        (163, Some(184), 8, 2, 18, 100),
        (164, Some(183), 8, 2, 18, 100),
        (164, None, 8, 2, 18, 100),
        (1000, Some(1000), 10, 2, 18, 100),
        (1000, Some(1000), u64::MAX, 2, 18, 100),
    ] {
        let memory = ManagedMemoryBudget::new(limit);
        let mut reservation = memory.reserve_capacity(100).unwrap();
        let chosen = tree_scratch_length(base, rows, inner, 20, cap, &mut reservation).unwrap();
        assert_eq!((chosen, reservation.capacity_bytes(), memory.used_bytes()), (expected, bytes, bytes));
        drop(reservation);
        assert_eq!(memory.used_bytes(), 0);
    }
}

struct TileStorage {
    _inputs: Vec<Option<Value>>,
    cells: Box<[F64Bits]>,
    right_cells: usize,
}
impl TileStorage {
    fn operands(&self) -> [u64; 2] {
        let (right, left) = self.cells.split_at(self.right_cells);
        [left.as_ptr() as u64, right.as_ptr() as u64]
    }
}
pub(in crate::native_artifact::program::runtime) struct SingleLoan {
    pub frame: NumericProductFrame,
    issued: NumericProductFrame,
    site: usize,
    output: u32,
    epoch: u64,
    inputs: InputOwners,
    cells: Vec<F64Bits>,
    shape: ShapeInstance,
    reservation: ManagedMemoryReservation,
    _nodes: ManagedNodeReservation,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact::program::runtime) struct ProductGeometry {
    pub(super) axes: [u64; 3],
    pub(super) count: u64,
    pub(super) shape: Option<ShapeInstance>,
    pub(super) modes: [u64; MAX_INPUTS],
    pub(super) scratch: Option<(usize, usize)>,
    pub(super) compute: u64,
    pub(super) comparison: u64,
    pub(super) temporary: u64,
    pub(super) nodes: u64,
    pub(super) cloned: u64,
    pub(super) max_output: u64,
    pub(super) max_elements: u64,
    pub(super) credit: u64,
}
#[path = "numeric_product_geometry.rs"]
mod geometry;
pub(in crate::native_artifact) use geometry::ProductGeometries;
// The invocation retains its original one-pointer pending lane. The large
// multi-output state is boxed only when that strategy is actually selected.
pub(in crate::native_artifact::program::runtime) enum Loan {
    Single(SingleLoan),
    Pack(Box<super::numeric_product_packs::Loan>),
}
impl Loan {
    pub(super) fn finish_tag(&self) -> GlobalHelper {
        match self {
            Self::Single(_) => GlobalHelper::NumericProductFinish,
            Self::Pack(_) => GlobalHelper::NumericProductPackFinish,
        }
    }
}

fn source_dims(source: Source, external: &[[usize; 2]], nodes: &[[usize; 2]]) -> [usize; 2] {
    match source {
        Source::External(at) => external[at],
        Source::Node(at) => nodes[at],
    }
}
impl crate::native_artifact::program::prepare::ProgramMetadata {
    pub(in crate::native_artifact::program::runtime) fn derive_product_geometry(
        &self,
        recipe: &crate::native_artifact::program::prepare::numeric_product_epilogues::Candidate,
        external_dims: [[usize; 2]; MAX_INPUTS],
        external_bytes: [u64; MAX_INPUTS],
        materialize_shape: bool,
    ) -> Option<ProductGeometry> {
        let m = self;
        let reduction = recipe.reduction();
        let broadcast = recipe.reduction_broadcast();
        let product_index = recipe.product_index();
        let chain = recipe.chain_roots();
        let tree = recipe.product_tree_roots();
        let private_nodes = if tree.is_some() { 7u64 } else { 5 };
        let pointwise = recipe.pointwise();
        // The source proof bounds the graph, including one virtual transpose.
        // Keep only axes and persistent bytes needed by later nodes and aliases.
        let mut node_dims = [[0usize; 2]; MAX_NODES + 1];
        let node_dims = node_dims.get_mut(..recipe.nodes.len())?;
        let mut node_retained = [0u64; MAX_NODES + 1];
        let node_retained = node_retained.get_mut(..recipe.nodes.len())?;
        let mut modes = [1u64; MAX_INPUTS];
        let mut product_axes = [0u64; 3];
        let mut domain_axes = [0usize; 2];
        // Pure source bounds are computed once for this exact geometry.
        // Reuse their replay credit; no metadata or loan survives the call.
        let metadata = (core::mem::size_of::<Loan>() as u64)
            .checked_add(
                (recipe.external.len() as u64)
                    .checked_mul(core::mem::size_of::<Option<Value>>() as u64)?,
            )?
            .checked_add(1024)?;
        let mut compute = 0u64;
        let mut comparison = 0u64;
        let mut temporary = metadata;
        let mut nodes = private_nodes;
        let mut cloned = 0u64;
        let mut max_output = 0u64;
        let mut max_elements = 0u64;
        let mut replay = 0u64;
        let mut output_shape = None;
        let last_output_is_result = recipe.nodes.last()?.output == recipe.output;
        for (index, node) in recipe.nodes.iter().enumerate() {
            let call = m.calls[node.site as usize].as_ref()?;
            let inputs = node
                .inputs
                .map(|s| source_dims(s, &external_dims, &node_dims[..index]));
            let (rows, columns, inner) = match node.kind {
                Kind::Transpose { .. } if recipe.transposed_left() && index == 0 => {
                    let [r, c, count] = call.f64_matrix_transpose_geometry(inputs[0])?;
                    if r.checked_mul(c)? != count {
                        return None;
                    }
                    (r, c, 0)
                }
                Kind::Unary(op) if call.template().f64_matrix_unary_op() == Some(op) => {
                    let [r, c, count] = call.f64_matrix_unary_geometry(inputs[0])?;
                    if r.checked_mul(c)? != count {
                        return None;
                    }
                    if product_index.is_some() && [r, c] != [product_axes[0], product_axes[1]] {
                        return None;
                    }
                    if pointwise {
                        product_axes = [r, c, 0];
                    }
                    (r, c, 0)
                }
                Kind::Product
                    if Some(index) == product_index || (chain.is_some() && index == 1) || tree.is_some() =>
                {
                    let [r, c, k] = call.f64_matrix_product_geometry(inputs[0], inputs[1])?;
                    if tree.is_some() && (r == 0 || c == 0 || k == 0) {
                        // Unread inputs of an empty source product still
                        // receive their complete original validation.
                        return None;
                    }
                    product_axes = [r, c, k];
                    (r, c, k)
                }
                Kind::Elementwise(op)
                    if (product_index.is_some_and(|p| index > p)
                        || reduction.is_some()
                        || broadcast.is_some()
                        || pointwise)
                        && call.template().f64_matrix_binary_op() == Some(op) =>
                {
                    let [r, c, left, right] =
                        call.f64_matrix_binary_geometry(inputs[0], inputs[1])?;
                    if product_index.is_some()
                        && ((r != 1 && r != product_axes[0])
                            || (c != 1 && c != product_axes[1]))
                    {
                        return None;
                    }
                    for (input, source) in node.inputs.iter().enumerate() {
                        if product_index.is_some()
                            && let Source::External(at) = *source
                        {
                            modes[at] = call.f64_matrix_binary_input_mode(
                                input,
                                external_dims[at],
                                [
                                    usize::try_from(product_axes[0]).ok()?,
                                    usize::try_from(product_axes[1]).ok()?,
                                ],
                            )?;
                        }
                    }
                    if let Some(route) = broadcast {
                        let expected = if index + 1 == recipe.nodes.len() {
                            // The surviving axis indexes the same set of sums. The
                            // other extent can differ between the two matrices.
                            let matrix = external_dims[route.broadcast.external];
                            let kept = 1 - route.axis;
                            if matrix.contains(&0) || matrix[kept] != domain_axes[kept] {
                                return None;
                            }
                            product_axes = [r, c, product_axes[2]];
                            matrix
                        } else {
                            node_dims[0]
                        };
                        if [r, c] != expected.map(|extent| extent as u64) {
                            return None;
                        }
                    }
                    let _ = (left, right);
                    (r, c, 0)
                }
                Kind::Sum { axis, .. }
                    if (reduction == Some((index, axis)) || (index == 0 && broadcast.is_some()))
                        && call.template().f64_matrix_sum_axis() == Some(axis) =>
                {
                    let [r, c, input_count, k] = call.f64_matrix_sum_geometry(inputs[0])?;
                    if r.checked_mul(c)?.checked_mul(k)? != input_count {
                        return None;
                    }
                    domain_axes = inputs[0];
                    // An empty broadcast can leave a nonempty intermediate.
                    // Let the ordinary source validate it in that case.
                    if broadcast.is_some() && domain_axes.contains(&0) {
                        return None;
                    }
                    product_axes = [r, c, k];
                    (r, c, k)
                }
                _ => return None,
            };
            let count = rows.checked_mul(columns)?;
            let operands = node.operands();
            let input_count = inputs[..operands.len()]
                .iter()
                .try_fold(0u64, |sum, axes| {
                    sum.checked_add((axes[0] as u64).checked_mul(axes[1] as u64)?)
                })?;
            let (demand, node_replay) = match node.kind {
                Kind::Product => {
                    call.f64_matrix_product_source_bound(input_count, count, inner)?
                }
                Kind::Elementwise(_) => {
                    call.f64_matrix_binary_source_bound(input_count, count)?
                }
                Kind::Unary(_) => call.f64_matrix_unary_source_bound(input_count, count)?,
                Kind::Sum { .. } => call.f64_matrix_sum_source_bound(input_count, count)?,
                Kind::Transpose { .. } => call.f64_matrix_transpose_source_bound(count)?,
            };
            // A guarded producer first puts the raw matrix, then reads
            // it through the selected identity factory. Both obligations
            // survive even though the kernel keeps just one private bank.
            let check = if let Some((site, input, output)) = recipe.finite(index) {
                let call = m.calls.get(site as usize)?.as_ref()?;
                let schema = m.plan.values()[input.get() as usize].definition();
                if input != node.output
                    || m.plan.values()[output.get() as usize].definition() != schema
                    || call.template().primitive()
                        != mech_engine::native_artifact::NativeCollectionPrimitive::MatrixRequireFinite
                    || call.template().inputs() != std::slice::from_ref(schema)
                    || call.template().output() != schema
                {
                    return None;
                }
                Some(call.fixed_numeric_source_bound(count, count)?)
            } else {
                None
            };
            // Each admitted operation shares its factory's output schema.
            // Resolve that node's current extents before using its dimensions.
            let schema = m.plan.values()[node.output.get() as usize].definition();
            let axes = [rows, columns];
            if materialize_shape && index + 1 == recipe.nodes.len() && last_output_is_result {
                output_shape = Some(node.output_shape.resolve(schema, axes)?);
            } else if !node.output_shape.admits(schema, axes) {
                return None;
            }
            node_dims[index] = [usize::try_from(rows).ok()?, usize::try_from(columns).ok()?];
            // Ordinary input copies and canonical puts/retirements remain
            // source obligations even when their physical owners disappear.
            let managed = operands
                .iter()
                .filter(|source| match **source {
                    Source::Node(_) => true,
                    Source::External(at) => m.plan.values()[recipe.external[at].get() as usize]
                        .scalar_kind()
                        .is_none(),
                })
                .count() as u64;
            let guarded = check.is_some();
            for (part, (demand, credit)) in std::iter::once((demand, node_replay))
                .chain(check)
                .enumerate()
            {
                replay = replay.checked_add(credit)?;
                node_retained[index] = demand.persistent_bytes;
                compute = compute.checked_add(demand.work.compute)?;
                comparison = comparison.checked_add(demand.work.comparison)?;
                temporary = temporary
                    .checked_add(demand.turn_peak_bytes)?
                    .checked_add(demand.persistent_bytes)?;
                nodes = nodes.checked_add(demand.retained_nodes)?;
                cloned = cloned.checked_add(demand.cloned_bytes)?;
                max_output = max_output.max(demand.persistent_bytes);
                max_elements = max_elements.max(demand.output_elements);
                let copies = if part == 0 { managed } else { 1 };
                compute = compute.checked_add(copies.checked_mul(32)?)?;
                if index + 1 < recipe.nodes.len() || (guarded && part == 0) {
                    compute = compute
                        .checked_add(demand.persistent_bytes.checked_mul(4)?.checked_add(128)?)?;
                }
            }
        }
        if reduction.is_some()
            || pointwise
            || recipe
                .nodes
                .iter()
                .any(|n| matches!(n.kind, Kind::Unary(_)))
        {
            let result_domain = [
                usize::try_from(product_axes[0]).ok()?,
                usize::try_from(product_axes[1]).ok()?,
            ];
            for (index, node) in recipe.nodes.iter().enumerate() {
                let unary = matches!(node.kind, Kind::Unary(_));
                if !unary && !matches!(node.kind, Kind::Elementwise(_)) {
                    continue;
                }
                // Pre-reduction terms use the source domain. The suffix
                // runs once per completed sum, with no broadcast of a
                // previously produced value into a wider output.
                let domain = if reduction.is_some_and(|(sum, _)| index < sum) {
                    domain_axes
                } else {
                    result_domain
                };
                let suffix = reduction.is_some_and(|(sum, _)| index > sum);
                if unary || pointwise || suffix {
                    if node_dims[index] != domain {
                        return None;
                    }
                } else if node_dims[index]
                    .iter()
                    .zip(domain)
                    .any(|(&a, d)| a != 1 && a != d)
                {
                    return None;
                }
                let call = m.calls[node.site as usize].as_ref()?;
                for (input, source) in node.operands().iter().enumerate() {
                    if let Source::External(at) = *source {
                        modes[at] = if unary {
                            if external_dims[at] != domain {
                                return None;
                            }
                            1
                        } else {
                            call.f64_matrix_binary_input_mode(input, external_dims[at], domain)?
                        };
                    }
                }
            }
        }
        let [rows, columns, inner] = product_axes;
        if node_dims.last().copied()
            != Some([usize::try_from(rows).ok()?, usize::try_from(columns).ok()?])
        {
            return None;
        }
        let count = rows.checked_mul(columns)?;
        max_elements = max_elements.max(count);
        if chain.is_some() || tree.is_some() {
            // Chain leaves carry their actual row strides. All three original
            // factories above have already admitted the current geometry.
            for (mode, dimensions) in modes
                .iter_mut()
                .zip(&external_dims[..recipe.external.len()])
            {
                *mode = u64::try_from(dimensions[1]).ok()?;
            }
        }
        // The last-node axis equality above proves these are the same
        // extents. Only the exact same source output may reuse its shape;
        // a differently named alias retains its original validation.
        let schema = m.plan.values()[recipe.output.get() as usize].definition();
        let shape = match output_shape {
            Some(shape) => Some(shape),
            None if materialize_shape => Some(recipe.output_shape.resolve(schema, [rows, columns])?),
            None => {
                if !last_output_is_result && !recipe.output_shape.admits(schema, [rows, columns]) {
                    return None;
                }
                None
            }
        };
        let mut scratch = None;
        if tree.is_some() {
            let right_cells = inner.checked_mul(columns)?;
            let tile_cells = rows.min(PRODUCT_TILE_ROWS).checked_mul(inner)?;
            let cells = right_cells.checked_add(tile_cells)?;
            let length = usize::try_from(cells).ok()?;
            core::alloc::Layout::array::<F64Bits>(length).ok()?;
            temporary = temporary
                .checked_add(cells.checked_mul(core::mem::size_of::<F64Bits>() as u64)?)?
                .checked_add(core::mem::size_of::<TileStorage>() as u64)?;
            scratch = Some((usize::try_from(right_cells).ok()?, length));
        }
        for (ordinal, step) in recipe.steps.iter().enumerate() {
            let at = step.site() as usize;
            if let Some(group) = m.map_admission.group(at) {
                // A private scalar followed by its finite check can be
                // admitted together. Require the exact whole ownerless
                // group and charge its ordinary entry price exactly once.
                if group.owner.is_some() {
                    return None;
                }
                match *step {
                    Step::ScalarOperand { site, output, .. } => {
                        let Step::ScalarFinite { site: check, input, .. } = *recipe.steps.get(ordinal + 1)? else {
                            return None;
                        };
                        if input != output || group.sites.as_ref() != [site, check] {
                            return None;
                        }
                        compute = compute.checked_add(group.work)?;
                    }
                    Step::ScalarFinite { site, .. }
                        if group.sites.as_ref() == [recipe.steps.get(ordinal.checked_sub(1)?)?.site(), site] => {}
                    _ => return None,
                }
            } else if step.site() != recipe.entry {
                compute = compute.checked_add(m.visits[at].work)?;
            }
            if let Step::Alias {
                source, output, shape, ..
            } = *step {
                let retained = match source {
                    Source::External(at) => external_bytes[at],
                    Source::Node(at) => node_retained[at],
                };
                compute = compute.checked_add(retained.checked_mul(ALIAS_BYTE_WORK)?.checked_add(128)?)?;
                if m.plan.values()[output.get() as usize]
                    .scalar_kind()
                    .is_none()
                {
                    let ds = source_dims(source, &external_dims, node_dims);
                    if !shape.admits(
                        m.plan.values()[output.get() as usize].definition(),
                        ds.map(|v| v as u64),
                    ) {
                        return None;
                    }
                }
            }
        }
        // Each cheap pointwise node may be repeated across broadcast
        // consumers. Admit that bounded physical work explicitly; the
        // ordered product itself is never repeated across output cells.
        let native_steps =
            (recipe.nodes.len() as u64).checked_add(recipe.external.len() as u64)?;
        let physical_cells = if tree.is_some() {
            // Every intermediate dot is evaluated and checked once. The
            // left tile is reused only after its last consumer completes.
            count.checked_add(rows.checked_mul(inner)?)?.checked_add(inner.checked_mul(columns)?)?
        } else if chain.is_some() {
            // Check every produced dot and final cell, also for empty final rows.
            let [r, c] = node_dims[1];
            count.checked_add(u64::try_from(r.checked_mul(c)?).ok()?)?
        } else if let Some(route) = broadcast {
            // One full input reduction, one final matrix traversal and at
            // most one normalization for each retained scalar.
            let sums = u64::try_from(domain_axes[1 - route.axis]).ok()?;
            sums.checked_mul(inner)?.checked_add(count)?.checked_add(sums)?
        } else if reduction.is_some() {
            count.checked_mul(inner)?
        } else {
            count
        };
        let physical_steps = if let Some((sum, _)) = reduction
            && sum + 1 < recipe.nodes.len()
        {
            let terms = (sum + 1 + recipe.external.len()) as u64;
            let suffix = (recipe.nodes.len() - sum + recipe.scalars.len()) as u64;
            physical_cells
                .checked_mul(terms)?
                .checked_add(count.checked_mul(suffix)?)?
        } else {
            physical_cells.checked_mul(native_steps)?
        };
        compute = compute.checked_add(physical_steps.checked_mul(128)?)?;
        comparison = comparison.checked_add(physical_steps.checked_mul(4)?)?;
        let credit = compute
            .checked_mul(COMPUTE_CREDIT)?
            .checked_add(replay.checked_mul(2)?)?;
        Some(ProductGeometry {
            axes: [rows, columns, inner],
            count,
            shape,
            modes,
            scratch,
            compute,
            comparison,
            temporary,
            nodes,
            cloned,
            max_output,
            max_elements,
            credit,
        })
    }
}

impl Invocation<'_, '_, '_> {
    pub(super) fn numeric_product_helper(
        &mut self,
        site: usize,
        tag: GlobalHelper,
        args: [u64; 3],
    ) -> Result<Option<u64>, Error> {
        if tag == GlobalHelper::NumericProductFinish {
            return self.finish_numeric_product(site, args);
        }
        let descriptor = self.descriptor;
        let m = descriptor.metadata();
        let recipe = m
            .numeric_binary
            .epilogue(site)
            .ok_or_else(|| invalid("product epilogue outside source proof"))?;
        let chain = recipe.chain_roots();
        let private_nodes = if recipe.product_tree_roots().is_some() { 7u64 } else { 5 };
        if tag != GlobalHelper::NumericProductPrepare
            || args != [self.arguments as u64, recipe.scalars.len() as u64, 0]
            || self.arguments.is_null()
            || self.argument_capacity < recipe.scalars.len()
            || self.state.consumed
            || self.numeric_product.is_some()
            || self.state.control.previous != Some(site as u32)
            || self.state.control.current != recipe.parent
        {
            return Err(invalid("product epilogue outside fresh exact entry"));
        }
        if self.worker.is_some()
            || self.state.scalar_path.is_some()
            || self.numeric_prepaid.is_some()
            || self.has_uninventoried_private_owners()
            || recipe.steps.iter().any(|s| {
                let at = s.site() as usize;
                let v = &m.visits[at];
                v.progress != Progress::Normal
                    || v.complete
                    || v.arithmetic != matches!(s, Step::ScalarOperand { .. } | Step::ScalarFinite { .. })
                    || (v.arithmetic && !fits(1, self.limits.max_scalar_instructions))
                    || v.reject
                    || v.integrity
                    || (!v.arithmetic && m.map_admission.group(at).is_some())
            })
        {
            return Ok(Some(0));
        }
        let mut words = [0u64; MAX_INPUTS];
        for (index, (at, _)) in recipe.scalars.iter().enumerate() {
            words[*at] = self.read_borrowed_word(index)?;
        }
        let memory = self.state.library.memory_budget();
        let mut external_dims = [[1usize; 2]; MAX_INPUTS];
        let mut external_bytes = [0u64; MAX_INPUTS];
        for (at, &id) in recipe.external.iter().enumerate() {
            let ty = &m.plan.values()[id.get() as usize];
            if ty.scalar_kind() == Some(NativeScalarKind::F64) {
                continue;
            }
            if words[at] != 0 {
                return Err(invalid("product epilogue managed argument has native bits"));
            }
            let Some(value) = self
                .state
                .arena
                .native_entry_preview(id.get(), &self.state.control.work)?
            else {
                return Ok(Some(0));
            };
            if value.schema() != ty.schema() || value.schema_key() != ty.schema_key() {
                return Ok(Some(0));
            }
            let Some(bytes) = value.memory_budget_retained_bytes(&memory) else {
                return Ok(Some(0));
            };
            external_bytes[at] = bytes;
            let Some(dimensions) = dims(value, ty.definition()) else {
                return Ok(Some(0));
            };
            external_dims[at] = dimensions;
        }
        let admitted = m.product_geometry(site, None, recipe, external_dims, external_bytes);
        let Some(ProductGeometry {
            axes: [rows, columns, inner],
            count,
            shape: Some(shape),
            modes,
            scratch,
            compute,
            comparison,
            temporary,
            nodes,
            cloned,
            max_output,
            max_elements,
            credit,
        }) = admitted
        else {
            return Ok(Some(0));
        };
        let caps = self.limits;
        if !fits(max_elements, caps.max_output_elements)
            || !fits(max_output, caps.max_output_bytes)
            || !fits(temporary, caps.max_temporary_bytes)
            || !fits(nodes, caps.max_retained_nodes)
            || !fits(cloned, caps.max_cloned_bytes)
            || !fits(compute, caps.max_compute_work)
            || !fits(comparison, caps.max_comparison_work)
            || !fits(0, caps.max_scalar_instructions)
            || !fits(0, caps.max_transfer_bytes)
            || !fits(0, caps.max_storage_buffer_bytes)
            || caps.max_storage_bindings.is_none()
            || self
                .state
                .control
                .work
                .limit()
                .saturating_sub(self.state.control.work.used())
                < credit
            || self
                .state
                .library
                .unscoped_remaining()
                .is_none_or(|(w, c)| w < credit || comparison.checked_mul(3).is_none_or(|n| c < n))
        {
            return Ok(Some(0));
        }
        let Some(prior) = self.retained_caller_geometry(site)? else {
            return Ok(Some(0));
        };
        if prior
            .live_bytes
            .checked_add(temporary)
            .is_none_or(|n| !fits(n, caps.max_temporary_bytes))
            || prior
                .live_nodes
                .checked_add(nodes)
                .is_none_or(|n| !fits(n, caps.max_retained_nodes))
        {
            return Ok(Some(0));
        }
        let mut reservation = match memory.reserve_capacity(temporary) {
            Ok(v) => v,
            Err(mech_core::MemoryRuntimeError::BudgetExceeded { .. }) => return Ok(Some(0)),
            Err(e) => return Err(e.into()),
        };
        let scratch = match scratch {
            Some((right, tiled)) => Some((
                right,
                tree_scratch_length((right, tiled), rows, inner, prior.live_bytes, caps.max_temporary_bytes, &mut reservation)?,
            )),
            None => None,
        };
        let node_probe = match memory.reserve_nodes(nodes) {
            Ok(v) => v,
            Err(mech_core::MemoryRuntimeError::BudgetExceeded { .. }) => return Ok(Some(0)),
            Err(e) => return Err(e.into()),
        };
        drop(node_probe);
        let nodes = memory.reserve_nodes(private_nodes)?;
        let Ok(length) = usize::try_from(count) else {
            return Ok(Some(0));
        };
        if core::alloc::Layout::array::<F64Bits>(length).is_err() {
            return Ok(Some(0));
        }
        self.state.control.work.charge(
            crate::native_artifact::NativeExecutionPhase::Node(
                m.plan.blocks()[site].origin().node(),
            ),
            compute,
        )?;
        self.state
            .library
            .charge(0, comparison)
            .map_err(|error| Error::Collection {
                origin: m.plan.blocks()[site].origin(),
                error,
            })?;
        // With positive M,N,K every admitted product operand cell is read.
        // Broadcast geometry covers every epilogue input, and the closed DAG
        // uses only NaN-propagating arithmetic with checked final results.
        // Empty products retain the original full-input admission scan: an
        // unread nonempty operand must not acquire a false coverage witness.
        let guarded_inputs = recipe.input_validation != InputValidation::Scan
            && rows != 0
            && columns != 0
            && inner != 0
            // The inner product must also consume all its operands. In a
            // streamed chain its left matrix's row stride is its inner extent.
            && chain.is_none_or(|[_, left, _]| modes[left] != 0);
        let mut inputs = Vec::with_capacity(recipe.external.len());
        let mut frame = NumericProductFrame::default();
        for (at, &id) in recipe.external.iter().enumerate() {
            if m.plan.values()[id.get() as usize].scalar_kind() == Some(NativeScalarKind::F64) {
                if f64::from_bits(words[at]).is_nan() {
                    return Ok(Some(0));
                }
                frame.leaves[at].scalar = words[at];
                frame.leaves[at].mode = 0;
                inputs.push(None);
            } else {
                let value = self
                    .state
                    .arena
                    .copy_current(id.get(), &mut self.state.control.work)?;
                if value.validate_against(&m.schemas).is_err() {
                    return Ok(Some(0));
                }
                let Some(bank) = cells(&value) else {
                    return Ok(Some(0));
                };
                #[cfg(all(test, feature = "canonical-native-program"))]
                super::super::composition_tests::observe::product_input_validation(
                    site,
                    bank.len(),
                    guarded_inputs,
                );
                if !guarded_inputs && bank.iter().any(|x| x.to_f64().is_nan()) {
                    return Ok(Some(0));
                }
                frame.leaves[at].pointer = bank.as_ptr() as u64;
                frame.leaves[at].mode = modes[at];
                frame.leaves[at].scalar = bank.first().map_or(0, |x| x.to_f64().to_bits());
                inputs.push(Some(value));
            }
        }
        let (inputs, [left, right]) = if let Some((right_cells, length)) = scratch {
            let cells = vec![F64Bits::from_bits(0); length].into_boxed_slice();
            (
                InputOwners::Tiles(Box::new(TileStorage {
                    _inputs: inputs,
                    cells,
                    right_cells,
                })),
                [0, 0],
            )
        } else {
            let Some([left, right]) = recipe.physical_roots() else {
                return Err(invalid("product epilogue lost original product sources"));
            };
            (
                InputOwners::Leaves { _inputs: inputs },
                [frame.leaves[left].pointer, frame.leaves[right].pointer],
            )
        };
        frame.product = NumericBinaryFrame {
            left,
            right,
            output: 0,
            count,
            columns,
            inner,
            left_mode: 1,
            right_mode: 1,
            left_scalar: 0,
            right_scalar: 0,
        };
        let mut pending = Box::new(Loan::Single(SingleLoan {
            frame,
            issued: NumericProductFrame::default(),
            site,
            output: recipe.output.get(),
            epoch: self.state.control.visits,
            inputs,
            cells: vec![F64Bits::from_bits(0); length],
            shape,
            reservation,
            _nodes: nodes,
        }));
        let Loan::Single(loan) = pending.as_mut() else {
            unreachable!("single product initialized");
        };
        // Publish mutable bank addresses only after their owning loan is in place.
        if let InputOwners::Tiles(storage) = &mut loan.inputs {
            let (right, left) = storage.cells.split_at_mut(storage.right_cells);
            // Both checked extents are positive. Only a tree uses this mode
            // as its working height; the issued frame seals it with its owner.
            loan.frame.product.left_mode = left.len() as u64 / inner;
            loan.frame.product.left = left.as_mut_ptr() as u64;
            loan.frame.product.right = right.as_mut_ptr() as u64;
            #[cfg(all(test, feature = "canonical-native-program"))]
            super::super::composition_tests::observe::product_tree_storage(
                site,
                left.len(),
                right.len(),
            );
        }
        loan.frame.product.output = loan.cells.as_mut_ptr() as u64;
        loan.issued = loan.frame;
        let pointer = &loan.frame as *const NumericProductFrame as u64;
        #[cfg(all(test, feature = "canonical-native-program"))]
        {
            let mut present = false;
            for &value in &recipe.elided_values {
                present |= self
                    .state
                    .arena
                    .native_entry_preview(value, &self.state.control.work)?
                    .is_some();
            }
            super::super::composition_tests::observe::product_epilogue(
                site,
                recipe.nodes.len(),
                length,
                present,
            );
        }
        let _ = rows;
        self.numeric_product = Some(pending);
        Ok(Some(pointer))
    }
    fn finish_numeric_product(
        &mut self,
        site: usize,
        args: [u64; 3],
    ) -> Result<Option<u64>, Error> {
        let mut pending = self
            .numeric_product
            .take()
            .ok_or_else(|| invalid("product epilogue finish without loan"))?;
        let Loan::Single(loan) = pending.as_mut() else {
            return Err(invalid("product epilogue finish has another loan kind"));
        };
        let recipe = self
            .descriptor
            .metadata()
            .numeric_binary
            .epilogue(site)
            .ok_or_else(|| invalid("product epilogue finish lost source proof"))?;
        if site != loan.site
            || self.state.control.previous != Some(site as u32)
            || self.state.consumed
            || self.state.control.visits != loan.epoch
            || self.state.control.current != recipe.parent
            || loan.output != recipe.output.get()
            || args[0] != &loan.frame as *const NumericProductFrame as u64
            || args[1] != loan.cells.len() as u64
            || args[2] > 1
            || loan.frame != loan.issued
            || matches!(&loan.inputs, InputOwners::Tiles(storage)
                if storage.operands() != [loan.frame.product.left, loan.frame.product.right])
            || loan.frame.product.output != loan.cells.as_mut_ptr() as u64
            || loan.reservation.budget() != self.state.library.memory_budget()
        {
            return Err(invalid(
                "product epilogue finish differs from current sealed loan",
            ));
        }
        // Cancellation discards every private cell and leaves the original
        // admitted producer unconsumed, with complete ordinary replay credit.
        if args[2] == 1 {
            #[cfg(all(test, feature = "canonical-native-program"))]
            super::super::composition_tests::observe::product_cancelled(site);
            return Ok(Some(0));
        }
        // Validate the issued frame pointer above while its original Box is
        // still in place, then transfer the accepted owned fields exactly once.
        let Loan::Single(mut loan) = *pending else {
            unreachable!("single product validated");
        };
        let m = self.descriptor.metadata();
        let ty = &m.types[loan.output as usize];
        let value = Value::from_f64_matrix_in_memory_budget(
            ty.schema,
            loan.shape,
            loan.cells.into_boxed_slice(),
            std::sync::Arc::clone(&m.schemas),
            &mut loan.reservation,
        )
        .map_err(super::numeric_binary::matrix_publication_error)?;
        if value.schema_key() != ty.key {
            return Err(invalid("product epilogue final schema differs"));
        }
        self.state
            .arena
            .put(loan.output, &value, &mut self.state.control.work)?;
        self.state.control.previous = Some(recipe.end);
        self.state.consumed = true;
        Ok(Some(1))
    }
}
