//! Carry two lexicographic extrema through a contiguous row range. Prove
//! both independent comparisons and the choice on equal keys. A new key
//! loads once and stays paired with its index while it remains an extremum.
use super::*;
#[derive(Default)]
pub(super) struct Order {
    pub(super) less: [bool; 2],
    pub(super) limit: Option<usize>,
    pub(super) table: Option<usize>,
}

impl Order {
    pub(super) fn compare(&self, op: Op, x: Word, y: Word) -> Option<Word> {
        use Word::*;
        Some(match (op, x, y) {
            (Op::F64Lt, Key(i @ 1..=2, 1), Key(0, 1)) => FirstLess(i),
            (Op::F64Eq, Key(i @ 1..=2, 1), Key(0, 1)) => FirstEqual(i),
            (Op::F64Lt, Key(i @ 1..=2, 2), Key(0, 2)) => SecondLess(i),
            (Op::BoolAnd, FirstEqual(i), SecondLess(j)) if i == j => Tie(i),
            (Op::BoolOr, FirstLess(i), Tie(j)) if i == j => {
                Bits(u64::from(self.less[usize::from(i - 1)]))
            }
            _ => return None,
        })
    }

    pub(super) fn emit(
        &self,
        b: &mut FunctionBuilder,
        words: &Words,
        base: usize,
        owners: &[usize],
    ) {
        let fallback = b.create_block();
        let table = self.table.unwrap();
        let count = words.read(b, self.limit.unwrap());
        let ptr = words.read(b, table);
        let len = words.read(b, table + 1);
        let rows = words.read(b, table + 3);
        let columns = words.read(b, table + 4);
        for &offset in owners {
            let owner = words.read(b, base + offset);
            let inactive = b.ins().icmp_imm(I::Equal, owner, 0);
            check(b, inactive, fallback);
        }
        let tag = words.read(b, base);
        let start = words.read(b, base + 1);
        let zero = b.ins().icmp_imm(I::Equal, tag, 0);
        let shape = b.ins().icmp_imm(I::Equal, columns, 2);
        let ok = b.ins().band(zero, shape);
        let first = b.ins().iadd_imm(start, -1);
        let source = b.ins().ushr_imm(len, 1);
        let valid = b.ins().umin(rows, source);
        let bound = b.ins().icmp(I::UnsignedLessThanOrEqual, count, valid);
        let more = b.ins().icmp(I::UnsignedLessThan, first, count);
        let range = b.ins().band(bound, more);
        let ready = b.ins().band(ok, range);
        check(b, ready, fallback);
        let body = b.create_block();
        let done = b.create_block();
        let i = b.append_block_param(body, types::I64);
        let mut init = vec![first.into()];
        for pos in [base + 2, base + 3] {
            let id = words.read(b, pos);
            let a = row_address(b, ptr, valid, 2, id, fallback);
            let x = b.ins().load(types::F64, MemFlags::new(), a, 0);
            let y = b.ins().load(types::F64, MemFlags::new(), a, 8);
            for v in [id, x, y] {
                b.append_block_param(body, b.func.dfg.value_type(v));
                init.push(v.into());
            }
        }
        b.ins().jump(body, &init);
        b.switch_to_block(body);
        let offset = b.ins().ishl_imm(i, 4);
        let addr = b.ins().iadd(ptr, offset);
        let x = b.ins().load(types::F64, MemFlags::new(), addr, 0);
        let y = b.ins().load(types::F64, MemFlags::new(), addr, 8);
        let next = b.ins().iadd_imm(i, 1);
        let mut args = vec![next.into()];
        let mut winners = Vec::new();
        for offset in [1, 4] {
            let [best, a, c] = b.block_params(body)[offset..offset + 3] else {
                unreachable!()
            };
            let lt = f64_comparison(b, Op::F64Lt, a, x);
            let eq = f64_comparison(b, Op::F64Eq, a, x);
            let secondary = f64_comparison(b, Op::F64Lt, c, y);
            let tie = b.ins().band(eq, secondary);
            let less = b.ins().bor(lt, tie);
            let mut choose = |old, new| {
                if offset == 1 {
                    b.ins().select(less, old, new)
                } else {
                    b.ins().select(less, new, old)
                }
            };
            let id = choose(best, next);
            winners.push(id);
            for v in [id, choose(a, x), choose(c, y)] {
                args.push(v.into());
            }
        }
        let more = b.ins().icmp(I::UnsignedLessThan, next, count);
        b.ins().brif(more, body, &args, done, &[]);
        b.switch_to_block(done);
        let end = b.ins().iadd_imm(count, 1);
        words.write(b, base + 1, end);
        words.write(b, base + 2, winners[0]);
        words.write(b, base + 3, winners[1]);
        b.ins().jump(fallback, &[]);
        b.switch_to_block(fallback);
    }
}

impl Input<'_> {
    pub(super) fn order(&self, tail: &NativeTailLoop) -> Option<Order> {
        let ty = self.layout.ty(tail.carrier().get());
        let LayoutKind::Tagged(variants) = &ty.kind else {
            return None;
        };
        let first = variants.first()?;
        let active = first.ty.as_ref()?;
        if first.offset != 1
            || active.words != 3
            || ty.words > 32
            || active.fields().ok()?.iter().any(|f| f.ty.kind != INDEX)
        {
            return None;
        }
        let mut sites = BTreeSet::new();
        let mut inactive = BTreeSet::new();
        let mut result = None;
        for mask in 0..4 {
            let order = Order {
                less: [mask & 1 != 0, mask & 2 != 0],
                ..Order::default()
            };
            let visit = Visit::trace(self, tail, false, Some(order))?;
            let next = visit.order?;
            if result
                .as_ref()
                .is_some_and(|r: &Order| r.table != next.table || r.limit != next.limit)
            {
                return None;
            }
            result = Some(next);
            for (&id, values) in &visit.values {
                for &slot in &self.layout.ty(id).owners {
                    if values.get(slot) != Some(&Word::Bits(0)) {
                        return None;
                    }
                    inactive.insert(self.layout.slot(id) + slot);
                }
            }
            sites.extend(visit.sites);
        }
        if !self.closed(&sites, tail.latch() as usize, &inactive) {
            return None;
        }
        result
    }
}
