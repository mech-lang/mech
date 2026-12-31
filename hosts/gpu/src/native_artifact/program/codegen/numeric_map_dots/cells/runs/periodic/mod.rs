//! Prove a flat cursor is a periodic grid. Split each coordinate into
//! low/interior/high, follow the actual source branches for all 9 or 27 boxes,
//! and require exactly the same FP expression and wrapped read offsets.
//! No coefficient, arithmetic formula or source identity is prescribed.
use super::*;
use mech_core::ValueData;

pub(in crate::native_artifact::program) mod bands;
mod emit;
mod reuse;
pub(super) const SCRATCH_BYTES: u32 = 64 * 1024;

const MIN: i32 = 4;
const MAX: i64 = 1 << 18;

// Coefficients of 1, n, n², n³, x, n*y, n²*z. We retain the symbolic
// coordinates until comparison so that e.g. i - (i % n) cancels x.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Form([i32; 7]);
const ZERO: Form = Form([0; 7]);
const SQUARE: Form = Form([0, 0, 0, 0, 1, 1, 0]);
const CUBE: Form = Form([0, 0, 0, 0, 1, 1, 1]);
const SIDE: Form = Form([0, 1, 0, 0, 0, 0, 0]);
const PLANE: Form = Form([0, 0, 1, 0, 0, 0, 0]);
const VOLUME: Form = Form([0, 0, 0, 1, 0, 0, 0]);
const ONE: Form = Form([1, 0, 0, 0, 0, 0, 0]);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Zone([i32; 3]);

fn offsets() -> impl Iterator<Item = [i32; 3]> {
    (-1..=1).flat_map(|z| (-1..=1).flat_map(move |y| (-1..=1).map(move |x| [x, y, z])))
}

