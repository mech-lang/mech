//! Input-dependent work for a production entry. The common header is followed
//! by [node count, work root, selected fixed work], three words per expression
//! node, and the existing port records.

use super::{
    CompactContract, CompactInput,
    contract::{HEADER, word, wrapper_work},
};
use arrayvec::ArrayVec;

const DAG_HEADER: usize = HEADER + 24;
const NODE_BYTES: usize = 24;
// Bound the allocation-free evaluation stack. Only nodes needed by the
// serialized work root count toward this limit.
const MAX_NODES: usize = 2048;
const EVALUATE_BASE: u64 = 16;
const WORK_PER_NODE: u64 = 64;

#[repr(u64)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact::program) enum Op {
    Constant = 0,
    RowLength = 1,
    Add = 2,
    Multiply = 3,
    Minimum = 4,
    Maximum = 5,
    FloorDivide = 6,
    SaturatingSubtract = 7,
}

impl Op {
    fn decode(value: u64) -> Option<Self> {
        Some(match value {
            0 => Self::Constant,
            1 => Self::RowLength,
            2 => Self::Add,
            3 => Self::Multiply,
            4 => Self::Minimum,
            5 => Self::Maximum,
            6 => Self::FloorDivide,
            7 => Self::SaturatingSubtract,
            _ => return None,
        })
    }

    fn references(self) -> usize {
        match self {
            Self::Constant | Self::RowLength => 0,
            Self::FloorDivide | Self::SaturatingSubtract => 1,
            Self::Add | Self::Multiply | Self::Minimum | Self::Maximum => 2,
        }
    }

    fn evaluate(self, left: u64, right: u64) -> Option<u64> {
        match self {
            Self::Add => left.checked_add(right),
            Self::Multiply => left.checked_mul(right),
            Self::Minimum => Some(left.min(right)),
            Self::Maximum => Some(left.max(right)),
            Self::FloorDivide => left.checked_div(right),
            Self::SaturatingSubtract => Some(left.saturating_sub(right)),
            Self::Constant | Self::RowLength => None,
        }
    }
}

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact::program) fn encoded_nodes(
    records: &[u8],
) -> Option<(u64, Vec<(Op, u64, u64)>)> {
    // Read only the final, compacted serialization shared with the verifier.
    let bytes = records.get(DAG_HEADER - HEADER..)?;
    let count = usize::try_from(word(records, 0)).ok()?;
    if !(1..=MAX_NODES).contains(&count)
        || bytes.len() != count * NODE_BYTES
        || word(records, 8) != count as u64 - 1
    {
        return None;
    }
    let mut nodes = Vec::with_capacity(count);
    for bytes in bytes.chunks_exact(NODE_BYTES) {
        let op = Op::decode(word(bytes, 0))?;
        let left = word(bytes, 8);
        let right = word(bytes, 16);
        if [left, right][..op.references()]
            .iter()
            .any(|&id| id >= nodes.len() as u64)
            || op == Op::FloorDivide && right == 0
            || op == Op::RowLength && left >= 2
        {
            return None;
        }
        nodes.push((op, left, right));
    }
    Some((evaluation_work(count), nodes))
}

fn evaluation_work(nodes: usize) -> u64 {
    debug_assert!(nodes <= MAX_NODES);
    EVALUATE_BASE + nodes as u64 * WORK_PER_NODE
}

fn fixed_work(ports: u64, heap: bool, nodes: usize, selected: u64) -> Option<u64> {
    wrapper_work(ports, heap)?
        .checked_add(evaluation_work(nodes))?
        .checked_add(selected)
}

#[derive(Clone, Copy)]
pub(super) struct ProductionWork<'a> {
    nodes: &'a [u8],
    selected_fixed: u64,
}

pub(super) fn port_offset(bytes: &[u8]) -> Option<usize> {
    ProductionWork::read(bytes).map(|work| DAG_HEADER + work.nodes.len())
}

