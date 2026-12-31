//! Fuse consecutive exact elementwise consumers of single-term products.
use super::{
    Arrays, Kernel, Layout, LayoutKind, Operation, OwnerFlow, PreparedNativeProgram, Recipe,
    Source, View, Words, arrays,
};
use crate::native_artifact::{
    NativeCompileError,
    codegen::compilation_inputs::CompilationInputs,
    compact_runtime::INVALID,
    compiler::guard,
    program::codegen::numeric_product::outer_updates::{self, Update},
};
use cranelift_codegen::ir::{Block, FuncRef, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeIterationTerminator as Terminator, NativeMatchTerminator as Term,
    NativeProgramReadRole as Read, NativeScalarOp as Op,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
struct TermUpdate {
    entry: usize,
    producer: usize,
    consumer: usize,
    exit: usize,
    transpose: Option<Operation>,
    product: Operation,
    operation: Operation,
    op: Op,
    left: Source,
    right: Source,
    peer: Source,
    output: Source,
    product_first: bool,
}

impl TermUpdate {
    fn derive(
        prepared: &PreparedNativeProgram,
        actions: &[Recipe],
        layout: &Layout,
        entry: usize,
        available: &impl Fn(usize) -> bool,
    ) -> Option<Self> {
        let plan = prepared.plan();
        let facts = plan.facts();
        let next = |site: usize| {
            let block = plan.blocks().get(site)?;
            if !available(site)
                || block.iteration().is_some()
                || plan.activation_boundary() == Some(site as u32)
            {
                return None;
            }
            let Terminator::Scalar(Term::Jump(next)) = block.terminator() else {
                return None;
            };
            Some(next as usize)
        };
        let consumes = |value, before, after| {
            facts.predecessors(after as u32).ok() == Some(&[before as u32])
                && facts.read_roles(value).ok() == Some(&[Read::Action(after as u32)])
        };
        let transpose = match &actions[entry] {
            Recipe::Numeric {
                operation,
                operands,
                output,
            } if operation.kernel == Kernel::Transpose => {
                let [input] = *operands.as_ref() else {
                    return None;
                };
                let producer = next(entry)?;
                if !consumes(*output, entry, producer) {
                    return None;
                }
                Some((*operation, input, *output, producer))
            }
            _ => None,
        };
        let producer = transpose.map_or(entry, |(_, _, _, site)| site);
        let consumer = next(producer)?;
        let Recipe::Numeric {
            operation: product,
            operands,
            output: value,
        } = &actions[producer]
        else {
            return None;
        };
        let [left, rhs] = *operands.as_ref() else {
            return None;
        };
        if product.kernel != Kernel::Product || !consumes(*value, producer, consumer) {
            return None;
        }
        let right = match transpose {
            Some((_, backing, alias, _)) if alias == rhs && left != alias => backing,
            Some(_) => return None,
            None => rhs,
        };
        let exit = next(consumer)?;
        let Recipe::Numeric {
            operation,
            operands,
            output,
        } = &actions[consumer]
        else {
            return None;
        };
        let Kernel::Elementwise(op @ (Op::F64Add | Op::F64Sub)) = operation.kernel else {
            return None;
        };
        let (peer, product_first) = match *operands.as_ref() {
            [left, right] if left == *value && right != *value => (right, true),
            [left, right] if right == *value && left != *value => (left, false),
            _ => return None,
        };
        if !matches!(&layout.ty(peer.get()).kind, LayoutKind::Array { .. }) {
            return None;
        }
        Some(Self {
            entry,
            producer,
            consumer,
            exit,
            transpose: transpose.map(|(op, ..)| op),
            product: *product,
            operation: *operation,
            op,
            left,
            right,
            peer,
            output: *output,
            product_first,
        })
    }
}

pub(in crate::native_artifact::program::compact) struct OuterUpdates {
    pub entry: usize,
    pub exit: usize,
    terms: Vec<TermUpdate>,
    fixed_columns: Option<usize>,
    retire: Vec<usize>,
}

impl OuterUpdates {
    pub(super) fn term_count(&self) -> usize {
        self.terms.len()
    }

    pub(super) fn base(&self) -> Source {
        self.terms[0].peer
    }

    pub(super) fn output(&self) -> Source {
        self.terms.last().expect("proved connected updates").output
    }

    pub(super) fn sites(&self) -> impl Iterator<Item = usize> + '_ {
        self.terms
            .iter()
            .flat_map(|term| [term.entry, term.producer, term.consumer])
    }

    pub(super) fn exact_inputs(
        &self,
        [rows, columns]: [u64; 2],
    ) -> Option<Vec<(Source, [u64; 2])>> {
        let mut inputs = vec![(self.base(), [rows, columns])];
        for term in &self.terms {
            if !term.product.admits_shape([rows, columns])
                || !term.operation.admits_shape([rows, columns])
            {
                return None;
            }
            let right = if let Some(transpose) = term.transpose {
                if !transpose.admits_shape([1, columns]) {
                    return None;
                }
                [columns, 1]
            } else {
                [1, columns]
            };
            inputs.extend([(term.left, [rows, 1]), (term.right, right)]);
        }
        Some(inputs)
    }

    pub(super) fn lowered_updates(&self, read: impl Fn(Source) -> Value) -> Vec<Update> {
        self.terms
            .iter()
            .map(|term| Update {
                left: read(term.left),
                right: read(term.right),
                operation: term.op,
                product_first: term.product_first,
            })
            .collect()
    }

    pub(in crate::native_artifact::program::compact) fn derive_all(
        prepared: &PreparedNativeProgram,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        compiler: &CompilationInputs,
        columns: &[super::column_epilogues::ColumnEpilogue<'_>],
        available: &impl Fn(usize) -> bool,
        can_resume: &impl Fn(usize) -> bool,
    ) -> Vec<Self> {
        let mut updates: BTreeMap<_, _> = (0..actions.len())
            .filter_map(|site| TermUpdate::derive(prepared, actions, layout, site, available))
            .map(|update| (update.entry, update))
            .collect();
        let viewed: BTreeSet<_> = updates
            .values()
            .filter(|update| update.transpose.is_some())
            .map(|update| update.producer)
            .collect();
        // Prefer the route starting before a consumed transpose. Its backing
        // is already contiguous when the single-term shape is admitted.
        updates.retain(|entry, _| !viewed.contains(entry));
        let facts = prepared.plan().facts();
        let links: BTreeMap<_, _> = updates
            .values()
            .filter_map(|update| {
                let next = updates.get(&update.exit)?;
                (next.peer == update.output
                    && facts.predecessors(next.entry as u32).ok()? == [update.consumer as u32]
                    && facts.read_roles(update.output).ok()?
                        == [Read::Action(next.consumer as u32)])
                .then_some((update.entry, next.entry))
            })
            .collect();
        let interior: BTreeSet<_> = links.values().copied().collect();
        updates
            .keys()
            .filter(|entry| !interior.contains(entry))
            .filter_map(|&entry| {
                // Bound the number of row factors kept live by the emitted loop.
                let terms: Vec<_> =
                    std::iter::successors(Some(entry), |site| links.get(site).copied())
                        .take(4)
                        .map(|site| updates[&site])
                        .collect();
                let last = terms.last()?;
                let exit = last.exit;
                let result_owner = layout.slot(last.output.get()) + super::ARRAY_OWNER;
                // One update also saves a matrix pass if a contraction consumes
                // it directly. The connected planner still checks every use and
                // the full region before it can bypass either operator.
                let feeds_column = columns.iter().any(|column| {
                    column.entry() == exit
                        && column.product == 1
                        && column.source.external[column.roots[0]] == last.output
                });
                if (terms.len() < 2 && !feeds_column)
                    || !can_resume(exit)
                    || owners.live_at_entry(entry, result_owner)
                    || terms[..terms.len() - 1].iter().any(|update| {
                        owners.live_at_entry(
                            exit,
                            layout.slot(update.output.get()) + super::ARRAY_OWNER,
                        )
                    })
                {
                    return None;
                }
                let base = terms[0].peer;
                let fixed_columns = prepared
                    .plan()
                    .inputs()
                    .iter()
                    .find(|input| input.value() == base)
                    .and_then(|input| compiler.matrix_shape(input.name()))
                    .and_then(|[_, columns]| usize::try_from(columns).ok())
                    .filter(|&columns| outer_updates::fits_unrolled_row(columns, terms.len()));
                Some(Self {
                    entry,
                    exit,
                    terms,
                    fixed_columns,
                    retire: owners.retire_bypass(entry, exit, &[result_owner]),
                })
            })
            .collect()
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> serde_json::Value {
        let sites: Vec<_> = self
            .terms
            .iter()
            .map(|term| {
                serde_json::json!({"product": term.producer, "consumer": term.consumer,
                "right_transposed": term.transpose.is_some()})
            })
            .collect();
        let mut summary =
            serde_json::json!({"entry": self.entry, "exit": self.exit, "updates": sites});
        if let Some(columns) = self.fixed_columns {
            summary["guarded_columns"] = columns.into();
        }
        summary
    }

    pub(in crate::native_artifact::program::compact) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        requires_source: FuncRef,
        unbounded: Option<Value>,
        after: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let ordinary = b.create_block();
        let inspect = b.create_block();
        let rejected = b.create_block();
        b.append_block_param(rejected, types::I64);
        b.set_cold_block(rejected);
        let unbounded = unbounded.unwrap_or_else(|| {
            let mode = b.ins().call(requires_source, &[arrays.heap]);
            let bounded = b.inst_results(mode)[0];
            b.ins().icmp_imm(IntCC::Equal, bounded, 0)
        });
        b.ins().brif(unbounded, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        let base = View::read(b, words, layout, self.terms[0].peer, rejected)?;
        let axes = [base.rows, base.columns];
        let mut updates = Vec::new();
        for term in &self.terms {
            let left = View::read(b, words, layout, term.left, rejected)?;
            let right = View::read(b, words, layout, term.right, rejected)?;
            let [inner, columns] = if let Some(transpose) = term.transpose {
                let axes = [right.columns, right.rows];
                transpose.check_shape(b, axes, rejected);
                axes
            } else {
                [right.rows, right.columns]
            };
            let left_vector = b.ins().icmp_imm(IntCC::Equal, left.columns, 1);
            let right_vector = b.ins().icmp_imm(IntCC::Equal, inner, 1);
            let rows = b.ins().icmp(IntCC::Equal, left.rows, base.rows);
            let columns = b.ins().icmp(IntCC::Equal, columns, base.columns);
            let vectors = b.ins().band(left_vector, right_vector);
            let exact = b.ins().band(rows, columns);
            let valid = b.ins().band(vectors, exact);
            guard(b, valid, rejected, INVALID);
            term.product.check_shape(b, axes, rejected);
            term.operation.check_shape(b, axes, rejected);
            updates.push(Update {
                left: left.data,
                right: right.data,
                operation: term.op,
                product_first: term.product_first,
            });
        }

        let last = self.terms.last().expect("connected updates");
        arrays.source(last.consumer);
        let mut result = arrays.allocate(
            b,
            base.len,
            layout.ty(last.output.get()).element()?,
            false,
            rejected,
        )?;
        let done = b.create_block();
        if let Some(columns) = self.fixed_columns {
            let fixed = b.create_block();
            let dynamic = b.create_block();
            let matches = b.ins().icmp_imm(IntCC::Equal, base.columns, columns as i64);
            b.ins().brif(matches, fixed, &[], dynamic, &[]);
            b.switch_to_block(fixed);
            outer_updates::emit_fixed_rows(
                b, base.data, &updates, result[0], base.rows, columns, done,
            );
            b.switch_to_block(dynamic);
        }
        outer_updates::emit(b, base.data, &updates, result[0], axes, done);
        b.switch_to_block(done);
        arrays.work(b, arrays::work_events::CELLS, |_| base.len);
        result[1] = base.len;
        [result[3], result[4]] = axes;
        arrays.retain(b, result[super::ARRAY_OWNER]);
        arrays::write(words, b, layout.slot(last.output.get()), &result);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(after, &[]);
        b.switch_to_block(rejected);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        arrays.source(self.entry);
        Ok(())
    }
}
