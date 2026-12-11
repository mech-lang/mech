//! Bounds on scalar results with unambiguous definitions. The emitter can
//! omit an arithmetic error edge when every represented operand fits.
use super::{Action, End, Id, NativeScalarKind, NativeScalarOp, Plan, Scalar, Scope, Term, ValueData};
use crate::native_artifact::{abi::STATUS_ARITHMETIC, compiler::guard};
use cranelift_codegen::ir::{Block, InstBuilder, Value, condcodes::IntCC};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeProgramFacts;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
enum Bounds {
    Unsigned(u64, u64),
    Signed(i64, i64),
    Float(f64, f64),
}

impl Bounds {
    fn float(low: f64, high: f64) -> Option<Self> {
        (low.is_finite() && high.is_finite()).then_some(Self::Float(low, high))
    }

    fn for_operation(op: NativeScalarOp, operands: &[Option<Self>]) -> Option<Self> {
        use Bounds::{Float, Signed, Unsigned};
        use NativeScalarOp::*;
        match (op, operands) {
            (I64Add, [Some(Signed(low, high)), Some(Signed(other_low, other_high))]) => Some(
                Signed(low.checked_add(*other_low)?, high.checked_add(*other_high)?),
            ),
            (I64Sub, [Some(Signed(low, high)), Some(Signed(other_low, other_high))]) => Some(
                Signed(low.checked_sub(*other_high)?, high.checked_sub(*other_low)?),
            ),
            (I64Mul, [Some(Signed(low, high)), Some(Signed(other_low, other_high))])
                if *low >= 0 && *other_low >= 0 =>
            {
                Some(Signed(
                    low.checked_mul(*other_low)?,
                    high.checked_mul(*other_high)?,
                ))
            }
            (
                U64Add,
                [
                    Some(Unsigned(low, high)),
                    Some(Unsigned(other_low, other_high)),
                ],
            ) => Some(Unsigned(
                low.checked_add(*other_low)?,
                high.checked_add(*other_high)?,
            )),
            (
                U64Sub,
                [
                    Some(Unsigned(low, high)),
                    Some(Unsigned(other_low, other_high)),
                ],
            ) => Some(Unsigned(
                low.checked_sub(*other_high)?,
                high.checked_sub(*other_low)?,
            )),
            (
                U64Mul,
                [
                    Some(Unsigned(low, high)),
                    Some(Unsigned(other_low, other_high)),
                ],
            ) => Some(Unsigned(
                low.checked_mul(*other_low)?,
                high.checked_mul(*other_high)?,
            )),
            (
                U64Div,
                [
                    Some(Unsigned(low, high)),
                    Some(Unsigned(other_low, other_high)),
                ],
            ) => Some(Unsigned(
                low.checked_div(*other_high)?,
                high.checked_div(*other_low)?,
            )),
            (
                U64Rem,
                [
                    Some(Unsigned(_, high)),
                    Some(Unsigned(other_low, other_high)),
                ],
            ) if *other_low != 0 => Some(Unsigned(0, (*high).min(other_high - 1))),
            (U64ToF64, [Some(Unsigned(low, high))]) => Some(Float(*low as f64, *high as f64)),
            (F64Mul, [Some(Float(low, high)), Some(Float(other_low, other_high))]) => {
                let products = [
                    low * other_low,
                    low * other_high,
                    high * other_low,
                    high * other_high,
                ];
                if products.iter().all(|value| value.is_finite()) {
                    let minimum = products.iter().copied().fold(f64::INFINITY, f64::min);
                    let maximum = products.into_iter().fold(f64::NEG_INFINITY, f64::max);
                    Some(Float(minimum, maximum))
                } else {
                    None
                }
            }
            (F64Sqrt, [Some(Float(low, high))]) if *low >= 0.0 => {
                Self::float(low.sqrt(), high.sqrt())
            }
            (F64ToU64, [Some(Float(low, high))]) if *low > -1.0 && *high < u64::MAX as f64 => {
                Some(Unsigned(*low as u64, *high as u64))
            }
            _ => None,
        }
    }
}

