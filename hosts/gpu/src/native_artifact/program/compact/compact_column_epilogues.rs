//! Finish a source-closed matrix-vector expression in the dot's registers.
use super::{
    ARRAY_OWNER, Arrays, Axis, Kernel, Layout, LayoutKind, Operand, Operation, OwnerFlow,
    PreparedNativeProgram, ProductView, Recipe, Words, arrays,
};
use crate::native_artifact::{
    NativeCompileError, codegen::compilation_inputs::CompilationInputs,
    compact_runtime::INVALID,
    compiler::{backend, guard},
    program::{
        codegen::{numeric_product, numeric_product_epilogues::CompactProductCell},
        prepare::{
            numeric_binary::Kind,
            numeric_product_epilogues::{Candidate, Source, Step},
        },
    },
};
use cranelift_codegen::ir::{Block, FuncRef, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp;
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) struct ColumnEpilogue<'a> {
    pub(super) source: &'a Candidate,
    pub(super) geometry: Vec<Operation>,
    pub(super) roots: [usize; 2],
    pub(super) product: usize,
    pub(super) operations: Vec<(NativeScalarOp, [Source; 2])>,
    pub(super) peers: BTreeSet<usize>,
    bias: Option<usize>,
    retire: Vec<usize>,
}

impl<'a> ColumnEpilogue<'a> {
    pub(in crate::native_artifact::program::compact) fn derive_all(
        prepared: &'a PreparedNativeProgram,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        compiler: &CompilationInputs,
        views: &BTreeMap<usize, ProductView>,
        packed_bias: &impl Fn(usize, usize) -> bool,
        available: &impl Fn(usize) -> bool,
        can_resume: &impl Fn(usize) -> bool,
    ) -> Vec<Self> {
        let operators = &prepared.metadata().numeric_binary;
        let mut claimed = BTreeSet::new();
        let mut selected = Vec::new();
        for entry in 0..actions.len() {
            let Some(source) = operators.epilogue(entry).filter(|proof| !proof.has_checks()) else {
                continue;
            };
            let exit = source.resume as usize;
            if !can_resume(exit)
                || source.steps.iter().any(|step| {
                    let site = step.site() as usize;
                    !available(site)
                        || claimed.contains(&site)
                        || matches!(step, Step::ScalarOperand { .. })
                })
            {
                continue;
            }
            if let Some(epilogue) = Self::derive(source, actions, layout, owners, views, packed_bias) {
                claimed.extend(source.steps.iter().map(|step| step.site() as usize));
                selected.push(epilogue);
            }
        }
        // A fixed result column needs no speculative numerical schedule.
        // The physical right operand may also be a configured vector. Its
        // width is checked again before entering the column emitter.
        // When the shape is dynamic, amortize that schedule across a chain
        // of products which consumes a completed epilogue directly.
        let by_entry: BTreeMap<_, _> = selected.iter().map(|plan| (plan.entry(), plan)).collect();
        let mut connected = BTreeSet::new();
        for leading in &selected {
            if let Some(next) = by_entry.get(&leading.exit())
                && next
                    .roots
                    .iter()
                    .any(|&root| next.source.external[root] == leading.source.output)
            {
                connected.extend([leading.entry(), next.entry()]);
            }
        }
        selected
            .into_iter()
            .filter(|plan| {
                connected.contains(&plan.entry())
                    || prepared.plan().inputs().iter().any(|input| {
                        input.value() == plan.source.external[plan.roots[1]]
                            && matches!(compiler.matrix_shape(input.name()), Some([_, 1]))
                    })
                    || matches!(
                        plan.geometry[plan.product].shape[1],
                        Axis::Fixed(1)
                            | Axis::Parameter {
                                minimum: 1,
                                maximum: Some(1),
                                ..
                            }
                    )
            })
            .collect()
    }

