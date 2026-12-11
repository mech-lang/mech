use super::Op;
use super::{MAX_NODES, NODE_BYTES, fixed_work};
use crate::native_artifact::CompactPortKind;
use std::collections::BTreeMap;

#[path = "production_work_sums.rs"]
mod sums;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Serialize)]
pub(in crate::native_artifact::program) struct Expr(usize);

#[derive(Clone, Default)]
pub(in crate::native_artifact::program) struct WorkDag {
    nodes: Vec<[u64; 3]>,
    interned: BTreeMap<[u64; 3], Expr>,
}

impl WorkDag {
    fn intern(&mut self, record: [u64; 3]) -> Expr {
        *self.interned.entry(record).or_insert_with(|| {
            let id = Expr(self.nodes.len());
            self.nodes.push(record);
            id
        })
    }

    pub fn constant(&mut self, value: u64) -> Expr {
        self.intern([Op::Constant as u64, value, 0])
    }

    pub fn row_length(&mut self, index: usize, kind: CompactPortKind) -> Option<Expr> {
        kind.element_bytes()?;
        Some(self.intern([Op::RowLength as u64, index as u64, kind as u64]))
    }

    pub fn constant_value(&self, value: Expr) -> Option<u64> {
        let [op, value, _] = self.nodes[value.0];
        (op == Op::Constant as u64).then_some(value)
    }

    pub fn binary(&mut self, op: Op, left: Expr, right: Expr) -> Option<Expr> {
        if op.references() != 2 {
            return None;
        }
        let a = self.constant_value(left);
        let b = self.constant_value(right);
        if let (Some(a), Some(b)) = (a, b) {
            return Some(self.constant(op.evaluate(a, b)?));
        }
        match op {
            Op::Add | Op::Maximum if a == Some(0) => return Some(right),
            Op::Add | Op::Maximum if b == Some(0) => return Some(left),
            Op::Multiply if a == Some(1) => return Some(right),
            Op::Multiply if b == Some(1) => return Some(left),
            Op::Multiply | Op::Minimum if a == Some(0) || b == Some(0) => {
                return Some(self.constant(0));
            }
            Op::Minimum | Op::Maximum if left == right => return Some(left),
            _ => {}
        }
        let (a, b) = (left.min(right), left.max(right));
        Some(self.intern([op as u64, a.0 as u64, b.0 as u64]))
    }

    pub fn with_constant(&mut self, op: Op, left: Expr, right: u64) -> Option<Expr> {
        if op.references() != 1 || (op == Op::FloorDivide && right == 0) {
            return None;
        }
        if let Some(value) = self.constant_value(left) {
            return Some(self.constant(op.evaluate(value, right)?));
        }
        Some(self.intern([op as u64, left.0 as u64, right]))
    }

    pub fn records(&self) -> &[[u64; 3]] {
        &self.nodes
    }

    pub fn record(&self, expression: Expr) -> [u64; 3] {
        self.nodes[expression.0]
    }

    fn live_nodes(&self, root: Expr) -> Option<Vec<bool>> {
        let mut live = vec![false; root.0 + 1];
        live[root.0] = true;
        for i in (0..=root.0).rev() {
            if live[i] {
                let [op, left, right] = self.nodes[i];
                for &reference in &[left, right][..Op::decode(op)?.references()] {
                    live[reference as usize] = true;
                }
            }
        }
        Some(live)
    }

    // Every maximum and sum on this path evaluates both nonnegative inputs
    // before evaluating itself. Removing a maximum with an existing ancestor
    // preserves both its value and overflow refusal.
    fn includes_work(&self, total: Expr, part: Expr, depth: u8) -> bool {
        if total == part {
            return true;
        }
        if depth == 0 || total < part {
            return false;
        }
        let [op, left, right] = self.record(total);
        matches!(Op::decode(op), Some(Op::Add | Op::Maximum))
            && [right, left].into_iter().any(|at| self.includes_work(Expr(at as usize), part, depth - 1))
    }

    fn split_offset(&self, value: Expr) -> (Expr, u64) {
        let [op, left, right] = self.record(value);
        if op == Op::Add as u64 {
            let (a, b) = (Expr(left as usize), Expr(right as usize));
            if let Some(offset) = self.constant_value(a) {
                return (b, offset);
            }
            if let Some(offset) = self.constant_value(b) {
                return (a, offset);
            }
        }
        (value, 0)
    }

    // With nonnegative terms, (x + c) + d and x + (c + d) overflow
    // on exactly the same inputs. Keep the original sum if c + d overflows.
    fn combine_offsets(&mut self, a: Expr, b: Expr) -> Option<Expr> {
        let (value, extra) = if let Some(extra) = self.constant_value(a) {
            (b, extra)
        } else {
            (a, self.constant_value(b)?)
        };
        let (base, offset) = self.split_offset(value);
        if base == value {
            return None;
        }
        let combined = self.constant(offset.checked_add(extra)?);
        self.binary(Op::Add, base, combined)
    }

