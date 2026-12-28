//! Carry two lexicographic extrema through a contiguous row range. Prove
//! both independent comparisons and the choice on equal keys. A new key
//! loads once and stays paired with its index while it remains an extremum.
use super::*;
#[derive(Default)]
pub(super) struct Order {
    pub(super) less: [bool; 2],
    pub(super) limit: Option<usize>,
    pub(super) table: Option<(usize, CellKind)>,
    pub(super) keys: Option<[u32; 2]>,
    pub(super) required: u32,
}

impl CellKind {
    // Keys do not participate in arithmetic. Preserve the stored type
    // through the loop and compare packed integers as unsigned values.
    fn load_key(self, b: &mut FunctionBuilder, addr: Value, offset: i32) -> Value {
        let ty = match self {
            Self::U32 => types::I32,
            Self::F64 => types::F64,
        };
        b.ins().load(ty, MemFlags::new(), addr, offset)
    }

    fn key_less(self, b: &mut FunctionBuilder, a: Value, x: Value) -> Value {
        match self {
            Self::U32 => b.ins().icmp(I::UnsignedLessThan, a, x),
            Self::F64 => f64_comparison(b, Op::F64Lt, a, x),
        }
    }

    fn key_equal(self, b: &mut FunctionBuilder, a: Value, x: Value) -> Value {
        match self {
            Self::U32 => b.ins().icmp(I::Equal, a, x),
            Self::F64 => f64_comparison(b, Op::F64Eq, a, x),
        }
    }
}

impl Order {
    pub(super) fn compare(&mut self, op: Op, x: Word, y: Word) -> Option<Word> {
        use Word::*;
        let (lt, eq) = match self.table?.1 {
            CellKind::F64 => (Op::F64Lt, Op::F64Eq),
            CellKind::U32 => (Op::U32Lt, Op::U32Eq),
        };
        Some(match (op, x, y) {
            (cmp, Key(i @ 1..=2, a), Key(0, b)) if cmp == lt && a == b => KeyLess(i, a),
            (cmp, Key(i @ 1..=2, a), Key(0, b)) if cmp == eq && a == b => KeyEqual(i, a),
            (Op::BoolAnd, KeyEqual(i, a), KeyLess(j, b)) if i == j => Tie(i, a, b),
            (Op::BoolOr, KeyLess(i, a), Tie(j, primary, b)) if i == j && a == primary => {
                if *self.keys.get_or_insert([a, b]) != [a, b] {
                    return None;
                }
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
        let (table, kind) = self.table.unwrap();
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
        let [primary, secondary] = self
            .keys
            .unwrap()
            .map(|col| (kind.bytes() * i64::from(col)) as i32);
        let shape = b.ins().icmp_imm(
            I::UnsignedGreaterThanOrEqual,
            columns,
            i64::from(self.required),
        );
        let ok = b.ins().band(zero, shape);
        check(b, ok, fallback);
        let first = b.ins().iadd_imm(start, -1);
        let source = b.ins().udiv(len, columns);
        let stride = b.ins().imul_imm(columns, kind.bytes());
        let valid = b.ins().umin(rows, source);
        let bound = b.ins().icmp(I::UnsignedLessThanOrEqual, count, valid);
        let more = b.ins().icmp(I::UnsignedLessThan, first, count);
        let range = b.ins().band(bound, more);
        check(b, range, fallback);
        let body = b.create_block();
        let done = b.create_block();
        let i = b.append_block_param(body, types::I64);
        let mut init = vec![first.into()];
        for pos in [base + 2, base + 3] {
            let id = words.read(b, pos);
            let row = b.ins().iadd_imm(id, -1);
            let readable = b.ins().icmp(I::UnsignedLessThan, row, valid);
            check(b, readable, fallback);
            let offset = b.ins().imul(row, stride);
            let addr = b.ins().iadd(ptr, offset);
            let x = kind.load_key(b, addr, primary);
            let y = kind.load_key(b, addr, secondary);
            for v in [id, x, y] {
                b.append_block_param(body, b.func.dfg.value_type(v));
                init.push(v.into());
            }
        }
        b.ins().jump(body, &init);
        b.switch_to_block(body);
        let offset = b.ins().imul(i, stride);
        let addr = b.ins().iadd(ptr, offset);
        let x = kind.load_key(b, addr, primary);
        let next = b.ins().iadd_imm(i, 1);
        let more = b.ins().icmp(I::UnsignedLessThan, next, count);
        // Strictly interior primary keys leave both extrema unchanged.
        // Ties, unordered keys and the last row use the original update.
        let low = b.block_params(body)[2];
        let high = b.block_params(body)[5];
        let above = kind.key_less(b, low, x);
        let below = kind.key_less(b, x, high);
        let interior = b.ins().band(above, below);
        let skip = b.ins().band(interior, more);
        let update = b.create_block();
        let mut carry = vec![next.into()];
        for &v in &b.block_params(body)[1..] {
            carry.push(v.into());
        }
        b.ins().brif(skip, body, &carry, update, &[]);
        b.switch_to_block(update);
        let y = kind.load_key(b, addr, secondary);
        let mut args = vec![next.into()];
        let mut winners = Vec::new();
        for offset in [1, 4] {
            let [best, a, c] = b.block_params(body)[offset..offset + 3] else {
                unreachable!()
            };
            let lt = kind.key_less(b, a, x);
            let eq = kind.key_equal(b, a, x);
            let secondary = kind.key_less(b, c, y);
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
        let mut result: Option<Order> = None;
        for mask in 0..4 {
            let order = Order {
                less: [mask & 1 != 0, mask & 2 != 0],
                ..Order::default()
            };
            let visit = Visit::trace(self, tail, false, Some(order))?;
            let mut next = visit.order?;
            if let Some(prior) = &result {
                if prior.table != next.table || prior.limit != next.limit || prior.keys != next.keys
                {
                    return None;
                }
                next.required = next.required.max(prior.required);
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