    fn derive(
        source: &'a Candidate,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        views: &BTreeMap<usize, ProductView>,
        packed_bias: &impl Fn(usize, usize) -> bool,
    ) -> Option<Self> {
        let product = source.product_index()?;
        // A single add can share the packed leaf's final stores when its
        // normal last-use path would reuse the fresh product allocation.
        let bias = match (source.nodes.as_slice(), source.steps.as_slice()) {
            ([dot, add], [Step::Operator { node: 0, .. }, Step::Operator { node: 1, .. }])
                if product == 0 && add.kind == Kind::Elementwise(NativeScalarOp::F64Add)
                    && packed_bias(dot.site as usize, add.site as usize) =>
            {
                match add.inputs {
                    [Source::Node(0), Source::External(peer)]
                        if matches!(layout.ty(source.external[peer].get()).kind, LayoutKind::Array { .. }) =>
                    {
                        Some(peer)
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        if product > 1 || (bias.is_none() && source.nodes.len() < product + 3) {
            return None;
        }
        let site = source.nodes[product].site as usize;
        let allowed_view = |at| match views.get(&at) {
            Some(ProductView::BorrowedTranspose) => product == 1 && at == source.entry as usize,
            Some(ProductView::TransposedLeftOperand) => product == 1 && at == site,
            None => product == 0 || (at != site && at != source.entry as usize),
            _ => false,
        };
        if !source
            .steps
            .iter()
            .all(|step| allowed_view(step.site() as usize))
        {
            return None;
        }
        let geometry = source
            .nodes
            .iter()
            .map(|node| match actions.get(node.site as usize)? {
                Recipe::Numeric {
                    operation, output, ..
                } if *output == node.output => Some(*operation),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        if geometry[product].kernel != Kernel::Product
            || matches!(geometry[product].shape[1], Axis::Fixed(columns) if columns != 1)
        {
            return None;
        }
        let roots = source.physical_roots()?;
        let mut peers = BTreeSet::new();
        let mut operations = Vec::new();
        for node in &source.nodes[product + 1..] {
            let Kind::Elementwise(
                op @ (NativeScalarOp::F64Add
                | NativeScalarOp::F64Sub
                | NativeScalarOp::F64Mul
                | NativeScalarOp::F64Div),
            ) = node.kind
            else {
                return None;
            };
            let input = |operand: Source, peers: &mut BTreeSet<usize>| match operand {
                Source::Node(node) => Some(Source::Node(node.checked_sub(product)?)),
                Source::External(at) => {
                    peers.insert(at);
                    Some(operand)
                }
            };
            let [left, right] = node.inputs;
            operations.push((op, [input(left, &mut peers)?, input(right, &mut peers)?]));
        }
        let ty = layout.ty(source.output.get());
        if !matches!(ty.kind, LayoutKind::Array { .. }) || ty.owners != [ARRAY_OWNER] {
            return None;
        }
        let owner = layout.slot(source.output.get()) + ARRAY_OWNER;
        let entry = source.entry as usize;
        let exit = source.resume as usize;
        if owners.live_at_entry(entry, owner)
            || source.elided_values.iter().any(|&value| {
                layout
                    .ty(value)
                    .owners
                    .iter()
                    .any(|&lane| owners.live_at_entry(exit, layout.slot(value) + lane))
            })
        {
            return None;
        }
        Some(Self {
            source,
            geometry,
            roots,
            product,
            operations,
            peers,
            bias,
            retire: owners.retire_bypass(entry, exit, &[owner]),
        })
    }

    pub(in crate::native_artifact::program::compact) fn entry(&self) -> usize {
        self.source.entry as usize
    }

    pub(in crate::native_artifact::program::compact) fn exit(&self) -> usize {
        self.source.resume as usize
    }

    pub(in crate::native_artifact::program::compact) fn uses_packed_bias(&self) -> bool {
        self.bias.is_some()
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> serde_json::Value {
        serde_json::json!({
            "entry":self.entry(), "exit":self.exit(), "pointwise":self.operations.len(),
            "transposed_left":self.product == 1,
        })
    }

    pub(in crate::native_artifact::program::compact) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        requires_source: FuncRef,
        unbounded: Option<Value>,
        biased_product: Option<FuncRef>,
        after: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let workspace_check = b.create_block();
        let inspect = b.create_block();
        let ordinary = b.create_block();
        let rejected = b.create_block();
        b.append_block_param(rejected, types::I64);
        b.set_cold_block(rejected);
        // Reject wider products from the descriptor alone. The original path
        // checks those descriptors at their source positions.
        let right = layout.slot(self.source.external[self.roots[1]].get());
        let columns = words.read(b, right + 4);
        let single = b.ins().icmp_imm(IntCC::Equal, columns, 1);
        b.ins().brif(single, workspace_check, &[], ordinary, &[]);
        b.switch_to_block(workspace_check);
        let unbounded = unbounded.unwrap_or_else(|| {
            let mode = b.ins().call(requires_source, &[arrays.heap]);
            let bounded = b.inst_results(mode)[0];
            b.ins().icmp_imm(IntCC::Equal, bounded, 0)
        });
        b.ins().brif(unbounded, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);

        let operands = self
            .source
            .external
            .iter()
            .map(|&source| Operand::read(b, words, layout, source, rejected))
            .collect::<Result<Vec<_>, _>>()?;
        let [Operand::Matrix(left), Operand::Matrix(right)] = self.roots.map(|at| &operands[at])
        else {
            return Err(backend("column epilogue lost its typed product inputs"));
        };
        let transposed = self.product == 1;
        let (rows, inner) = if transposed {
            self.geometry[0].check_shape(b, [left.columns, left.rows], rejected);
            (left.columns, left.rows)
        } else {
            (left.rows, left.columns)
        };
        let aligned = b.ins().icmp(IntCC::Equal, right.rows, inner);
        let fits = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            rows,
            (isize::MAX / 8) as i64,
        );
        let valid = b.ins().band(aligned, fits);
        guard(b, valid, rejected, INVALID);
        let one = b.ins().iconst(types::I64, 1);
        for &at in &self.peers {
            if let Operand::Matrix(view) = &operands[at] {
                let rows = b.ins().icmp(IntCC::Equal, view.rows, rows);
                let columns = b.ins().icmp_imm(IntCC::Equal, view.columns, 1);
                let exact = b.ins().band(rows, columns);
                guard(b, exact, rejected, INVALID);
            }
        }
        for operation in &self.geometry[self.product..] {
            operation.check_shape(b, [rows, one], rejected);
        }
        let element = layout.ty(self.source.output.get()).element()?;
        let mut result = if let Some(bias) = self.bias {
            let Operand::Matrix(bias) = &operands[bias] else {
                return Err(backend("packed column bias requires an exact matrix view"));
            };
            // The two closed steps own one fresh result. Any allocation
            // refusal reports the original product site without a retry.
            arrays.source(self.entry());
            let result = arrays.allocate(b, rows, element, false, error)?;
            b.ins().call(
                biased_product.expect("column bias leaf is declared"),
                &[left.data, right.data, result[0], rows, inner, bias.data],
            );
            result
        } else {
            let leaves: Vec<_> = operands
                .iter()
                .map(|operand| match operand {
                    Operand::Matrix(view) => (view.data, false),
                    Operand::Scalar(bits) => (*bits, true),
                })
                .collect();
            let epilogue = CompactProductCell {
                ops: &self.operations,
                inputs: &leaves,
                transposed_left: transposed,
            };
            arrays.source(self.source.end as usize);
            let result = arrays.allocate(b, rows, element, false, rejected)?;
            let done = b.create_block();
            numeric_product::emit_column_epilogue(
                b, left.data, right.data, result[0], [rows, inner], &epilogue, None, done,
            );
            b.switch_to_block(done);
            result
        };
        arrays.work(b, arrays::work_events::CELLS, |_| rows);
        result[1] = rows;
        [result[3], result[4]] = [rows, one];
        arrays.retain(b, result[ARRAY_OWNER]);
        arrays::write(words, b, layout.slot(self.source.output.get()), &result);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(after, &[]);
        b.switch_to_block(rejected);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        arrays.source(self.entry());
        Ok(())
    }
}