impl Form {
    fn difference(self, other: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] - other.0[i]))
    }

    // Substitute the exact coordinate on boundary faces, or the endpoint
    // minimizing this expression in the interior when proving a lower bound.
    fn reduce(self, zone: Zone, minimum: bool) -> Self {
        let mut result = self.0;
        for (i, side) in zone.0.into_iter().enumerate() {
            let c = result[4 + i];
            match side {
                -1 => (),
                1 => {
                    result[i] -= c;
                    result[i + 1] += c;
                }
                _ if !minimum => continue,
                _ if c < 0 => {
                    result[i] -= 2 * c;
                    result[i + 1] += c;
                }
                _ => result[i] += c,
            }
            result[4 + i] = 0;
        }
        Self(result)
    }

    fn nonnegative(self, zone: Zone) -> bool {
        // Horner's rule. Each partial result must itself be nonnegative
        // before multiplying it by the lower bound on the extent.
        let mut bound = 0;
        for c in self.reduce(zone, true).0[..4].iter().rev() {
            bound = bound * MIN + c;
            if bound < 0 {
                return false;
            }
        }
        true
    }

    fn less(self, other: Self, zone: Zone) -> Option<bool> {
        if self.difference(other).nonnegative(zone) {
            Some(false)
        } else if other.difference(self).difference(ONE).nonnegative(zone) {
            Some(true)
        } else {
            None
        }
    }

    fn boolean(value: bool) -> Self {
        if value { ONE } else { ZERO }
    }

    fn apply(self, op: Op, rhs: Self, zone: Zone, cursor: Self) -> Option<Self> {
        let value = match op {
            Op::U64Add => Self(std::array::from_fn(|i| self.0[i] + rhs.0[i])),
            Op::U64Sub => self.difference(rhs),
            Op::U64Mul if (self, rhs) == (SIDE, SIDE) => PLANE,
            Op::U64Mul if matches!((self, rhs), (SIDE, PLANE) | (PLANE, SIDE)) => VOLUME,
            Op::U64Rem if (self, rhs) == (cursor, SIDE) => Self([0, 0, 0, 0, 1, 0, 0]),
            Op::U64Rem if (self, rhs) == (cursor, PLANE) => SQUARE,
            Op::U64Lt => Self::boolean(self.less(rhs, zone)?),
            Op::U64Ge => Self::boolean(!self.less(rhs, zone)?),
            Op::U64Le => Self::boolean(!rhs.less(self, zone)?),
            Op::U64Gt => Self::boolean(rhs.less(self, zone)?),
            _ => return None,
        };
        // Even the sum of seven terms bounded by 32*MAX³ fits in u64.
        // This also bounds compiler-side coefficient and Horner arithmetic.
        (value.0.iter().all(|c| c.abs() <= 32) && value.nonnegative(zone)).then_some(value)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tap {
    Fixed(i32),
    Offset([i32; 3]),
}

impl Tap {
    fn index(self, zone: Zone, cursor: Form) -> Form {
        match self {
            Self::Fixed(n) => Form([n, 0, 0, 0, 0, 0, 0]),
            Self::Offset(delta) => {
                let mut value = cursor;
                value.0[0] = 1; // one-based source indices
                for (i, d) in delta.into_iter().enumerate() {
                    value.0[i] += d;
                    if zone.0[i] == d {
                        value.0[i + 1] -= d;
                    }
                }
                value.reduce(zone, false)
            }
        }
    }

    fn interior(index: Form, cursor: Form) -> Option<Self> {
        if index.0[0] > 0 && index.0[1..].iter().all(|&v| v == 0) {
            return Some(Self::Fixed(index.0[0]));
        }
        offsets()
            .filter(|d| cursor == CUBE || d[2] == 0)
            .map(Self::Offset)
            .find(|&t| t.index(Zone([0; 3]), cursor) == index)
    }
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program) struct PeriodicShape {
    side: u32,
    pub(super) dimensions: u8,
}

pub(super) struct Periodic {
    pub(super) shape: PeriodicShape,
    taps: BTreeMap<u32, Tap>,
    floats: Vec<u32>,
}

impl Periodic {
    // A window can overwrite only inputs addressed relative to the
    // current coordinate. A fixed read may refer to any earlier window.
    // For other inputs return the required fixed prefix, or the full grid.
    pub(super) fn window_inputs(
        &self,
        runs: &RangeRuns<'_>,
        moving: u32,
    ) -> Option<(u32, Vec<Option<i32>>)> {
        if self.shape.dimensions != 3 || self.reuse(runs).is_none() {
            return None;
        }
        let mut lengths = vec![Some(0); runs.region.matrices.len()];
        let mut found = false;
        for read in &runs.region.reads {
            let moving = runs.region.matrices[read.matrix].value == moving;
            let extent = &mut lengths[read.matrix];
            match self.taps.get(&read.site)? {
                Tap::Offset(_) => {
                    if extent.is_some_and(|k| k > 0) {
                        return None;
                    }
                    *extent = None;
                    found |= moving;
                }
                Tap::Fixed(k) => {
                    if moving {
                        return None;
                    }
                    *extent = Some((*extent)?.max(*k));
                }
            }
        }
        found.then_some((self.shape.side, lengths))
    }

    // At least one live tap must prove the whole input extent before the
    // directory can compare blocks. An unused binding proves no length.
    pub(super) fn only_center(&self, runs: &RangeRuns<'_>, index: usize) -> bool {
        let mut seen = false;
        for r in runs.region.reads.iter().filter(|r| r.matrix == index) {
            if self.taps.get(&r.site) != Some(&Tap::Offset([0; 3])) {
                return false;
            }
            seen = true;
        }
        seen
    }

    pub(super) fn derive(runs: &RangeRuns<'_>) -> Option<Self> {
        let region = runs.region;
        if runs.stride[&region.element] != 1 {
            return None;
        }
        let plan = runs.plan;
        let side = region.steps.iter().find_map(|&at| {
            let Action::Scalar(Scalar::Primitive {
                op: Op::U64Rem,
                operands,
                ..
            }) = plan.blocks()[at as usize].action()
            else {
                return None;
            };
            let divisor = operands[1].get();
            (operands[0].get() == region.element && region.captures.contains(&divisor))
                .then_some(divisor)
        })?;
        Self::prove(runs, side, CUBE).or_else(|| Self::prove(runs, side, SQUARE))
    }

    fn prove(runs: &RangeRuns<'_>, side: u32, cursor: Form) -> Option<Self> {
        let region = runs.region;
        let plan = runs.plan;
        let mut inputs = BTreeMap::from([(region.element, cursor), (side, SIDE)]);
        for c in plan.constants() {
            if c.value().get() == side {
                return None;
            }
            if !region.captures.contains(&c.value().get()) {
                continue;
            }
            let value = match c.constant().data() {
                ValueData::U64(x) if *x <= 32 => *x as i32,
                ValueData::Bool(x) => i32::from(*x),
                _ => continue,
            };
            inputs.insert(c.value().get(), Form([value, 0, 0, 0, 0, 0, 0]));
        }
        let mut taps = BTreeMap::new();
        let mut floats = None;
        for zone in std::iter::once(Zone([0; 3])).chain(
            offsets()
                .filter(|&z| z != [0; 3] && (cursor == CUBE || z[2] == 0))
                .map(Zone),
        ) {
            let mut values = inputs.clone();
            let mut at = 0;
            loop {
                let node = &runs.nodes[at];
                let block = &plan.blocks()[node.site as usize];
                match block.action() {
                    Action::LibraryCall { operands, .. } => {
                        let index = values.get(&operands[1].get())?.reduce(zone, false);
                        if zone == Zone([0; 3]) {
                            taps.insert(node.site, Tap::interior(index, cursor)?);
                        } else if taps.get(&node.site)?.index(zone, cursor) != index {
                            return None;
                        }
                    }
                    Action::Scalar(Scalar::Copy { source, output })
                        if runs.stride.contains_key(&output.get()) =>
                    {
                        values.insert(output.get(), *values.get(&source.get())?);
                    }
                    Action::Scalar(Scalar::Primitive {
                        op,
                        operands,
                        output,
                    }) if runs.stride.contains_key(&output.get()) => {
                        let a = values.get(&operands[0].get())?;
                        let v = a.apply(*op, *values.get(&operands[1].get())?, zone, cursor)?;
                        values.insert(output.get(), v);
                    }
                    Action::CollectionPush { .. } => {
                        if floats.is_some_and(|trace| trace != node.floats.as_slice()) {
                            return None;
                        }
                        floats = Some(node.floats.as_slice());
                        break;
                    }
                    _ => {}
                }
                at = match block.terminator() {
                    Terminator::Scalar(Term::Jump(_)) => node.edges[0],
                    Terminator::Scalar(Term::Branch { condition, .. }) => {
                        node.edges[usize::from(*values.get(&condition.get())? == ZERO)]
                    }
                    Terminator::Scalar(Term::LiteralBranch { left, right, .. }) => {
                        node.edges
                            [usize::from(values.get(&left.get())? != values.get(&right.get())?)]
                    }
                    _ => return None,
                };
            }
        }
        // Require a displacement in the outermost dimension. Otherwise
        // the row or plane wraps need no whole-grid specialization.
        let dimensions = if cursor == CUBE { 3 } else { 2 };
        if !taps
            .values()
            .any(|tap| matches!(tap, Tap::Offset(d) if d[dimensions - 1] != 0))
        {
            return None;
        }
        Some(Self {
            shape: PeriodicShape {
                side,
                dimensions: dimensions as u8,
            },
            taps,
            floats: floats?.to_vec(),
        })
    }
}
