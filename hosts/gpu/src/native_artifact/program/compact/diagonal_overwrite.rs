//! An F64 rectangular comprehension whose only changed cells are its diagonal.
//! The fill is a single immutable scalar word, and the other branch is the
//! original matrix at the same physical coordinates.
use super::*;
use mech_engine::native_artifact::{
    NativeMatchAction as Scalar, NativeMatchValue as Id, NativeProgramReadRole as Read,
    NativeScalarOp as Op,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Row,
    Column,
    Bool(bool),
    Fill(u32),
    Cell,
}

struct Body<'a> {
    region: &'a Region,
    plan: &'a Plan,
    read: u32,
    inner: u32,
    row_element: u32,
    inner_iteration: u32,
    latch: u32,
}

impl Body<'_> {
    fn result(&self, diagonal: bool) -> Option<Origin> {
        let mut values = BTreeMap::new();
        for c in self.plan.constants() {
            match c.constant().data() {
                mech_core::ValueData::Bool(value) => {
                    values.insert(c.value().get(), Origin::Bool(*value));
                }
                _ if self.plan.values()[c.value().get() as usize].scalar_kind()
                    == Some(NativeScalarKind::F64) =>
                {
                    values.insert(c.value().get(), Origin::Fill(c.value().get()));
                }
                _ => {}
            }
        }
        for &value in &self.region.captures {
            if self.plan.values()[value as usize].scalar_kind() == Some(NativeScalarKind::F64) {
                values.insert(value, Origin::Fill(value));
            }
        }
        values.insert(self.row_element, Origin::Row);
        values.insert(self.region.element, Origin::Column);
        let mut at = *self.region.body.first()?;
        let mut seen = BTreeSet::new();
        let mut result = None;
        while at != self.latch {
            if !self.region.body.contains(&at) || !seen.insert(at) {
                return None;
            }
            let block = self.plan.blocks().get(at as usize)?;
            match block.action() {
                // The rectangle binds its inner induction variable at the
                // first body block. Its tag was installed above.
                Action::CollectionElement { iteration }
                    if *iteration == self.inner_iteration && at == self.region.body[0] => {}
                Action::Scalar(Scalar::None) => {}
                Action::Scalar(Scalar::Copy { source, output }) => {
                    let v = *values.get(&source.get())?;
                    values.insert(output.get(), v);
                }
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => {
                    let [a, b] = operands.as_ref() else {
                        return None;
                    };
                    let (a, b) = (*values.get(&a.get())?, *values.get(&b.get())?);
                    let answer = match (a, b, op) {
                        (Origin::Row, Origin::Column, Op::U64Eq)
                        | (Origin::Column, Origin::Row, Op::U64Eq) => diagonal,
                        (Origin::Row, Origin::Column, Op::U64Ne)
                        | (Origin::Column, Origin::Row, Op::U64Ne) => !diagonal,
                        (Origin::Bool(a), Origin::Bool(b), Op::BoolEq) => a == b,
                        (Origin::Bool(a), Origin::Bool(b), Op::BoolNe) => a != b,
                        _ => return None,
                    };
                    values.insert(output.get(), Origin::Bool(answer));
                }
                Action::LibraryCall {
                    template,
                    operands,
                    output,
                } if at == self.read && template.primitive() == P::MatrixCellAccess => {
                    let [base, row, column] = operands.as_ref() else {
                        return None;
                    };
                    let [matrix] = self.region.matrices.as_slice() else {
                        return None;
                    };
                    if base.get() != matrix.value
                        || values.get(&row.get()) != Some(&Origin::Row)
                        || values.get(&column.get()) != Some(&Origin::Column)
                    {
                        return None;
                    }
                    values.insert(output.get(), Origin::Cell);
                }
                Action::CollectionPush { collection, value }
                    if *collection == self.inner
                        && value.get() == self.region.result
                        && result.is_none() =>
                {
                    result = Some(*values.get(&value.get())?);
                }
                _ => return None,
            }
            let boolean = |v: Id| match values.get(&v.get()) {
                Some(Origin::Bool(flag)) => Some(*flag),
                _ => None,
            };
            at = match block.terminator() {
                Terminator::Scalar(Branch::Jump(next)) => next,
                Terminator::Scalar(Branch::Branch { condition, yes, no }) => {
                    if boolean(condition)? { yes } else { no }
                }
                Terminator::Scalar(Branch::LiteralBranch {
                    left,
                    right,
                    yes,
                    no,
                }) => {
                    if boolean(left)? == boolean(right)? {
                        yes
                    } else {
                        no
                    }
                }
                _ => return None,
            };
        }
        result
    }
}