struct Inference<'a, 'p> {
    facts: &'a NativeProgramFacts<'p>,
    constants: Vec<Option<Bounds>>,
    seen: Vec<bool>,
    bounds: Vec<Option<Bounds>>,
}

impl Inference<'_, '_> {
    fn value(&mut self, id: Id, remaining: u8) -> Option<Bounds> {
        if remaining == 0 {
            return None;
        }
        let index = id.get() as usize;
        if let Some(constant) = self.constants[index] {
            return Some(constant);
        }
        if std::mem::replace(&mut self.seen[index], true) {
            return self.bounds[index];
        }
        let inferred = self.from_definition(id, remaining - 1);
        let default = match self.facts.plan().values()[index].scalar_kind() {
            Some(NativeScalarKind::U64) => Some(Bounds::Unsigned(0, u64::MAX)),
            _ => None,
        };
        self.bounds[index] = inferred.or(default);
        self.bounds[index]
    }

    fn from_definition(&mut self, id: Id, remaining: u8) -> Option<Bounds> {
        let [definition] = self.facts.definition_sites(id.get()).ok()? else {
            return None;
        };
        let site = definition.site()?;
        match self.facts.plan().blocks()[site as usize].action() {
            Action::Scalar(Scalar::Copy { source, .. }) => self.value(*source, remaining),
            Action::Scalar(Scalar::Primitive { op, operands, .. }) => {
                self.operation(*op, operands, remaining)
            }
            _ => None,
        }
    }

