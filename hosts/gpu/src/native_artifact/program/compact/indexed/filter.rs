//! A stable filter can write into the unused suffix of its own builder.
//! Stop at growth and let the original push own the allocation and status.
use super::*;

use mech_engine::ComprehensionKind;

pub(super) struct Filter {
    pub(super) width: IndexWidth,
    pub(super) formula: Formula,
    pub(super) source: Option<usize>,
    pub(super) collection: u32,
    pub(super) predicate: (Op, usize, usize),
}

impl Input<'_> {
    pub(super) fn filter(&self, iteration: u32) -> Option<Filter> {
        let Loop::Collection(cursor) = &self.plan.iterations()[iteration as usize] else {
            return None;
        };
        let collection = cursor.collection();
        let def = &self.plan.collections()[collection as usize];
        let item = cursor.element()?;
        let width = IndexWidth::of(self.layout.ty(def.output().get()).element().ok()?)?;
        let input_width = IndexWidth::of(self.layout.ty(item.get()))?;
        let narrow = width == IndexWidth::U32 && input_width == IndexWidth::U64;
        if def.kind() != ComprehensionKind::Matrix
            || def.generators() != [iteration]
            || (width != input_width && !narrow)
        {
            return None;
        }
        let source = match cursor.source() {
            Source::Value(id) => {
                if narrow || IndexWidth::of(self.layout.ty(id.get()).element().ok()?)? != width {
                    return None;
                }
                Some(self.layout.slot(id.get()))
            }
            Source::U64Range(_) => None,
        };
        let mut formula = Formula::default();
        let mut sites = BTreeSet::new();
        let mut site = cursor.body();
        let mut predicate = None;
        let mut pushed = false;
        let mut row = item;
        let mut emitted = (!narrow).then_some(item);
        while site != cursor.latch() {
            let at = site as usize;
            let block = self.plan.blocks().get(at)?;
            if !sites.insert(at) || sites.len() > 64 || block.iteration() != Some(iteration) {
                return None;
            }
            if site == cursor.body() {
                if !matches!(block.action(),Action::CollectionElement{iteration:i} if *i==iteration)
                {
                    return None;
                }
            } else if predicate.is_some() {
                match block.action() {
                    Action::Scalar(Scalar::None) => (),
                    Action::Scalar(Scalar::Primitive {
                        op: Op::U64ToU32,
                        operands,
                        output,
                    }) if emitted.is_none() && operands.as_ref() == [item] => {
                        emitted = Some(*output)
                    }
                    Action::CollectionPush {
                        collection: c,
                        value,
                    } if *c == collection && Some(*value) == emitted && !pushed => pushed = true,
                    _ => return None,
                }
            } else if let Action::Scalar(Scalar::Primitive {
                op: op @ (Op::F64Gt | Op::F64Ge | Op::F64Lt | Op::F64Le | Op::F64Eq | Op::F64Ne),
                operands,
                output,
            }) = block.action()
            {
                let Term::Scalar(Branch::Branch { condition, yes, no }) = block.terminator() else {
                    return None;
                };
                if no != cursor.latch() || condition != *output {
                    return None;
                }
                let &[l, r] = operands.as_ref() else {
                    return None;
                };
                predicate = Some((*op, formula.operand(self, l)?, formula.operand(self, r)?));
                site = yes;
                continue;
            } else if let Action::Scalar(Scalar::Primitive {
                op: Op::U32ToU64,
                operands,
                output,
            }) = block.action()
                && input_width == IndexWidth::U32
                && row == item
                && operands.as_ref() == [item]
            {
                row = *output;
            } else {
                formula.extend(self, at, row)?;
            }
            let Term::Scalar(Branch::Jump(next)) = block.terminator() else {
                return None;
            };
            site = next;
        }
        if !pushed
            || !formula
                .steps
                .iter()
                .any(|s| matches!(s, Step::Cell { row: None, .. }))
            || !self.closed(&sites, cursor.latch() as usize, &BTreeSet::new())
        {
            return None;
        }
        Some(Filter {
            width,
            formula,
            source,
            collection,
            predicate: predicate?,
        })
    }

    pub(in crate::native_artifact::program::compact) fn emit_filter<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder,
        words: &Words,
        collections: &Collections,
        iteration: u32,
    ) -> Result<bool, NativeCompileError> {
        let Some(filter) = self.filter(iteration) else {
            return Ok(false);
        };
        if filter.width != IndexWidth::U64 {
            return Ok(false);
        }
        let Some((index, count, start)) =
            collections.scan_cursor(b, iteration, filter.source.is_none())
        else {
            return Ok(false);
        };
        let mut view = collections.view(b, filter.collection);
        let fallback = b.create_block();
        let more = b.ins().icmp(I::UnsignedLessThan, index, count);
        check(b, more, fallback);
        let available = b.create_block();
        let owned = b.create_block();
        let empty = b.ins().icmp_imm(I::Equal, view[2], 0);
        b.ins().brif(empty, available, &[], owned, &[]);
        b.switch_to_block(owned);
        check(b, view[5], fallback);
        let refs = b.ins().load(types::I64, MemFlags::new(), view[5], 0);
        let unique = b.ins().icmp_imm(I::Equal, refs, 1);
        b.ins().brif(unique, available, &[], fallback, &[]);
        b.switch_to_block(available);
        let source = filter
            .source
            .map(|slot| words.read(b, slot))
            .or(start)
            .unwrap();
        let bound = filter.formula.bind(b, words, fallback);
        let [next, size] = bound.call(
            module,
            b,
            [source, index, count, view[0], view[1], view[2]],
            |b, bound, args| filter.kernel(b, bound, args),
        )?;
        view[1] = size;
        view[4] = size;
        collections.commit_scan(b, iteration, filter.collection, next, &view);
        b.ins().jump(fallback, &[]);
        b.switch_to_block(fallback);
        Ok(true)
    }
}

