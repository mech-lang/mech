use super::Op;
use super::{MAX_NODES, NODE_BYTES, fixed_work};
use crate::native_artifact::CompactPortKind;
use std::collections::BTreeMap;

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
        let mut live = vec![false; root.0 + 1];
        live[root.0] = true;
        for i in (0..=root.0).rev() {
            if !live[i] {
                continue;
            }
            let [op, left, right] = self.nodes[i];
            for &reference in &[left, right][..Op::decode(op)?.references()] {
                live[reference as usize] = true;
            }
        }
        let count = live.iter().filter(|&&needed| needed).count();
        if count > MAX_NODES {
            return None;
        }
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
            let [op, left, right] = self.nodes[i];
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