    fn lower_bound(&self, value: Expr, bounds: &[u64]) -> Option<u64> {
        let [code, left, right] = self.record(value);
        let op = Op::decode(code)?;
        let bound = |index: u64| bounds[index as usize];
        Some(match op {
            Op::Constant => left,
            Op::RowLength => 0,
            Op::Add => bound(left).saturating_add(bound(right)),
            Op::Multiply => bound(left).saturating_mul(bound(right)),
            Op::Minimum => bound(left).min(bound(right)),
            Op::Maximum => bound(left).max(bound(right)),
            Op::FloorDivide => bound(left).checked_div(right)?,
            Op::SaturatingSubtract => bound(left).saturating_sub(right),
        })
    }

    fn compact(&self, root: Expr, live: &[bool]) -> Option<(Self, Expr)> {
        const MAX_ANCESTOR_DEPTH: u8 = 8;
        let mut result = Self::default();
        let mut mapped = vec![Expr(0); live.len()];
        let mut bounds = Vec::new();
        for (i, &needed) in live.iter().enumerate() {
            if !needed {
                continue;
            }
            let [code, left, right] = self.nodes[i];
            let op = Op::decode(code)?;
            let mut args = [left, right];
            for arg in &mut args[..op.references()] {
                *arg = mapped[*arg as usize].0 as u64;
            }
            if op.references() == 2 {
                args.sort_unstable();
            }
            let [a, b] = args.map(|id| Expr(id as usize));
            let selected = match op {
                Op::Add => result.combine_offsets(a, b),
                Op::Maximum => {
                    // For a common base, the larger offset preserves every
                    // overflow refusal of the smaller branch as well.
                    let (base_a, offset_a) = result.split_offset(a);
                    let (base_b, offset_b) = result.split_offset(b);
                    if base_a == base_b {
                        Some(if offset_a >= offset_b { a } else { b })
                    } else {
                        [(a, b), (b, a)].into_iter().find_map(|(part, total)| {
                            (result.constant_value(part).is_some_and(|value| value <= bounds[total.0])
                                || result.includes_work(total, part, MAX_ANCESTOR_DEPTH))
                            .then_some(total)
                        })
                    }
                }
                _ => None,
            };
            let selected = selected.unwrap_or_else(|| result.intern([code, args[0], args[1]]));
            while bounds.len() < result.nodes.len() {
                bounds.push(result.lower_bound(Expr(bounds.len()), &bounds)?);
            }
            mapped[i] = selected;
        }
        Some((result, mapped[root.0]))
    }

    pub fn encode(
        &self,
        root: Expr,
        selected_fixed: u64,
        ports: u64,
        heap: bool,
    ) -> Option<(u64, Vec<u8>)> {
        if selected_fixed == 0 {
            return None;
        }
        let live = self.live_nodes(root)?;
        let compacted;
        let (dag, live) = if live.iter().filter(|&&needed| needed).count() > MAX_NODES {
            compacted = self.compact(root, &live)?;
            (&compacted.0, compacted.0.live_nodes(compacted.1)?)
        } else {
            (self, live)
        };
        let count = live.iter().filter(|&&needed| needed).count();
        if count > MAX_NODES {
            return None;
        }
        // Keep the existing encoding when factoring does not save work.
        // The initial cap also bounds the number of input expressions seen
        // by the sum pass, including heavily shared subgraphs.
        let (factored, needed) = dag.factor_sums(&live)?;
        let reduced = needed.iter().filter(|&&needed| needed).count();
        let (dag, live, count) = if reduced < count {
            (&factored, needed, reduced)
        } else {
            (dag, live, count)
        };
        let fixed = fixed_work(ports, heap, count, selected_fixed)?;
        let mut records = Vec::with_capacity(24 + count * NODE_BYTES);
        for header in [count as u64, count as u64 - 1, selected_fixed] {
            records.extend(header.to_le_bytes());
        }
        let mut mapped = vec![0_u64; live.len()];
        let mut emitted = 0;
        for (i, &needed) in live.iter().enumerate() {
            if !needed {
                continue;
            }
            let [op, left, right] = dag.nodes[i];
            let mut args = [left, right];
            for arg in &mut args[..Op::decode(op)?.references()] {
                *arg = mapped[*arg as usize];
            }
            records.extend(op.to_le_bytes());
            for arg in args {
                records.extend(arg.to_le_bytes());
            }
            mapped[i] = emitted;
            emitted += 1;
        }
        Some((fixed, records))
    }
}