pub(super) struct Overwrite {
    pub(super) iteration: u32,
    inner: u32,
    source: usize,
    literal_product_fill: Option<(u32, u64)>,
    fill: usize,
    row_end: usize,
    canonical: Variable,
}

fn one_based_end(
    plan: &Plan,
    generator: &mech_engine::native_artifact::NativeCollectionLoop,
) -> Option<u32> {
    let Source::U64Range(range) = generator.source() else {
        return None;
    };
    let [first, last] = range.operands();
    if range.template().primitive() != P::RangeInclusive
        || !plan.constants().iter().any(|c| {
            c.value() == *first && matches!(c.constant().data(), mech_core::ValueData::U64(1))
        })
    {
        return None;
    }
    Some(last.get())
}

impl Overwrite {
    pub(super) fn canonical(&self) -> Variable {
        self.canonical
    }
    pub(super) fn gram_fill(&self, producer: usize) -> Option<u64> {
        let (site, fill) = self.literal_product_fill?;
        (site as usize == producer).then_some(fill)
    }

    pub(super) fn derive(
        b: &mut FunctionBuilder<'_>,
        plan: &Plan,
        layout: &Layout,
        owners: &OwnerFlow,
        region: &Region,
        zero: Value,
    ) -> Option<Self> {
        // The rectangle proof already seals the scalar body, sole-use inner
        // row and its transpose, horizontal append, exact captures and axes.
        let rect = region.rectangle.as_ref()?;
        if !region.range
            || region.transpose.is_some()
            || region.reduction.is_some()
            || !region.nested.is_empty()
            || region.output_width != 8
            || plan.values()[region.result as usize].scalar_kind() != Some(NativeScalarKind::F64)
        {
            return None;
        }
        let Loop::Collection(outer) = plan.iterations().get(region.iteration as usize)? else {
            return None;
        };
        let Loop::Collection(inner) = plan.iterations().get(rect.inner_iteration as usize)? else {
            return None;
        };
        one_based_end(plan, outer)?;
        let row_end = one_based_end(plan, inner)?;
        let [read] = region.reads.as_slice() else {
            return None;
        };
        let [matrix] = region.matrices.as_slice() else {
            return None;
        };
        if read.matrix != 0 || matrix.width != 8 {
            return None;
        }
        if rect.elided_values.iter().any(|&value| {
            layout.ty(value).owners.iter().any(|&lane| {
                owners.live_at_entry(region.header as usize, layout.slot(value) + lane)
            })
        }) {
            return None;
        }
        let body = Body {
            region,
            plan,
            read: read.site,
            inner: rect.inner_collection,
            row_element: rect.inner_element,
            inner_iteration: rect.inner_iteration,
            latch: inner.latch(),
        };
        let Origin::Fill(fill) = body.result(true)? else {
            return None;
        };
        if body.result(false)? != Origin::Cell {
            return None;
        }
        let source = layout.slot(matrix.value);
        let owner = source + ARRAY_OWNER;
        if !owners.live_at_entry(region.header as usize, owner)
            || owners.live_at_entry(region.exit as usize, owner)
        {
            return None;
        }
        let facts = plan.facts();
        let [definition] = facts.definition_sites(matrix.value).ok()? else {
            return None;
        };
        let site = definition.site()?;
        let Action::LibraryCall {
            template, output, ..
        } = plan.blocks().get(site as usize)?.action()
        else {
            return None;
        };
        // These ordinary numeric operators allocate new row-major output. A
        // transpose or another view can borrow data visibly owned by a caller.
        if !(template.f64_matrix_product()
            || template.f64_matrix_unary_op().is_some()
            || template.f64_matrix_sum_axis().is_some()
            || template.f64_matrix_binary_op().is_some())
            || output.get() != matrix.value
            || facts.read_roles(*output).ok()? != [Read::Action(read.site)]
            || !facts.strictly_dominates(site, region.header).ok()?
        {
            return None;
        }
        // The same-cell read can affect the result only off the diagonal.
        // Keep the output fully initialized with the original geometry for
        // checked replay, even when the producer skips dead diagonal dots.
        let literal_product_fill = template
            .f64_matrix_product()
            .then(|| {
                plan.constants().iter().find_map(|constant| {
                    if constant.value().get() != fill {
                        return None;
                    }
                    let mech_core::ValueData::F64(bits) = constant.constant().data() else {
                        return None;
                    };
                    Some((site, bits.bits()))
                })
            })
            .flatten();
        Some(Self {
            iteration: region.iteration,
            inner: rect.inner_collection,
            source,
            literal_product_fill,
            fill: layout.slot(fill),
            row_end: layout.slot(row_end),
            canonical: variable(b, zero),
        })
    }