    fn operation(&mut self, op: NativeScalarOp, operands: &[Id], remaining: u8) -> Option<Bounds> {
        match operands {
            [a] => Bounds::for_operation(op, &[self.value(*a, remaining)]),
            [a, b] => {
                Bounds::for_operation(op, &[self.value(*a, remaining), self.value(*b, remaining)])
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Proof {
    pub(super) population_count: Option<Id>,
    pub(super) arithmetic: bool,
    pub(super) boolean_operands: [Option<bool>; 2],
    pub(super) branch_target: Option<u32>,
    pub(super) boolean_branch: Option<(Id, u32, u32)>,
}

pub(super) fn proven_operations(
    plan: &Plan,
    facts: &NativeProgramFacts<'_>,
    positions: &[Option<(i64, i64)>],
) -> Vec<Proof> {
    use NativeScalarOp::*;
    let mut constants = vec![None; plan.values().len()];
    for constant in plan.constants() {
        constants[constant.value().get() as usize] = match constant.constant().data() {
            ValueData::U64(value) => Some(Bounds::Unsigned(*value, *value)),
            ValueData::I64(value) => Some(Bounds::Signed(*value, *value)),
            ValueData::F64(value) => {
                let value = f64::from_bits(value.bits());
                Bounds::float(value, value)
            }
            _ => None,
        };
    }
    for (id, &position) in positions.iter().enumerate() {
        if let Some((low, high)) = position {
            constants[id] = Some(Bounds::Signed(low, high));
        }
    }
    let mut inference = Inference {
        facts,
        constants,
        seen: vec![false; plan.values().len()],
        bounds: vec![None; plan.values().len()],
    };
    let root = RootFacts::derive(facts);
    let mut normalized = BTreeMap::new();
    let mut proofs = vec![Proof::default(); plan.blocks().len()];
    for (site, block) in plan.blocks().iter().enumerate() {
        let proof = &mut proofs[site];
        let in_root = block.iteration().is_none();
        let site = site as u32;
        if let Action::Scalar(Scalar::Primitive { op, operands, .. }) = block.action() {
            if matches!(op, U64Add | U64Sub | U64Mul | U64Div | U64Rem | F64ToU64 | I64Add | I64Sub | I64Mul) {
                // Query the operation itself. A generic output bound only
                // describes successful results and does not prove the check.
                proof.arithmetic = inference.operation(*op, operands, 32).is_some()
                    || (*op == U64Sub && ordered_operands(facts, site, operands))
                    || (in_root && root.proves_arithmetic(&mut inference, site, *op, operands));
            }
            if in_root && !root.predicates.is_empty() {
                for ((known, &operand), &kind) in proof.boolean_operands.iter_mut()
                    .zip(operands.iter()).zip(op.signature().0)
                {
                    if kind == NativeScalarKind::Bool {
                        *known = root.truth(facts, site, operand);
                    }
                }
            }
        }
        if in_root && !root.predicates.is_empty()
            && let Some((condition, no, yes)) = boolean_branch(facts, site)
            && let Some(truth) = root.truth(facts, site, condition)
        {
            proof.branch_target = Some(if truth { yes } else { no });
        } else if matches!(block.terminator(), Term::Scalar(End::LiteralBranch { .. }))
            && let Some((condition, no, yes)) = boolean_branch(facts, site)
            && normalized_bool(facts, condition, &mut normalized, 32)
        {
            proof.boolean_branch = Some((condition, no, yes));
        }
    }
    for (site, block) in plan.blocks().iter().enumerate() {
        if let Action::Scalar(Scalar::Primitive { op: U64ShrWrap, output, .. }) = block.action()
            && let Some((word, checked)) = population_count(facts, *output, block.iteration())
        {
            proofs[site].population_count = Some(word);
            for index in checked {
                proofs[index].arithmetic = true;
            }
        }
    }
    proofs
}

/// Recognize the standard parallel population-count reduction. Each 2-bit
/// field subtracts at most its own high bit. The next sums fit in 4 bits
/// (at most 4) and 8 bits (at most 8 per low nibble), so neither addition
/// can overflow. Only the final horizontal multiply is modular.
/// All matched definitions must describe the same iteration.
fn population_count(
    facts: &NativeProgramFacts<'_>,
    output: Id,
    scope: Option<u32>,
) -> Option<(Id, [usize; 3])> {
    use NativeScalarOp::*;
    let plan = facts.plan();
    let binary = |id: Id, expected: NativeScalarOp| {
        let [definition] = facts.definition_sites(id.get()).ok()? else { return None };
        let site = definition.site()? as usize;
        let block = &plan.blocks()[site];
        let Action::Scalar(Scalar::Primitive { op, operands, .. }) = block.action() else { return None };
        let &[a, b] = operands.as_ref() else { return None };
        (*op == expected && block.iteration() == scope).then_some((a, b, site))
    };
    let immediate = |id, op, expected| {
        let (left, right, _) = binary(id, op)?;
        plan.constants().iter().any(|constant| {
            constant.value() == right
                && matches!(constant.constant().data(), ValueData::U64(n) if *n == expected)
        }).then_some(left)
    };
    let product = immediate(output, U64ShrWrap, 56)?;
    let bytes = immediate(product, U64WrappingMul, 0x0101_0101_0101_0101)?;
    let byte_sum = immediate(bytes, U64BitAnd, 0x0f0f_0f0f_0f0f_0f0f)?;
    let (quads, high, add_bytes) = binary(byte_sum, U64Add)?;
    if immediate(high, U64ShrWrap, 4)? != quads {
        return None;
    }
    let (low, high, add_quads) = binary(quads, U64Add)?;
    let pairs = immediate(low, U64BitAnd, 0x3333_3333_3333_3333)?;
    let shifted = immediate(high, U64BitAnd, 0x3333_3333_3333_3333)?;
    if immediate(shifted, U64ShrWrap, 2)? != pairs {
        return None;
    }
    let (word, high, subtract) = binary(pairs, U64Sub)?;
    let shifted = immediate(high, U64BitAnd, 0x5555_5555_5555_5555)?;
    (immediate(shifted, U64ShrWrap, 1)? == word)
        .then_some((word, [subtract, add_quads, add_bytes]))
}

#[derive(Clone, Copy)]
struct OnEdge<T> {
    successor: u32,
    fact: T,
}

impl<T> OnEdge<T> {
    fn reaches(&self, facts: &NativeProgramFacts<'_>, site: u32) -> bool {
        self.successor == site || facts.strictly_dominates(self.successor, site) == Ok(true)
    }
}

#[derive(Default)]
struct RootFacts {
    predicates: BTreeMap<u32, Vec<OnEdge<bool>>>,
    unsigned: BTreeMap<u32, Vec<OnEdge<(u64, u64)>>>,
}

fn boolean_branch(facts: &NativeProgramFacts<'_>, site: u32) -> Option<(Id, u32, u32)> {
    let condition = match facts.plan().blocks()[site as usize].terminator() {
        Term::Scalar(End::Branch { condition, .. }) => condition,
        Term::Scalar(End::LiteralBranch { left, right, .. }) => [left, right]
            .into_iter()
            .find(|&condition| facts.boolean_branch_edges(site, condition).is_some())?,
        _ => return None,
    };
    let (no, yes) = facts.boolean_branch_edges(site, condition)?;
    Some((condition, no, yes))
}

/// The value and every copy must have one immutable root definition. In
/// particular, no fact from one visit can be applied to a loop-carried home.
fn root_value(facts: &NativeProgramFacts<'_>, mut value: Id) -> Option<Id> {
    let plan = facts.plan();
    for _ in 0..plan.values().len() {
        if plan.value_scopes()[value.get() as usize] != (Scope::Immutable { iteration: None })
            || !matches!(facts.definition_sites(value.get()), Ok([_]))
        {
            return None;
        }
        match facts.unique_identity_copy(value) {
            Some(source) => value = source,
            None => return Some(value),
        }
    }
    None
}

fn primitive_definition<'a>(
    facts: &NativeProgramFacts<'a>,
    value: Id,
) -> Option<(NativeScalarOp, &'a [Id], Option<u32>)> {
    let [definition] = facts.definition_sites(value.get()).ok()? else { return None };
    let block = &facts.plan().blocks()[definition.site()? as usize];
    match block.action() {
        Action::Scalar(Scalar::Primitive { op, operands, output }) if *output == value => {
            Some((*op, operands.as_ref(), block.iteration()))
        }
        _ => None,
    }
}

// This is a representation fact about each definition, independent of the
// path or loop visit. Raw inputs, library results and merges stay checked.
fn normalized_bool(
    facts: &NativeProgramFacts<'_>,
    value: Id,
    cache: &mut BTreeMap<u32, bool>,
    depth: usize,
) -> bool {
    use NativeScalarOp::*;
    if depth == 0 {
        return false;
    }
    if let Some(&known) = cache.get(&value.get()) {
        return known;
    }
    let known = if let Some(source) = facts.unique_identity_copy(value) {
        normalized_bool(facts, source, cache, depth - 1)
    } else {
        match primitive_definition(facts, value) {
            Some((BoolAnd | BoolOr | BoolXor | BoolNot, operands, _)) => operands.iter()
                .all(|&operand| normalized_bool(facts, operand, cache, depth - 1)),
            Some((op, _, _)) => op.signature().1 == NativeScalarKind::Bool,
            None => facts.plan().constants().iter().any(|literal| {
                literal.value() == value && matches!(literal.constant().data(), ValueData::Bool(_))
            }),
        }
    };
    cache.insert(value.get(), known);
    known
}

fn unsigned_literal(plan: &Plan, id: Id) -> Option<u64> {
    plan.constants().iter().find_map(|literal| match literal.constant().data() {
        ValueData::U64(word) if literal.value() == id => Some(*word),
        _ => None,
    })
}

fn comparison_range(op: NativeScalarOp, truth: bool, bound: u64) -> Option<(u64, u64)> {
    use NativeScalarOp::*;
    match (op, truth) {
        (U64Ge, true) | (U64Lt, false) => Some((bound, u64::MAX)),
        (U64Gt, true) | (U64Le, false) => Some((bound.checked_add(1)?, u64::MAX)),
        (U64Le, true) | (U64Gt, false) => Some((0, bound)),
        (U64Lt, true) | (U64Ge, false) => Some((0, bound.checked_sub(1)?)),
        (U64Eq, true) | (U64Ne, false) => Some((bound, bound)),
        (U64Ne, true) | (U64Eq, false) if bound == 0 => Some((1, u64::MAX)),
        (U64Ne, true) | (U64Eq, false) if bound == u64::MAX => Some((0, u64::MAX - 1)),
        _ => None,
    }
}

fn reverse_comparison(op: NativeScalarOp) -> NativeScalarOp {
    use NativeScalarOp::*;
    match op {
        U64Ge => U64Le,
        U64Gt => U64Lt,
        U64Le => U64Ge,
        U64Lt => U64Gt,
        op => op,
    }
}

impl RootFacts {
    fn derive(facts: &NativeProgramFacts<'_>) -> Self {
        let mut result = Self::default();
        let mut normalized = BTreeMap::new();
        for (site, block) in facts.plan().blocks().iter().enumerate() {
            if block.iteration().is_some() {
                continue;
            }
            let site = site as u32;
            let Some((condition, no, yes)) = boolean_branch(facts, site) else { continue };
            if !normalized_bool(facts, condition, &mut normalized, 32) {
                continue;
            }
            for (successor, rejected, truth) in [(no, yes, false), (yes, no, true)] {
                if facts.predecessors(successor) != Ok(&[site]) {
                    continue;
                }
                let assertion = super::assertion_bounds::rejects_integrity(facts.plan(), rejected);
                result.add_implications(facts, condition, OnEdge { successor, fact: truth }, assertion);
            }
        }
        result
    }

    fn add_implications(
        &mut self,
        facts: &NativeProgramFacts<'_>,
        condition: Id,
        edge: OnEdge<bool>,
        assertion: bool,
    ) {
        use NativeScalarOp::*;
        let mut pending = vec![(condition, edge.fact)];
        let mut seen = BTreeSet::new();
        while let Some((predicate, truth)) = pending.pop() {
            let Some(predicate) = root_value(facts, predicate) else { continue };
            if !seen.insert((predicate.get(), truth)) {
                continue;
            }
            if assertion {
                self.predicates.entry(predicate.get()).or_default().push(OnEdge {
                    successor: edge.successor,
                    fact: truth,
                });
            }
            let Some((op, operands, None)) = primitive_definition(facts, predicate) else { continue };
            match (op, operands, truth) {
                (BoolAnd, &[a, b], true) | (BoolOr, &[a, b], false) => {
                    pending.extend([(a, truth), (b, truth)]);
                }
                (BoolNot, &[value], _) => pending.push((value, !truth)),
                (op @ (U64Eq | U64Ne | U64Lt | U64Le | U64Gt | U64Ge), &[a, b], _) => {
                    let plan = facts.plan();
                    let (Some(a), Some(b)) = (root_value(facts, a), root_value(facts, b)) else {
                        continue;
                    };
                    let (operand, range) = if let Some(limit) = unsigned_literal(plan, b) {
                        (a, comparison_range(op, truth, limit))
                    } else if let Some(limit) = unsigned_literal(plan, a) {
                        (b, comparison_range(reverse_comparison(op), truth, limit))
                    } else {
                        continue;
                    };
                    if let Some(range) = range {
                        self.unsigned.entry(operand.get()).or_default().push(OnEdge {
                            successor: edge.successor,
                            fact: range,
                        });
                    }
                }
                _ => {}
            }
        }
    }

    fn truth(&self, facts: &NativeProgramFacts<'_>, site: u32, value: Id) -> Option<bool> {
        let value = root_value(facts, value)?;
        self.predicates.get(&value.get())?.iter()
            .find(|edge| edge.reaches(facts, site))
            .map(|edge| edge.fact)
    }

    fn tighten_unsigned(
        &self,
        facts: &NativeProgramFacts<'_>,
        site: u32,
        value: Id,
        bounds: Option<Bounds>,
    ) -> Option<Bounds> {
        let (Some(Bounds::Unsigned(mut low, mut high)), Some(value)) =
            (bounds, root_value(facts, value)) else { return bounds };
        if let Some(edges) = self.unsigned.get(&value.get()) {
            for edge in edges.iter().filter(|edge| edge.reaches(facts, site)) {
                low = low.max(edge.fact.0);
                high = high.min(edge.fact.1);
            }
        }
        if low <= high { Some(Bounds::Unsigned(low, high)) } else { bounds }
    }

    fn proves_arithmetic(
        &self,
        inference: &mut Inference<'_, '_>,
        site: u32,
        op: NativeScalarOp,
        operands: &[Id],
    ) -> bool {
        use NativeScalarOp::*;
        if self.unsigned.is_empty() || !matches!(op, U64Add | U64Sub | U64Mul | U64Div | U64Rem) {
            return false;
        }
        let &[left, right] = operands else { return false };
        let left = self.tighten_unsigned(inference.facts, site, left, inference.value(left, 32));
        let right = self.tighten_unsigned(inference.facts, site, right, inference.value(right, 32));
        Bounds::for_operation(op, &[left, right]).is_some()
    }
}

// Walk the incoming edge of a straight-line fragment in the same loop
// visit. A comparison on that path can establish unsigned subtraction.
fn ordered_operands(facts: &NativeProgramFacts<'_>, origin: u32, operands: &[Id]) -> bool {
    let &[left, right] = operands else {
        return false;
    };
    let left_base = super::carriers::uncopy(facts, left);
    let right_base = super::carriers::uncopy(facts, right);
    let joined = [left_base.is_none().then_some(left), right_base.is_none().then_some(right)];
    let (left, right) = (left_base.unwrap_or(left), right_base.unwrap_or(right));
    let mut site = origin;
    let plan = facts.plan();
    let unsigned_constant = |id| unsigned_literal(plan, id);
    let right_constant = unsigned_constant(right);
    let scope = plan.blocks()[site as usize].iteration();
    for _ in 0..32 {
        let Ok([parent]) = facts.predecessors(site) else {
            return false;
        };
        let block = &plan.blocks()[*parent as usize];
        if block.iteration() != scope {
            return false;
        }
        let condition = match block.terminator() {
            Term::Scalar(End::Branch { condition, .. }) => Some(condition),
            Term::Scalar(End::LiteralBranch { left, right, .. }) => [left, right]
                .into_iter()
                .find(|&condition| facts.boolean_branch_edges(*parent, condition).is_some()),
            Term::Scalar(End::Jump(_)) => None,
            _ => return false,
        };
        if let Some(condition) = condition
            && let Some((no, yes)) = facts.boolean_branch_edges(*parent, condition)
            && let Some(condition) = super::carriers::uncopy(facts, condition)
            && let Ok([definition]) = facts.definition_sites(condition.get())
            && let Some(at) = definition.site()
            && let predicate = &plan.blocks()[at as usize]
            && predicate.iteration() == scope
            && let Action::Scalar(Scalar::Primitive { op, operands, .. }) = predicate.action()
            && let &[a, b] = operands.as_ref()
        {
            let a = super::carriers::uncopy(facts, a).unwrap_or(a);
            let b = super::carriers::uncopy(facts, b).unwrap_or(b);
            use NativeScalarOp::*;
            let ordered = match (*op, site == yes, site == no) {
                (U64Ge | U64Gt, true, _) | (U64Le | U64Lt, _, true) => a == left && b == right,
                (U64Le | U64Lt, true, _) | (U64Ge | U64Gt, _, true) => a == right && b == left,
                (U64Eq, true, _) | (U64Ne, _, true) => {
                    (a == left && b == right) || (a == right && b == left)
                }
                _ => false,
            };
            if ordered && unchanged_joined_operands(facts, origin, at, joined) {
                return true;
            }
            if let Some(required) = right_constant {
                let predicate = if a == left {
                    unsigned_constant(b).map(|bound| (*op, bound))
                } else if b == left {
                    unsigned_constant(a).map(|bound| (reverse_comparison(*op), bound))
                } else {
                    None
                };
                if let Some((predicate, bound)) = predicate {
                    let minimum = comparison_range(predicate, site == yes, bound).map(|(low, _)| low);
                    if minimum.is_some_and(|minimum| minimum >= required)
                        && unchanged_joined_operands(facts, origin, at, joined)
                    {
                        return true;
                    }
                }
            }
        }
        site = *parent;
    }
    false
}

// A match result can have one definition in each arm. A later guard can
// compare the merged operand directly when both reads see the same value.
fn unchanged_joined_operands(
    facts: &NativeProgramFacts<'_>,
    mut site: u32,
    comparison: u32,
    values: [Option<Id>; 2],
) -> bool {
    if values == [None; 2] {
        return true;
    }
    let plan = facts.plan();
    let definitions = |value: Option<Id>| {
        let Some(value) = value else {
            return Some(&[][..]);
        };
        let index = value.get();
        if !matches!(plan.value_scopes()[index as usize], super::Scope::Immutable { .. }) {
            return None;
        }
        facts.definition_sites(index).ok()
    };
    let [Some(left), Some(right)] = values.map(definitions) else { return false };
    let scope = plan.blocks()[site as usize].iteration();
    for _ in 0..32 {
        let Ok([previous]) = facts.predecessors(site) else { return false };
        if *previous == comparison {
            return true;
        }
        if plan.blocks()[*previous as usize].iteration() != scope
            || left.iter().chain(right).any(|definition| definition.site() == Some(*previous))
        {
            return false;
        }
        site = *previous;
    }
    false
}

pub(super) fn checked_signed_double(
    b: &mut FunctionBuilder<'_>,
    value: Value,
    error: Block,
) -> Value {
    // Shifting the doubled word back restores the input iff both original
    // high bits agreed. This is the signed addition overflow condition.
    let result = b.ins().iadd(value, value);
    let restored = b.ins().sshr_imm(result, 1);
    let valid = b.ins().icmp(IntCC::Equal, value, restored);
    guard(b, valid, error, STATUS_ARITHMETIC);
    result
}

pub(super) fn checked_signed_offset(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    offset: i64,
    subtract: bool,
    error: Block,
) -> Value {
    if offset == 0 {
        return input;
    }
    // A nonzero fixed offset can overflow only one end of the signed range.
    let (comparison, bound) = match (subtract, offset > 0) {
        (false, true) => (IntCC::SignedLessThanOrEqual, i64::MAX - offset),
        (false, false) => (IntCC::SignedGreaterThanOrEqual, i64::MIN - offset),
        (true, true) => (IntCC::SignedGreaterThanOrEqual, i64::MIN + offset),
        (true, false) => (IntCC::SignedLessThanOrEqual, i64::MAX + offset),
    };
    let valid = b.ins().icmp_imm(comparison, input, bound);
    guard(b, valid, error, STATUS_ARITHMETIC);
    let immediate = if subtract {
        offset.wrapping_neg()
    } else {
        offset
    };
    b.ins().iadd_imm(input, immediate)
}