impl<'a> ProductionWork<'a> {
    pub(super) fn read(bytes: &'a [u8]) -> Option<Self> {
        if bytes.len() < DAG_HEADER {
            return None;
        }
        let count = usize::try_from(word(bytes, HEADER)).ok()?;
        if !(1..=MAX_NODES).contains(&count) || word(bytes, HEADER + 8) != count as u64 - 1 {
            return None;
        }
        Some(Self {
            nodes: bytes.get(DAG_HEADER..DAG_HEADER + count * NODE_BYTES)?,
            selected_fixed: word(bytes, HEADER + 16),
        })
    }

    pub(super) fn validate(self, contract: CompactContract<'_>) -> Option<()> {
        let count = self.nodes.len() / NODE_BYTES;
        if self.selected_fixed == 0
            || fixed_work(
                contract.input_count() as u64,
                contract.uses_heap(),
                count,
                self.selected_fixed,
            ) != Some(contract.fixed_work())
        {
            return None;
        }

        // Serialization includes only ancestors of the final root.
        let mut live = [0_u64; MAX_NODES.div_ceil(64)];
        let mark = |live: &mut [u64], i: usize| live[i / 64] |= 1 << (i % 64);
        mark(&mut live, count - 1);
        for (i, bytes) in self.nodes.chunks_exact(NODE_BYTES).enumerate().rev() {
            if live[i / 64] & (1 << (i % 64)) == 0 {
                return None;
            }
            let op = Op::decode(word(bytes, 0))?;
            let operands = [word(bytes, 8), word(bytes, 16)];
            for &operand in &operands[..op.references()] {
                if operand >= i as u64 {
                    return None;
                }
                mark(&mut live, operand as usize);
            }
            let [left, right] = operands;
            match op {
                Op::Constant if right != 0 => return None,
                Op::FloorDivide if right == 0 => return None,
                Op::RowLength => {
                    let port = contract.input(usize::try_from(left).ok()?)?;
                    if !port.admits_row() || right != port.kind as u64 {
                        return None;
                    }
                }
                _ => {}
            }
        }
        Some(())
    }

    pub(super) fn required(self, fixed: u64, inputs: &[CompactInput<'_>]) -> Option<u64> {
        fixed.checked_add(self.evaluate(|port| inputs[port].payload[1])?)
    }

    /// Every node is monotone in each initialized length. Division and
    /// saturating subtraction have constant right operands. Evaluating all
    /// nodes at the top corner therefore also proves absence of any checked
    /// overflow in the whole rectangle, including branches masked by min.
    pub(super) fn rectangle(self, fixed: u64, maximum: [u64; 2]) -> Option<u64> {
        fixed.checked_add(self.evaluate(|port| maximum[port])?)
    }

    fn evaluate(self, length: impl Fn(usize) -> u64) -> Option<u64> {
        let mut values = ArrayVec::<u64, MAX_NODES>::new();
        for bytes in self.nodes.chunks_exact(NODE_BYTES) {
            let op = Op::decode(word(bytes, 0))?;
            let left = word(bytes, 8);
            let right = word(bytes, 16);
            let previous = |at: u64| values.get(usize::try_from(at).ok()?).copied();
            let result = match op {
                Op::Constant => left,
                Op::RowLength => length(left as usize),
                _ => {
                    let right = if op.references() == 2 {
                        previous(right)?
                    } else {
                        right
                    };
                    op.evaluate(previous(left)?, right)?
                }
            };
            values.try_push(result).ok()?;
        }
        values.last().copied()
    }
}

#[cfg(any(feature = "canonical-native-program", test))]
#[path = "production_work_builder.rs"]
mod builder;
#[cfg(any(feature = "canonical-native-program", test))]
pub(in crate::native_artifact::program) use builder::{Expr, WorkDag};

#[cfg(test)]
#[path = "production_work_tests.rs"]
pub(super) mod tests;

#[cfg(all(test, feature = "canonical-native-program"))]
pub(in crate::native_artifact::program) fn evaluate_for_test(
    fixed: u64,
    records: &[u8],
    lengths: [u64; 2],
) -> Option<u64> {
    let mut bytes = vec![0; HEADER];
    bytes.extend_from_slice(records);
    fixed.checked_add(ProductionWork::read(&bytes)?.evaluate(|i| lengths[i])?)
}