    pub(super) fn emit<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        collections: &Collections,
        arrays: &Arrays,
        collection: u32,
        cursor: &Cursor,
        exit: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let ordinary = b.create_block();
        let source = [0, 1, 2, 3, 4, 5].map(|i| words.read(b, self.source + i));
        let [data, cells, capacity, rows, cols, owner] = source;
        let fill = words.read(b, self.fill);
        let row_count = words.read(b, self.row_end);
        let count = b.use_var(cursor.count);
        let first = b.use_var(cursor.start);
        let index = b.use_var(cursor.index);
        let outer = collections.view(b, collection);
        let inner = collections.view(b, self.inner);
        let known =
            b.use_var(collections.rows_set[collection as usize].expect("proved block collection"));
        let unset = b.ins().icmp_imm(IntCC::Equal, known, 0);
        let same = b.ins().icmp(IntCC::Equal, outer[3], rows);
        let mut ok = b.ins().bor(unset, same);
        for word in [index, outer[1], outer[2], outer[5], inner[5]] {
            let zero = b.ins().icmp_imm(IntCC::Equal, word, 0);
            ok = b.ins().band(ok, zero);
        }
        let maxrows = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            row_count,
            MAX_RANGE_LENGTH as i64,
        );
        let forward = b.ins().icmp_imm(IntCC::Equal, first, 1);
        let has_rows = b.ins().icmp_imm(IntCC::NotEqual, rows, 0);
        let has_columns = b.ins().icmp_imm(IntCC::NotEqual, cols, 0);
        let (product, overflow) = b.ins().umul_overflow(rows, cols);
        let exact_product = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        let addressable = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            cells,
            (isize::MAX / 8) as i64,
        );
        for bit in [
            maxrows,
            forward,
            has_rows,
            has_columns,
            exact_product,
            addressable,
        ] {
            ok = b.ins().band(ok, bit)
        }
        for (left, right) in [
            (rows, row_count),
            (cols, count),
            (cells, product),
            (cells, capacity),
        ] {
            let eq = b.ins().icmp(IntCC::Equal, left, right);
            ok = b.ins().band(ok, eq)
        }
        let mode = b.create_block();
        b.ins().brif(ok, mode, &[], ordinary, &[]);
        b.switch_to_block(mode);
        let requires =
            arrays::declare_import(module, "mech_compact_requires_source_allocations", 1, 1)?;
        let requires = module.declare_func_in_func(requires, b.func);
        let call = b.ins().call(requires, &[arrays.heap]);
        let bounded = b.inst_results(call)[0];
        let inspect = b.create_block();
        b.ins().brif(bounded, ordinary, &[], inspect, &[]);
        b.switch_to_block(inspect);
        let unique = arrays::declare_import(module, "mech_compact_exclusive_f64", 4, 1)?;
        let unique = module.declare_func_in_func(unique, b.func);
        let call = b.ins().call(unique, &[arrays.heap, owner, data, cells]);
        let private = b.inst_results(call)[0];
        let update = b.create_block();
        b.ins().brif(private, update, &[], ordinary, &[]);
        b.switch_to_block(update);
        // All fallible source work is discharged before changing this private
        // result. No arithmetic is performed on any F64 bits, including NaNs.
        let length = b.ins().umin(rows, cols);
        let stride = b.ins().iadd_imm(cols, 1);
        let stride = b.ins().ishl_imm(stride, 3);
        let loop_head = b.create_block();
        b.append_block_param(loop_head, types::I64);
        b.append_block_param(loop_head, types::I64);
        b.ins().jump(loop_head, &[data.into(), length.into()]);
        b.switch_to_block(loop_head);
        let at = b.block_params(loop_head)[0];
        let left = b.block_params(loop_head)[1];
        b.ins().store(MemFlags::new(), fill, at, 0);
        let left = b.ins().iadd_imm(left, -1);
        let next = b.ins().iadd(at, stride);
        let done = b.create_block();
        b.ins()
            .brif(left, loop_head, &[next.into(), left.into()], done, &[]);
        b.switch_to_block(done);
        arrays.work(b, arrays::work_events::CELLS, |_| length);
        arrays.work(b, arrays::work_events::PHASE, |b| {
            b.ins().iconst(types::I64, 1)
        });
        collections.replace(b, arrays, collection, &source, error);
        let one = b.ins().iconst(types::I64, 1);
        b.def_var(
            collections.rows_set[collection as usize].expect("proved block collection"),
            one,
        );
        b.def_var(self.canonical, one);
        b.def_var(cursor.index, count);
        b.ins().jump(exit, &[]);
        b.switch_to_block(ordinary);
        Ok(())
    }
}

#[cfg(test)]
#[path = "diagonal_overwrite_tests.rs"]
mod tests;