impl Filter {
    fn item(
        &self,
        b: &mut FunctionBuilder,
        bound: &Bound,
        source: Value,
        i: Value,
        miss: Block,
    ) -> (Value, Value) {
        let item = if self.source.is_some() {
            let offset = b.ins().ishl_imm(i, 3);
            let cell = b.ins().iadd(source, offset);
            b.ins().load(types::I64, MemFlags::new(), cell, 0)
        } else {
            b.ins().iadd(source, i)
        };
        let values = if self.source.is_some() {
            self.formula.eval(b, bound, item, miss)
        } else {
            // kernel checked the full unit-stride range against logical
            // rows and initialized storage, including its one-based start.
            let offset = b.ins().imul_imm(i, self.formula.stride());
            let addr = b.ins().iadd(bound.ptr, offset);
            self.formula.eval_at(b, bound, addr, miss)
        };
        let (op, l, r) = self.predicate;
        (item, f64_comparison(b, op, values[l], values[r]))
    }

    fn kernel(
        &self,
        b: &mut FunctionBuilder,
        mut bound: Bound,
        [src, index, count, dst, length, capacity]: [Value; 6],
    ) {
        let miss = b.create_block();
        b.set_cold_block(miss);
        // A range consists of count consecutive indices. Prove its extent
        // by subtraction so neither endpoint arithmetic nor a zero start
        // can wrap into a valid row. On failure replay at the same cursor.
        if self.source.is_none() {
            let base = b.ins().iadd_imm(src, -1);
            let start_ok = b.ins().icmp(I::UnsignedLessThan, base, bound.rows);
            let available = b.ins().isub(bound.rows, base);
            let fits = b.ins().icmp(I::UnsignedLessThanOrEqual, count, available);
            let ok = b.ins().band(start_ok, fits);
            check(b, ok, miss);
            let offset = b.ins().imul_imm(base, self.formula.stride());
            bound.ptr = b.ins().iadd(bound.ptr, offset);
        }
        let bound = &bound;
        let mut first = index;
        let mut size = length;
        // Leave allocation to the original append. A miss only dirties the
        // unpublished suffix, so replay begins at the original cursor.
        for group in [4, 1] {
            let test = b.create_block();
            let body = b.create_block();
            let done = b.create_block();
            let i = b.append_block_param(test, types::I64);
            let len = b.append_block_param(test, types::I64);
            b.ins().jump(test, &[first.into(), size.into()]);
            b.switch_to_block(test);
            let rest = b.ins().isub(count, i);
            let space = b.ins().isub(capacity, len);
            let limit = b.ins().umin(rest, space);
            let again = b
                .ins()
                .icmp_imm(I::UnsignedGreaterThanOrEqual, limit, group);
            b.ins().brif(again, body, &[], done, &[]);
            b.switch_to_block(body);
            let mut items = Vec::new();
            for k in 0..group {
                let at = b.ins().iadd_imm(i, k);
                items.push(self.item(b, bound, src, at, miss));
            }
            if self.source.is_some() && group == 4 {
                self.formula
                    .prefetch(b, bound, (src, IndexWidth::U64), i, count, rest);
            }
            let mut out = len;
            for (item, keep) in items {
                out = put_index(b, (dst, IndexWidth::U64), out, item, keep);
            }
            let next = b.ins().iadd_imm(i, group);
            b.ins().jump(test, &[next.into(), out.into()]);
            b.switch_to_block(done);
            first = i;
            size = len;
        }
        // With no space left, skip only discarded items. The source
        // cursor sees the first item that actually requires growth.
        let test = b.create_block();
        let body = b.create_block();
        let done = b.create_block();
        let i = b.append_block_param(test, types::I64);
        b.ins().jump(test, &[first.into()]);
        b.switch_to_block(test);
        let more = b.ins().icmp(I::UnsignedLessThan, i, count);
        b.ins().brif(more, body, &[], done, &[]);
        b.switch_to_block(body);
        let (_, keep) = self.item(b, bound, src, i, miss);
        let next = b.ins().iadd_imm(i, 1);
        b.ins().brif(keep, done, &[], test, &[next.into()]);
        b.switch_to_block(done);
        b.ins().return_(&[i, size]);
        b.switch_to_block(miss);
        b.ins().return_(&[index, length]);
    }
}
