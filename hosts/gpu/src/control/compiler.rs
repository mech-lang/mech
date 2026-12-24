use cranelift_codegen::{
    ir::{
        AbiParam, Block, ConstantData, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Type,
        Value,
        condcodes::{FloatCC, IntCC},
        immediates::Ieee64,
        types,
    },
    settings::{self, Configurable},
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{DataDescription, DataId, FuncId, Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule};
use mech_engine::native_sequence::control::{ControlKind, Expr, Op, Program};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
type Values = Vec<Value>;
/// First integer whose correctly rounded division is >= (or >) a threshold.
/// Conversion is exact through 2^53 and division by a finite positive constant
/// is monotone. Search the actual IEEE operation rather than multiplying the
/// threshold: multiplication would move some rounded comparison boundaries.
fn rounded_division_cutoff(
    maximum: u64,
    divisor: f64,
    threshold: f64,
    strict: bool,
) -> Option<u64> {
    if maximum > (1 << 53) || !divisor.is_finite() || divisor <= 0.0 || threshold.is_nan() {
        return None;
    }
    let (mut first, mut last) = (0, maximum + 1);
    while first < last {
        let middle = first + (last - first) / 2;
        let quotient = middle as f64 / divisor;
        let matches = if strict {
            quotient > threshold
        } else {
            quotient >= threshold
        };
        if matches {
            last = middle;
        } else {
            first = middle + 1;
        }
    }
    Some(first)
}
/// An exact reciprocal for every unsigned dividend in 0..=maximum.
/// For m = ceil(2^s / d), let e = m*d - 2^s. If e*maximum < 2^s,
/// the approximation cannot cross the next quotient boundary, even for
/// remainder d-1. The product must also fit the emitted 64-bit multiply.
fn bounded_reciprocal(divisor: u64, maximum: u64) -> Option<(u64, u32)> {
    if divisor == 0 || maximum > u32::MAX as u64 || divisor > u32::MAX as u64 {
        return None;
    }
    for shift in 32..64 {
        let scale = 1u128 << shift;
        let multiplier = scale.div_ceil(divisor as u128);
        if multiplier > u32::MAX as u128 {
            return None;
        }
        let error = multiplier * divisor as u128 - scale;
        if error * (maximum as u128) < scale && multiplier * (maximum as u128) <= u64::MAX as u128 {
            return Some((multiplier as u64, shift));
        }
    }
    None
}
#[derive(Clone)]
struct FloatCount {
    comparison: FloatCC,
    left: Value,
    right: Value,
    scalar: Value,
}
#[derive(Clone)]
struct IntegerCount {
    comparison: IntCC,
    left: Value,
    right: Value,
    scalar: Value,
}
#[derive(Clone, Default)]
struct CountSum {
    terms: Vec<FloatCount>,
    integers: Vec<IntegerCount>,
    other: Values,
}
fn types_for(k: &ControlKind) -> Vec<Type> {
    match k {
        ControlKind::Integer
        | ControlKind::SignedInteger
        | ControlKind::Reference
        | ControlKind::BigInteger => vec![types::I64],
        ControlKind::Float => vec![types::F64],
        ControlKind::Boolean => vec![types::I8],
        ControlKind::Bytes(n) => vec![types::I8X16; n.div_ceil(16)],
        ControlKind::ReadBytes | ControlKind::Floats => vec![types::I64; 2],
        ControlKind::Tuple(k) => k.iter().flat_map(types_for).collect(),
        ControlKind::Record(fields) => fields.iter().flat_map(|(_, k)| types_for(k)).collect(),
        ControlKind::Type(_) => vec![],
        ControlKind::Text => vec![],
    }
}
// Conservative value domains: a proof over source operations, never input names.
fn abstract_bounds(e: &Expr, params: &[Option<u64>], program: &Program) -> Vec<Option<u64>> {
    let count = types_for(&e.kind).len();
    // Analyze local arithmetic even in programs with recursive functions.
    // Never follow an edge into that call graph while computing bounds.
    if program.native_functions
        && (matches!(e.op, Op::Call(..) | Op::Invoke { .. } | Op::Branch { .. })
            || matches!(&e.op, Op::Loop {step,..} if !program.functions[step].native_inline))
    {
        return vec![None; count];
    }
    match &e.op {
        Op::Integer(n) => vec![Some(*n)],
        Op::SignedInteger(_) | Op::Convert(_) | Op::Fold { .. } | Op::Accumulate { .. } => {
            vec![None; count]
        }
        Op::Float(_) => vec![None],
        Op::ReadBytes(bytes) => vec![None, Some(bytes.len() as u64)],
        Op::Floats(bits) => vec![None, Some(bits.len() as u64)],
        Op::Boolean(b) => vec![Some(u64::from(*b))],
        Op::Text(_) | Op::Type => vec![],
        Op::Parameter(i) => params[*i..*i + count].to_vec(),
        Op::Tuple(a) => a
            .iter()
            .flat_map(|e| abstract_bounds(e, params, program))
            .collect(),
        Op::Field(e, i) => {
            let k = field_kinds(&e.kind);
            let first: usize = k[..*i].iter().map(|k| types_for(k).len()).sum();
            let values = abstract_bounds(e, params, program);
            values[first..first + types_for(&k[*i]).len()].to_vec()
        }
        Op::Call(name, a) => {
            let values = a
                .iter()
                .flat_map(|e| abstract_bounds(e, params, program))
                .collect::<Vec<_>>();
            abstract_bounds(&program.functions[name].output, &values, program)
        }
        Op::Loop { initial, step, .. } => loop_bounds(
            abstract_bounds(initial, params, program),
            step,
            &e.kind,
            program,
        ),
        Op::Branch { yes, no, state, .. } => {
            let state = abstract_bounds(state, params, program);
            let a = abstract_bounds(&program.functions[yes].output, &state, program);
            let b = abstract_bounds(&program.functions[no].output, &state, program);
            a.iter()
                .zip(b)
                .map(|(a, b)| a.zip(b).map(|(a, b)| a.max(b)))
                .collect()
        }
        Op::Sequence { output, .. } => abstract_bounds(output, params, program),
        Op::Match { arms, .. } => {
            // Only a selected arm can reach the join. A missing match fails.
            arms.iter()
                .map(|(_, value)| abstract_bounds(value, params, program))
                .reduce(|a, b| {
                    a.into_iter()
                        .zip(b)
                        .map(|(x, y)| x.zip(y).map(|(x, y)| x.max(y)))
                        .collect()
                })
                .unwrap_or_else(|| vec![None; count])
        }
        Op::Invoke { .. }
        | Op::Local(_)
        | Op::Reduce { .. }
        | Op::Heap { .. }
        | Op::Arena { .. }
        | Op::Print { .. }
        | Op::Parallel { .. } => vec![None; count],
        Op::Write { .. } => vec![Some(0)],
        Op::Scan {
            state, function, ..
        } => scan_bounds(abstract_bounds(state, params, program), function, program),
        Op::Primitive(name, a) => {
            let bounds = a
                .iter()
                .map(|e| abstract_bounds(e, params, program))
                .collect::<Vec<_>>();
            let x = bounds.first().and_then(|v| v.first()).copied().flatten();
            let y = bounds.get(1).and_then(|v| v.first()).copied().flatten();
            match name.as_str() {
                "sequence/iota-bytes" => {
                    let ControlKind::Bytes(n) = e.kind else {
                        unreachable!()
                    };
                    vec![Some((n - 1) as u64); count]
                }
                "sequence/zero-bytes" => vec![Some(0); count],
                "sequence/reverse-prefix" | "sequence/rotate-prefix" => bounds[0].clone(),
                "sequence/set" => {
                    let max = bounds[0]
                        .iter()
                        .copied()
                        .collect::<Option<Vec<_>>>()
                        .map(|b| b.into_iter().max().unwrap());
                    let value = bounds[2][0].unwrap_or(255).min(255);
                    vec![Some(max.unwrap_or(255).max(value)); count]
                }
                "sequence/length" => vec![bounds[0][1]],
                "sequence/get" if a[0].kind == ControlKind::Floats => vec![None],
                "sequence/get" if a[0].kind == ControlKind::ReadBytes => vec![Some(255)],
                "sequence/get" => vec![Some(
                    bounds[0]
                        .iter()
                        .copied()
                        .collect::<Option<Vec<_>>>()
                        .map(|b| b.into_iter().max().unwrap())
                        .unwrap_or(255),
                )],
                "+" => vec![x.zip(y).and_then(|(a, b)| a.checked_add(b))],
                "*" => vec![x.zip(y).and_then(|(a, b)| a.checked_mul(b))],
                "number/mod" | "%" => vec![y.and_then(|v| v.checked_sub(1))],
                "number/max" => vec![x.zip(y).map(|(a, b)| a.max(b))],
                "number/bounded" => vec![bounds[2][0]],
                "control/select" => bounds[1]
                    .iter()
                    .zip(&bounds[2])
                    .map(|(a, b)| a.zip(*b).map(|(a, b)| a.max(b)))
                    .collect(),
                "==" | "!=" | "<" | "<=" | ">" | ">=" | "&&" | "||" => vec![Some(1)],
                _ => vec![None; count],
            }
        }
    }
}
// Join initial and successor states until the domain is an inductive invariant.
// Growth that does not converge loses its bounds rather than guessing a trip count.
fn scan_bounds(mut bounds: Vec<Option<u64>>, step: &str, program: &Program) -> Vec<Option<u64>> {
    for _ in 0..8 {
        let next = abstract_bounds(&program.functions[step].output, &bounds, program);
        let joined = bounds
            .iter()
            .zip(next)
            .map(|(a, b)| a.zip(b).map(|(a, b)| a.max(b)))
            .collect::<Vec<_>>();
        if joined == bounds {
            return bounds;
        }
        bounds = joined;
    }
    vec![None; bounds.len()]
}
fn scan_domains(e: &Expr, program: &Program, domains: &mut BTreeMap<String, Vec<Option<u64>>>) {
    match &e.op {
        Op::Scan {
            state,
            function,
            count,
            width,
            buffer,
            ..
        } => {
            let bounds = scan_bounds(abstract_bounds(state, &[], program), function, program);
            domains
                .entry(function.clone())
                .and_modify(|old| {
                    for (a, b) in old.iter_mut().zip(&bounds) {
                        *a = a.zip(*b).map(|(a, b)| a.max(b));
                    }
                })
                .or_insert(bounds);
            for child in [&**state, &**count, &**width, &**buffer] {
                scan_domains(child, program, domains);
            }
        }
        Op::Tuple(items) | Op::Call(_, items) | Op::Primitive(_, items) => {
            for child in items {
                scan_domains(child, program, domains);
            }
        }
        Op::Match {
            scrutinee, arms, ..
        } => {
            scan_domains(scrutinee, program, domains);
            for (condition, body) in arms {
                scan_domains(condition, program, domains);
                scan_domains(body, program, domains);
            }
        }
        Op::Reduce {
            start,
            step,
            end,
            body,
            ..
        } => {
            for e in [start, step, end, body] {
                scan_domains(e, program, domains);
            }
        }
        Op::Field(child, _)
        | Op::Convert(child)
        | Op::Fold { body: child, .. }
        | Op::Accumulate { value: child, .. } => scan_domains(child, program, domains),
        _ => {}
    }
}
fn nested_loop(
    e: &Expr,
    program: &Program,
    visited: &mut std::collections::BTreeSet<String>,
) -> bool {
    match &e.op {
        Op::Loop { .. } | Op::Reduce { .. } | Op::Invoke { .. } => true,
        Op::Sequence { effects, output } => effects
            .iter()
            .chain(std::iter::once(output.as_ref()))
            .any(|e| nested_loop(e, program, visited)),
        Op::Call(name, items) => {
            items.iter().any(|e| nested_loop(e, program, visited))
                || (visited.insert(name.clone())
                    && nested_loop(&program.functions[name].output, program, visited))
        }
        Op::Tuple(items) | Op::Primitive(_, items) => {
            items.iter().any(|e| nested_loop(e, program, visited))
        }
        Op::Match {
            scrutinee, arms, ..
        } => {
            nested_loop(scrutinee, program, visited)
                || arms.iter().any(|(condition, body)| {
                    nested_loop(condition, program, visited) || nested_loop(body, program, visited)
                })
        }
        Op::Field(e, _)
        | Op::Convert(e)
        | Op::Fold { body: e, .. }
        | Op::Accumulate { value: e, .. } => nested_loop(e, program, visited),
        Op::Branch {
            condition,
            state,
            yes,
            no,
            ..
        } => {
            nested_loop(condition, program, visited)
                || nested_loop(state, program, visited)
                || [yes, no].iter().any(|name| {
                    visited.insert((*name).clone())
                        && nested_loop(&program.functions[*name].output, program, visited)
                })
        }
        _ => false,
    }
}
/// Positive-index proof uses an operation's domains, including the no-wrap
/// proof for addition. A bound on a wrapped result alone is insufficient.
fn positive(e: &Expr, params: &[Option<u64>], program: &Program) -> bool {
    match &e.op {
        Op::Integer(n) => *n > 0,
        Op::Primitive(name, _) if name == "number/factorial" => true,
        Op::Primitive(name, args) if name == "number/bounded" => {
            matches!(args[1].op, Op::Integer(n) if n > 0)
        }
        Op::Primitive(name, args) if name == "+" => {
            let left = abstract_bounds(&args[0], params, program)[0];
            let right = abstract_bounds(&args[1], params, program)[0];
            left.zip(right)
                .and_then(|(a, b)| a.checked_add(b))
                .is_some()
                && (positive(&args[0], params, program) || positive(&args[1], params, program))
        }
        _ => false,
    }
}
fn loop_bounds(
    mut bounds: Vec<Option<u64>>,
    step: &str,
    kind: &ControlKind,
    program: &Program,
) -> Vec<Option<u64>> {
    let types = types_for(kind);
    // Widen every increasing byte domain directly to its checked type limit and
    // every increasing integer domain to unknown. One further transfer establishes
    // the invariant; no speculative loop-trip-count assumption is made.
    for _ in 0..3 {
        let next = abstract_bounds(&program.functions[step].output, &bounds, program);
        let mut changed = false;
        for i in 0..bounds.len() {
            if let Some(old) = bounds[i] {
                if next[i].is_none_or(|new| new > old) {
                    bounds[i] = if types[i] == types::I8X16 {
                        Some(255)
                    } else {
                        None
                    };
                    changed = true;
                }
            }
        }
        if !changed {
            return bounds;
        }
    }
    vec![None; bounds.len()]
}
/// Independent counts of nonzero unsigned values can share a word. Each
/// (destination, input) denotes c' = c + select(x != 0, 1, 0). The input
/// may change on every step, and the predicate may read any of the counts.
struct PackedCounters {
    lanes: Vec<(usize, usize)>,
    tests_inputs: bool,
}

// Inspect only the returned values for facts about a loop edge. The call
// still evaluates *all* sequenced statements in source order.
fn returned(e: &Expr) -> &Expr {
    match &e.op {
        Op::Sequence { output, .. } => output,
        _ => e,
    }
}

impl PackedCounters {
    fn plan(
        step: &Expr,
        predicate: &Expr,
        initial: &[Option<u64>],
        bounds: &[Option<u64>],
    ) -> Option<Self> {
        let Op::Tuple(items) = &returned(step).op else {
            return None;
        };
        if items.len() != initial.len() || items.iter().any(|e| types_for(&e.kind).len() != 1) {
            return None;
        }
        let mut lanes = Vec::new();
        for (i, item) in items.iter().enumerate() {
            if initial[i] != Some(0) || item.kind != ControlKind::Integer {
                continue;
            }
            let Op::Primitive(op, args) = &item.op else {
                continue;
            };
            let [a, b] = args.as_slice() else { continue };
            if op != "+" {
                continue;
            }
            let delta = match (&a.op, &b.op) {
                (Op::Parameter(j), _) if *j == i => b,
                (_, Op::Parameter(j)) if *j == i => a,
                _ => continue,
            };
            if let Op::Primitive(op, args) = &delta.op
                && op == "control/select"
                && let [condition, yes, no] = args.as_slice()
                && matches!(yes.op, Op::Integer(1))
                && matches!(no.op, Op::Integer(0))
                && let Some(input) = nonzero_input(condition)
                && bounds[input].is_some_and(|n| n <= 127)
            {
                lanes.push((i, input));
            }
        }
        if !(2..=8).contains(&lanes.len())
            || lanes
                .iter()
                .any(|&(_, input)| lanes.iter().any(|&(slot, _)| slot == input))
        {
            return None;
        }
        // Reuse the packed test only for a pure OR of exactly these inputs.
        // Otherwise the original predicate still runs at every loop head.
        let mut inputs = Vec::new();
        let tests_inputs = collect_nonzero_inputs(predicate, &mut inputs)
            && inputs.into_iter().eq(lanes.iter().map(|&(_, input)| input));
        Some(Self {
            lanes,
            tests_inputs,
        })
    }

    fn pack_state(&self, state: &[Value], word: Value, fuel: Value) -> Values {
        let mut out = state.to_vec();
        for &(i, _) in self.lanes.iter().rev() {
            out.remove(i);
        }
        out.extend([word, fuel]);
        out
    }

    fn unpack(&self, b: &mut FunctionBuilder<'_>, state: &mut Values, word: Value) {
        for (lane, &(slot, _)) in self.lanes.iter().enumerate() {
            let shifted = b.ins().ushr_imm(word, (lane * 8) as i64);
            state[slot] = b.ins().band_imm(shifted, 255);
        }
    }
}

fn nonzero_input(e: &Expr) -> Option<usize> {
    let Op::Primitive(op, args) = &e.op else {
        return None;
    };
    let [a, b] = args.as_slice() else { return None };
    if op != "!=" || a.kind != ControlKind::Integer {
        return None;
    }
    match (&a.op, &b.op) {
        (Op::Parameter(i), Op::Integer(0)) | (Op::Integer(0), Op::Parameter(i)) => Some(*i),
        _ => None,
    }
}

fn collect_nonzero_inputs(e: &Expr, inputs: &mut Vec<usize>) -> bool {
    if let Some(i) = nonzero_input(e) {
        inputs.push(i);
        return true;
    }
    matches!(&e.op, Op::Primitive(op,args) if op=="||" && args.iter().all(|e|collect_nonzero_inputs(e,inputs)))
}

/// Source fields returned unchanged by a loop step remain the initial SSA value.
/// Keeping that value also retains literal-table and exact-conversion facts.
fn identity_fields(e: &Expr) -> Vec<Option<usize>> {
    match &e.op {
        Op::Parameter(i) => (0..types_for(&e.kind).len()).map(|j| Some(i + j)).collect(),
        Op::Tuple(items) => items.iter().flat_map(identity_fields).collect(),
        Op::Field(value, i) => {
            let kinds = field_kinds(&value.kind);
            let offset: usize = kinds[..*i].iter().map(|k| types_for(k).len()).sum();
            identity_fields(value)[offset..offset + types_for(&kinds[*i]).len()].to_vec()
        }
        _ => vec![None; types_for(&e.kind).len()],
    }
}
/// Prove a byte scan is a cyclic traversal of a literal table. The runtime can
/// replay a source-generated cycle without evaluating the step for every byte.
/// No function names, alphabets or benchmark-specific arithmetic are involved.
fn scan_period(function: &mech_engine::native_sequence::control::Function) -> Option<u64> {
    if function.inputs != [ControlKind::Integer] {
        return None;
    }
    let Op::Tuple(items) = &returned(&function.output).op else {
        return None;
    };
    // Cached periods skip callbacks. No extra checked statement may be lost.
    if let Op::Sequence { effects, .. } = &function.output.op
        && !effects
            .iter()
            .all(|e| matches!(e.op, Op::ReadBytes(_) | Op::Integer(_)) || items.contains(e))
    {
        return None;
    }
    if items.len() != 2 || items.iter().any(|e| e.kind != ControlKind::Integer) {
        return None;
    }
    let Op::Primitive(name, next) = &items[0].op else {
        return None;
    };
    if !matches!(name.as_str(), "number/mod" | "%") || next.len() != 2 {
        return None;
    }
    let Op::Primitive(name, byte) = &items[1].op else {
        return None;
    };
    if name != "sequence/get" || byte.len() != 2 || next[0] != byte[1] {
        return None;
    }
    let Op::ReadBytes(table) = &byte[0].op else {
        return None;
    };
    let period = table.len() as u64;
    if period == 0 || period > 1048576 {
        return None;
    }
    let Op::Primitive(name, index) = &next[0].op else {
        return None;
    };
    if name != "+"
        || index.len() != 2
        || index[0].op != Op::Parameter(0)
        || index[1].op != Op::Integer(1)
    {
        return None;
    }
    let modulus_matches = match &next[1].op {
        Op::Integer(n) => *n == period,
        Op::Primitive(name, args) => {
            name == "sequence/length" && args.len() == 1 && args[0] == byte[0]
        }
        _ => false,
    };
    modulus_matches.then_some(period)
}
/// Replace a scan's next-state expression with a buffered sample. An old-state
/// parameter outside that expression rejects splitting: byte mapping must be a
/// closed, pure function of the next state. Local loop/call parameters stay local.
fn scan_sample_expression(e: &Expr, next: &Expr) -> Option<Expr> {
    if e == next {
        return Some(Expr {
            kind: ControlKind::Integer,
            op: Op::Parameter(0),
        });
    }
    let children = |items: &[Expr]| {
        items
            .iter()
            .map(|e| scan_sample_expression(e, next))
            .collect::<Option<Vec<_>>>()
    };
    let op = match &e.op {
        Op::Parameter(_) => return None,
        Op::Tuple(items) => Op::Tuple(children(items)?),
        Op::Primitive(name, items) => Op::Primitive(name.clone(), children(items)?),
        Op::Call(name, items) => Op::Call(name.clone(), children(items)?),
        Op::Field(value, i) => Op::Field(Box::new(scan_sample_expression(value, next)?), *i),
        Op::Convert(value) => Op::Convert(Box::new(scan_sample_expression(value, next)?)),
        Op::Loop {
            id,
            initial,
            predicate,
            step,
        } => Op::Loop {
            id: *id,
            initial: Box::new(scan_sample_expression(initial, next)?),
            predicate: predicate.clone(),
            step: step.clone(),
        },
        Op::Branch {
            id,
            condition,
            yes,
            no,
            state,
        } => Op::Branch {
            id: *id,
            condition: Box::new(scan_sample_expression(condition, next)?),
            yes: yes.clone(),
            no: no.clone(),
            state: Box::new(scan_sample_expression(state, next)?),
        },
        Op::Integer(_)
        | Op::SignedInteger(_)
        | Op::Float(_)
        | Op::Boolean(_)
        | Op::Text(_)
        | Op::ReadBytes(_)
        | Op::Floats(_) => e.op.clone(),
        _ => return None,
    };
    Some(Expr {
        kind: e.kind.clone(),
        op,
    })
}
/// A conservative profitability hint: leave trivial mappings in the original
/// scan. Structural/domain proofs above determine correctness independently.
fn scan_mapping_work(
    e: &Expr,
    program: &Program,
    active: &mut std::collections::BTreeSet<String>,
) -> usize {
    let mut call = |name: &String| {
        if !active.insert(name.clone()) {
            return 0;
        }
        let work = scan_mapping_work(&program.functions[name].output, program, active);
        active.remove(name);
        work
    };
    match &e.op {
        Op::Call(name, args) => {
            let work = call(name);
            1 + work
                + args
                    .iter()
                    .map(|e| scan_mapping_work(e, program, active))
                    .sum::<usize>()
        }
        Op::Loop {
            initial,
            predicate,
            step,
            ..
        } => {
            let work = call(predicate) + call(step);
            4 + work + scan_mapping_work(initial, program, active)
        }
        Op::Branch {
            condition,
            yes,
            no,
            state,
            ..
        } => {
            let work = call(yes) + call(no);
            1 + work
                + scan_mapping_work(condition, program, active)
                + scan_mapping_work(state, program, active)
        }
        Op::Primitive(_, args) | Op::Tuple(args) => {
            1 + args
                .iter()
                .map(|e| scan_mapping_work(e, program, active))
                .sum::<usize>()
        }
        Op::Match {
            scrutinee, arms, ..
        } => {
            1 + scan_mapping_work(scrutinee, program, active)
                + arms
                    .iter()
                    .map(|(condition, body)| {
                        scan_mapping_work(condition, program, active)
                            + scan_mapping_work(body, program, active)
                    })
                    .sum::<usize>()
        }
        Op::Reduce {
            start,
            step,
            end,
            body,
            ..
        } => {
            4 + [start, step, end, body]
                .into_iter()
                .map(|e| scan_mapping_work(e, program, active))
                .sum::<usize>()
        }
        Op::Field(e, _)
        | Op::Convert(e)
        | Op::Fold { body: e, .. }
        | Op::Accumulate { value: e, .. } => 1 + scan_mapping_work(e, program, active),
        _ => 0,
    }
}
struct Emit<'a, 'b, 'c, M: Module> {
    b: &'a mut FunctionBuilder<'b>,
    module: &'a mut M,
    program: &'c Program,
    simd: bool,
    narrow_uint: bool,
    narrow_arithmetic: bool,
    stack_index: bool,
    callbacks: &'c BTreeMap<String, FuncId>,
    functions: &'c BTreeMap<String, FuncId>,
    trusted_functions: &'c BTreeMap<String, FuncId>,
    function_layouts: &'c BTreeMap<String, ControlKind>,
    layouts: &'c BTreeMap<ControlKind, u64>,
    compact_refs: &'c BTreeSet<ControlKind>,
    context_facts: ContextFacts,
    error_block: Option<Block>,
    bails: BTreeMap<i64, Block>,
    depth: Value,
    arena: Option<FuncId>,
    arena_callbacks: &'c BTreeMap<(String, ControlKind), FuncId>,
    arena_context: Value,
    active_inline: BTreeMap<String, usize>,
    folds: BTreeMap<usize, Variable>,
    recursive_inline: usize,
    print: Option<FuncId>,
    bigint: Option<FuncId>,
    bigint_values: bool,
    reduce: FuncId,
    scan: Option<FuncId>,
    periodic_scan: Option<FuncId>,
    pipeline_scan: Option<FuncId>,
    block_scan: Option<FuncId>,
    write: Option<FuncId>,
    scan_callbacks: &'c BTreeMap<String, FuncId>,
    pipeline_callbacks: &'c BTreeMap<String, (FuncId, FuncId)>,
    arguments: Value,
    tables: &'a mut BTreeMap<String, DataId>,
    facts: BTreeMap<Value, u64>,
    constants: BTreeMap<Value, u64>,
    sum_parts: BTreeMap<Value, (u64, Value)>,
    float_constants: BTreeMap<Value, u64>,
    float_tables: BTreeMap<Value, Vec<u64>>,
    float_conditions: BTreeMap<Value, (FloatCC, Value, Value)>,
    count_sums: BTreeMap<Value, CountSum>,
    uint_floats: BTreeMap<Value, Value>,
    uint_divisions: BTreeMap<Value, (Value, f64)>,
    exact_float_compare: bool,
    indexed_float_tables: BTreeMap<Value, (Value, Vec<u64>)>,
    integer_conditions: BTreeMap<Value, (IntCC, Value, Value)>,
    nonzero: BTreeMap<Value, Value>,
    plus_one: BTreeMap<Value, Value>,
    byte_lanes: BTreeMap<Value, (Value, u8)>,
    reversed_heads: BTreeMap<Value, (Value, Value, u8)>,
    table_pointers: BTreeMap<DataId, Value>,
}
impl<M: Module> Emit<'_, '_, '_, M> {
    fn bigint_frame(
        &mut self,
        action: u64,
        kind: &ControlKind,
        values: &[Value],
    ) -> Result<(), String> {
        if !self.bigint_values {
            return Ok(());
        }
        let lanes = mech_engine::native_sequence::control::bigint_value_lanes(kind, true);
        let roots = self.slot((lanes.len() * 8).max(8));
        for (i, lane) in lanes.iter().enumerate() {
            self.b
                .ins()
                .store(MemFlags::new(), values[*lane], roots, (i * 8) as i32);
        }
        let output = self.slot(8);
        let args = [
            self.int(action),
            roots,
            self.int(lanes.len() as u64),
            self.int(0),
            output,
        ];
        let callee = self
            .module
            .declare_func_in_func(self.bigint.ok_or("missing big-integer ABI")?, self.b.func);
        let call = self.b.ins().call(callee, &args);
        self.status(self.b.inst_results(call)[0]);
        Ok(())
    }
    fn exact_division_compare(&mut self, cc: FloatCC, left: Value, right: Value) -> Option<Value> {
        let (integer, divisor) = *self.uint_divisions.get(&left)?;
        let maximum = *self.facts.get(&integer)?;
        if maximum > (1 << 53) {
            return None;
        }
        let strict = matches!(cc, FloatCC::LessThanOrEqual | FloatCC::GreaterThan);
        let icc = match cc {
            FloatCC::LessThan | FloatCC::LessThanOrEqual => IntCC::UnsignedLessThan,
            FloatCC::GreaterThan | FloatCC::GreaterThanOrEqual => IntCC::UnsignedGreaterThanOrEqual,
            _ => return None,
        };
        let boundary = if let Some(&bits) = self.float_constants.get(&right) {
            let cutoff = rounded_division_cutoff(maximum, divisor, f64::from_bits(bits), strict)?;
            if cutoff == 0 || cutoff > maximum {
                let greater = cutoff == 0;
                let result = if icc == IntCC::UnsignedLessThan {
                    !greater
                } else {
                    greater
                };
                return Some(self.b.ins().iconst(types::I8, i64::from(result)));
            }
            self.int(cutoff)
        } else {
            let (index, bits) = self.indexed_float_tables.get(&right)?.clone();
            let cutoffs = bits
                .iter()
                .map(|&bits| {
                    rounded_division_cutoff(maximum, divisor, f64::from_bits(bits), strict)
                })
                .collect::<Option<Vec<_>>>()?;
            let ptr = self
                .literal_table(cutoffs.iter().flat_map(|n| n.to_le_bytes()).collect())
                .ok()?;
            // The original readonly load already checked this one-based index.
            let offset = self.b.ins().iadd_imm(index, -1);
            let offset = self.b.ins().ishl_imm(offset, 3);
            let address = self.b.ins().iadd(ptr, offset);
            let boundary = self.b.ins().load(types::I64, MemFlags::new(), address, 0);
            self.facts.insert(boundary, maximum + 1);
            boundary
        };
        let result = self.b.ins().icmp(icc, integer, boundary);
        if [integer, boundary]
            .iter()
            .all(|v| self.facts.get(v).is_some_and(|&n| n <= u32::MAX as u64))
        {
            self.integer_conditions
                .insert(result, (icc, integer, boundary));
        }
        Some(result)
    }
    fn integer_arithmetic(&mut self, name: &str, a: Value, b: Value) -> Value {
        let bound = self
            .facts
            .get(&a)
            .zip(self.facts.get(&b))
            .and_then(|(&a, &b)| {
                if name == "+" {
                    a.checked_add(b)
                } else {
                    a.checked_mul(b)
                }
            });
        // Only split an addition once its *original* unsigned partial sum
        // is proved to fit. The constant and residual parts are nonnegative,
        // so neither partial sum can exceed that original bound. A dynamic
        // checked operand remains an indivisible SSA value.
        if self.program.native_functions
            && name == "+"
            && let Some(maximum) = bound
        {
            let split = |v| {
                self.constants
                    .get(&v)
                    .map(|&n| (n, None))
                    .or_else(|| self.sum_parts.get(&v).map(|&(n, x)| (n, Some(x))))
                    .unwrap_or((0, Some(v)))
            };
            let (x, left) = split(a);
            let (y, right) = split(b);
            let c = x + y;
            let sum = match (left, right) {
                (None, None) => return self.int(c),
                (Some(x), None) | (None, Some(x)) => x,
                (Some(x), Some(y)) => self.b.ins().iadd(x, y),
            };
            if c == 0 {
                self.facts.insert(sum, maximum);
                return sum;
            }
            let result = self.b.ins().iadd_imm(sum, c as i64);
            self.facts.insert(result, maximum);
            self.sum_parts.insert(result, (c, sum));
            return result;
        }
        let value = if self.narrow_arithmetic && bound.is_some_and(|max| max <= u32::MAX as u64) {
            let a = self.b.ins().ireduce(types::I32, a);
            let b = self.b.ins().ireduce(types::I32, b);
            let result = if name == "+" {
                self.b.ins().iadd(a, b)
            } else {
                self.b.ins().imul(a, b)
            };
            self.b.ins().uextend(types::I64, result)
        } else if bound.is_some() {
            // Both operations are monotone on unsigned integers. If the
            // maximum result fits, this source node cannot overflow, even
            // when the target prefers to keep the original register width.
            if name == "+" {
                self.b.ins().iadd(a, b)
            } else {
                self.b.ins().imul(a, b)
            }
        } else {
            self.checked_arithmetic(name, a, b, false)
        };
        if let Some(b) = bound {
            self.facts.insert(value, b);
        }
        value
    }
    fn checked_arithmetic(&mut self, name: &str, a: Value, b: Value, signed: bool) -> Value {
        let (result, overflow) = match (name, signed) {
            ("+", false) => self.b.ins().uadd_overflow(a, b),
            ("-", false) => self.b.ins().usub_overflow(a, b),
            ("*", false) => self.b.ins().umul_overflow(a, b),
            ("+", true) => self.b.ins().sadd_overflow(a, b),
            ("-", true) => self.b.ins().ssub_overflow(a, b),
            ("*", true) => self.b.ins().smul_overflow(a, b),
            _ => unreachable!("checked integer arithmetic"),
        };
        let valid = self.b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        self.guard(valid, 2);
        result
    }
    fn divide(&mut self, name: &str, a: Value, b: Value) -> Value {
        if let Some((&maximum, &divisor)) = self.facts.get(&a).zip(self.constants.get(&b)) {
            if divisor != 0 && (maximum as u128) < 2 * divisor as u128 {
                // A bounded cyclic index needs at most one subtraction. This
                // also preserves wrapping source arithmetic before division.
                if maximum < divisor {
                    return if name == "/" { self.int(0) } else { a };
                }
                let wraps = self.b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, a, b);
                return if name == "/" {
                    self.b.ins().uextend(types::I64, wraps)
                } else {
                    let reduced = self.b.ins().isub(a, b);
                    self.b.ins().select(wraps, reduced, a)
                };
            }
        }
        if self.narrow_uint {
            if let Some((&maximum, &divisor)) = self.facts.get(&a).zip(self.constants.get(&b)) {
                if let Some((multiplier, shift)) = bounded_reciprocal(divisor, maximum) {
                    // Keep the proven 32-bit dividend in its existing 64-bit
                    // register. Cranelift's I32 umulhi expands into extensions
                    // and two shifts; a full product needs just one shift.
                    let product = self.b.ins().imul_imm(a, multiplier as i64);
                    let quotient = self.b.ins().ushr_imm(product, shift as i64);
                    return if name == "/" {
                        quotient
                    } else {
                        let multiple = self.b.ins().imul(quotient, b);
                        self.b.ins().isub(a, multiple)
                    };
                }
            }
        }
        let narrow = self.narrow_arithmetic
            && [a, b]
                .iter()
                .all(|v| self.facts.get(v).is_some_and(|&max| max <= u32::MAX as u64));
        let (a, b) = if narrow {
            (
                self.b.ins().ireduce(types::I32, a),
                self.b.ins().ireduce(types::I32, b),
            )
        } else {
            (a, b)
        };
        let result = if name == "/" {
            self.b.ins().udiv(a, b)
        } else {
            self.b.ins().urem(a, b)
        };
        if narrow {
            self.b.ins().uextend(types::I64, result)
        } else {
            result
        }
    }
    /// Pack independent Boolean counts, preserving each IEEE comparison and
    /// ordinary wrapping integer addition. No floating arithmetic is reassociated.
    fn add_counts(&mut self, left: Value, right: Value, checked: Value) -> Value {
        let mut sum = CountSum::default();
        for value in [left, right] {
            if let Some(part) = self.count_sums.get(&value) {
                sum.terms.extend(part.terms.clone());
                sum.integers.extend(part.integers.clone());
                sum.other.extend(&part.other);
            } else {
                sum.other.push(value);
            }
        }
        let count = sum.terms.len() + sum.integers.len();
        let value = if self.simd && count <= 64 && (sum.terms.len() >= 4 || sum.integers.len() >= 2)
        {
            let zero = self.int(0);
            let mut packed_sum = self.b.ins().splat(types::I64X2, zero);
            let mut scalar_sum = self.int(0);
            for pair in sum.terms.chunks(2) {
                if pair.len() == 2 && pair[0].comparison == pair[1].comparison {
                    let left = self.pair_floats(pair[0].left, pair[1].left);
                    let right = self.pair_floats(pair[0].right, pair[1].right);
                    let masks = self.b.ins().fcmp(pair[0].comparison, left, right);
                    // True SIMD lanes are all bits set (-1). Subtract the
                    // masks directly to accumulate 0 or 1 per comparison.
                    packed_sum = self.b.ins().isub(packed_sum, masks);
                } else {
                    for term in pair {
                        scalar_sum = self.b.ins().iadd(scalar_sum, term.scalar);
                    }
                }
            }
            let lo = self.b.ins().extractlane(packed_sum, 0);
            let hi = self.b.ins().extractlane(packed_sum, 1);
            let packed = self.b.ins().iadd(lo, hi);
            let mut result = self.b.ins().iadd(packed, scalar_sum);
            if !sum.integers.is_empty() {
                let zero32 = self.b.ins().iconst(types::I32, 0);
                let mut masks_sum = self.b.ins().splat(types::I32X4, zero32);
                for chunk in sum.integers.chunks(4) {
                    if chunk
                        .iter()
                        .all(|term| term.comparison == chunk[0].comparison)
                    {
                        let left =
                            self.quad_integers(&chunk.iter().map(|t| t.left).collect::<Vec<_>>());
                        let right =
                            self.quad_integers(&chunk.iter().map(|t| t.right).collect::<Vec<_>>());
                        let mut masks = self.b.ins().icmp(chunk[0].comparison, left, right);
                        if chunk.len() < 4 {
                            let bytes = (0..4)
                                .flat_map(|i| {
                                    (if i < chunk.len() { u32::MAX } else { 0 }).to_le_bytes()
                                })
                                .collect::<Vec<_>>();
                            let data = self.b.func.dfg.constants.insert(ConstantData::from(bytes));
                            let mask = self.b.ins().vconst(types::I32X4, data);
                            masks = self.b.ins().band(masks, mask);
                        }
                        masks_sum = self.b.ins().iadd(masks_sum, masks);
                    } else {
                        for term in chunk {
                            result = self.b.ins().iadd(result, term.scalar);
                        }
                    }
                }
                let pairs = self.b.ins().iadd_pairwise(masks_sum, masks_sum);
                let total = self.b.ins().iadd_pairwise(pairs, pairs);
                let negative_count = self.b.ins().extractlane(total, 0);
                let integer_count = self.b.ins().ineg(negative_count);
                let integer_count = self.b.ins().uextend(types::I64, integer_count);
                result = self.b.ins().iadd(result, integer_count);
            }
            for other in &sum.other {
                result = self.b.ins().iadd(result, *other);
            }
            result
        } else {
            checked
        };
        if count != 0 && count <= 64 {
            self.count_sums.insert(value, sum);
        }
        value
    }
    fn quad_integers(&mut self, values: &[Value]) -> Value {
        let mut numbers = Vec::new();
        for value in values {
            if let Some(&n) = self.constants.get(value) {
                numbers.push(n as u32);
            } else {
                break;
            }
        }
        if numbers.len() == values.len() {
            numbers.resize(4, 0);
            let data = self.b.func.dfg.constants.insert(ConstantData::from(
                numbers
                    .iter()
                    .flat_map(|n| n.to_le_bytes())
                    .collect::<Vec<_>>(),
            ));
            return self.b.ins().vconst(types::I32X4, data);
        }
        let first = self.b.ins().ireduce(types::I32, values[0]);
        let mut packed = self.b.ins().splat(types::I32X4, first);
        for (lane, &value) in values.iter().enumerate().skip(1) {
            if value != values[0] {
                let value = self.b.ins().ireduce(types::I32, value);
                packed = self.b.ins().insertlane(packed, value, lane as u8);
            }
        }
        packed
    }
    fn pair_floats(&mut self, first: Value, second: Value) -> Value {
        if let Some((&a, &b)) = self
            .float_constants
            .get(&first)
            .zip(self.float_constants.get(&second))
        {
            let bytes = a
                .to_le_bytes()
                .into_iter()
                .chain(b.to_le_bytes())
                .collect::<Vec<_>>();
            let constant = self.b.func.dfg.constants.insert(ConstantData::from(bytes));
            return self.b.ins().vconst(types::F64X2, constant);
        }
        let vector = self.b.ins().splat(types::F64X2, first);
        if first == second {
            vector
        } else {
            self.b.ins().insertlane(vector, second, 1)
        }
    }
    fn literal_table(&mut self, data: Vec<u8>) -> Result<Value, String> {
        let key = format!(
            "mech_control_literal_{}",
            data.iter().map(|v| format!("{v:02x}")).collect::<String>()
        );
        self.table(key, data)
    }
    fn encoded_scalar(&mut self, value: Value) -> Value {
        match self.b.func.dfg.value_type(value) {
            types::F64 => self.b.ins().bitcast(types::I64, MemFlags::new(), value),
            types::I8 => self.b.ins().uextend(types::I64, value),
            _ => value,
        }
    }
    fn decoded_scalar(&mut self, value: Value, kind: Type) -> Value {
        match kind {
            types::F64 => self.b.ins().bitcast(types::F64, MemFlags::new(), value),
            types::I8 => self.b.ins().ireduce(types::I8, value),
            _ => value,
        }
    }
    fn int(&mut self, n: u64) -> Value {
        let v = self.b.ins().iconst(types::I64, n as i64);
        self.facts.insert(v, n);
        self.constants.insert(v, n);
        v
    }
    fn error_target(&mut self) -> Block {
        if let Some(block) = self.error_block {
            return block;
        }
        let block = self.b.create_block();
        self.b.append_block_param(block, types::I64);
        self.b.set_cold_block(block);
        self.error_block = Some(block);
        block
    }
    fn guard(&mut self, valid: Value, status: i64) {
        let good = self.b.create_block();
        // Share one cold return per failure code. Successful paths never
        // materialize a status register or cross a failure continuation.
        if let Some(&bad) = self.bails.get(&status) {
            self.b.ins().brif(valid, good, &[], bad, &[]);
        } else {
            let cold = self.b.create_block();
            self.b.set_cold_block(cold);
            self.bails.insert(status, cold);
            self.b.ins().brif(valid, good, &[], cold, &[]);
            self.b.switch_to_block(cold);
            let error = self.b.ins().iconst(types::I64, status);
            self.failure(error);
        }
        self.b.switch_to_block(good);
    }
    fn vector(&mut self, data: [u8; 16]) -> Value {
        let constant = self
            .b
            .func
            .dfg
            .constants
            .insert(ConstantData::from(data.to_vec()));
        self.b.ins().vconst(types::I8X16, constant)
    }
    fn zero(&mut self, kind: Type) -> Value {
        match kind {
            types::F64 => self.b.ins().f64const(0.0),
            types::I8X16 => self.vector([0; 16]),
            _ => self.b.ins().iconst(kind, 0),
        }
    }
    fn slot(&mut self, n: usize) -> Value {
        let s = self.b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            n as u32,
            4,
        ));
        self.b.ins().stack_addr(types::I64, s, 0)
    }
    fn failure(&mut self, status: Value) {
        let kinds: Vec<_> = self
            .b
            .func
            .signature
            .returns
            .iter()
            .skip(1)
            .map(|p| p.value_type)
            .collect();
        let mut values = vec![status];
        for kind in kinds {
            values.push(self.zero(kind));
        }
        self.b.ins().return_(&values);
    }
    fn call(&mut self, name: &str, params: &[Value]) -> Result<Values, String> {
        let f = self
            .program
            .functions
            .get(name)
            .ok_or("missing native function")?;
        let active = self.active_inline.get(name).copied().unwrap_or(0);
        if f.native_inline
            || (self.functions.contains_key(name)
                && (active == 0 || active <= self.recursive_inline)
                && std::env::var("MECH_CONTROL_INLINE").as_deref() != Ok("0"))
        {
            if active == 0
                && params.is_empty()
                && let Some(batch) = super::record_batch::Batch::plan(self.program, name)
            {
                return Ok(vec![self.allocate_batch(batch)]);
            }
            let original_depth = self.depth;
            if active > 0 {
                self.depth = self.b.ins().iadd_imm(original_depth, 1);
                let valid = self
                    .b
                    .ins()
                    .icmp_imm(IntCC::UnsignedLessThan, self.depth, 128);
                self.guard(valid, 8);
            }
            self.active_inline.insert(name.to_owned(), active + 1);
            let caller_bigint_values = self.bigint_values;
            let caller_folds = std::mem::take(&mut self.folds);
            // A value-free callee only borrows existing handles, so its empty
            // frame cannot own or promote anything, including in nested calls.
            self.bigint_values &= self.program.computation.functions[name].big_integer_values;
            let result: Result<Values, String> = (|| {
                self.bigint_frame(40, &ControlKind::Integer, &[])?;
                let values = self.expression(&f.output, params, &mut BTreeMap::new())?;
                self.bigint_frame(41, &f.output.kind, &values)?;
                Ok(values)
            })();
            self.bigint_values = caller_bigint_values;
            self.folds = caller_folds;
            if active == 0 {
                self.active_inline.remove(name);
            } else {
                self.active_inline.insert(name.to_owned(), active);
            }
            self.depth = original_depth;
            return result;
        }
        if let Some(&normal) = self.functions.get(name) {
            let id = if self.context_facts.valid
                && self.context_facts.layout.as_ref() == self.function_layouts.get(name)
            {
                self.trusted_functions.get(name).copied().unwrap_or(normal)
            } else {
                normal
            };
            let kinds = types_for(&f.output.kind);
            let register = register_result(&f.output.kind);
            let output = if register {
                None
            } else {
                Some(self.slot((kinds.len() * 16).max(16)))
            };
            let depth = self.b.ins().iadd_imm(self.depth, 1);
            let mut args = vec![depth, self.arena_context];
            args.extend_from_slice(params);
            if let Some(output) = output {
                args.push(output);
            }
            let callee = self.module.declare_func_in_func(id, self.b.func);
            let call = self.b.ins().call(callee, &args);
            let results = self.b.inst_results(call).to_vec();
            self.status(results[0]);
            if register {
                Ok(vec![results[1]])
            } else {
                Ok(kinds
                    .into_iter()
                    .enumerate()
                    .map(|(i, kind)| {
                        self.b
                            .ins()
                            .load(kind, MemFlags::new(), output.unwrap(), (i * 16) as i32)
                    })
                    .collect())
            }
        } else {
            let caller_bigint_values = self.bigint_values;
            let caller_folds = std::mem::take(&mut self.folds);
            // The inferred callee summary includes transitive value creation;
            // borrowed returns require no ownership transfer without it.
            self.bigint_values &= self.program.computation.functions[name].big_integer_values;
            let result = (|| {
                self.bigint_frame(40, &ControlKind::Integer, &[])?;
                let values = self.expression(&f.output, params, &mut BTreeMap::new())?;
                self.bigint_frame(41, &f.output.kind, &values)?;
                Ok(values)
            })();
            self.bigint_values = caller_bigint_values;
            self.folds = caller_folds;
            result
        }
    }
    fn status(&mut self, status: Value) {
        if self.program.native_functions {
            let good = self.b.create_block();
            let bad = self.error_target();
            let valid = self.b.ins().icmp_imm(IntCC::Equal, status, 0);
            self.b.ins().brif(valid, good, &[], bad, &[status.into()]);
            self.b.switch_to_block(good);
            return;
        }

        let good = self.b.create_block();
        let bad = self.b.create_block();
        let valid = self.b.ins().icmp_imm(IntCC::Equal, status, 0);
        self.b.ins().brif(valid, good, &[], bad, &[]);
        self.b.switch_to_block(bad);
        self.failure(status);
        self.b.switch_to_block(good);
    }
    fn table(&mut self, name: String, data: Vec<u8>) -> Result<Value, String> {
        let id = if let Some(id) = self.tables.get(&name) {
            *id
        } else {
            let id = self
                .module
                .declare_data(&name, Linkage::Local, false, false)
                .map_err(|e| e.to_string())?;
            let mut desc = DataDescription::new();
            desc.define(data.into_boxed_slice());
            desc.set_align(16);
            self.module
                .define_data(id, &desc)
                .map_err(|e| e.to_string())?;
            self.tables.insert(name, id);
            id
        };
        if let Some(&value) = self.table_pointers.get(&id) {
            return Ok(value);
        }
        // A local immutable table has one address for the entire function.
        // Place its definition in the entry block to dominate all uses.
        use cranelift_codegen::cursor::{Cursor, FuncCursor};
        let gv = self.module.declare_data_in_func(id, self.b.func);
        let entry = self.b.func.layout.entry_block().unwrap();
        let mut cursor = FuncCursor::new(self.b.func);
        cursor.goto_first_inst(entry);
        let value = cursor.ins().global_value(types::I64, gv);
        self.table_pointers.insert(id, value);
        Ok(value)
    }
    fn check_context(&mut self) {
        if !self.context_facts.valid {
            let valid = self
                .b
                .ins()
                .icmp_imm(IntCC::NotEqual, self.arena_context, 0);
            self.guard(valid, 9);
            self.context_facts.valid = true;
        }
    }
    fn check_layout(&mut self, layout: &ControlKind) {
        self.check_context();
        if self.context_facts.layout.as_ref() != Some(layout) {
            let actual = self.b.ins().load(
                types::I64,
                MemFlags::new(),
                self.arena_context,
                super::RefArenaContext::LAYOUT,
            );
            let valid = self
                .b
                .ins()
                .icmp_imm(IntCC::Equal, actual, self.layouts[layout] as i64);
            self.guard(valid, 9);
            self.context_facts.layout = Some(layout.clone());
        }
    }
    fn store_lane(&mut self, compact: bool, word: Value, dest: Value, offset: i32) {
        if compact {
            self.b.ins().istore32(MemFlags::new(), word, dest, offset);
        } else {
            self.b.ins().store(MemFlags::new(), word, dest, offset);
        }
    }
    /// Batch::plan already proved each reference is null or an earlier
    /// row. For each 32-bit field store either a literal or cursor + index.
    /// The capacity guard dominates all stores and compact_capacity proves
    /// the last handle fits u32. Keep the same eight-byte row alignment.
    fn store_compact_batch(
        &mut self,
        batch: &super::record_batch::Batch,
        cursor: Value,
        dest: Value,
    ) {
        use super::record_batch::Word;
        let word_cursor = self.b.ins().ireduce(types::I32, cursor);
        let cursors = self.b.ins().splat(types::I32X4, word_cursor);
        let mut words = Vec::new();
        for row in &batch.rows {
            words.extend(row.iter().copied());
            words.resize(words.len().next_multiple_of(2), Word::Bits(0));
        }
        let mut chunks = words.chunks_exact(4);
        for (i, chunk) in chunks.by_ref().enumerate() {
            let mut add = [0_u8; 16];
            let mut mask = [0_u8; 16];
            for (lane, word) in chunk.iter().enumerate() {
                let n = match word {
                    Word::Bits(v) => *v as u32,
                    Word::Handle(index) => {
                        mask[lane * 4..lane * 4 + 4].fill(255);
                        *index as u32
                    }
                };
                add[lane * 4..lane * 4 + 4].copy_from_slice(&n.to_le_bytes());
            }
            let c = self
                .b
                .func
                .dfg
                .constants
                .insert(ConstantData::from(mask.to_vec()));
            let m = self.b.ins().vconst(types::I32X4, c);
            let base = if mask == [255u8; 16] {
                cursors
            } else {
                self.b.ins().band(cursors, m)
            };
            let c = self
                .b
                .func
                .dfg
                .constants
                .insert(ConstantData::from(add.to_vec()));
            let add = self.b.ins().vconst(types::I32X4, c);
            let packed = if mask == [0u8; 16] {
                add
            } else {
                self.b.ins().iadd(base, add)
            };
            self.b
                .ins()
                .store(MemFlags::new(), packed, dest, (16 * i) as i32);
        }
        for (i, word) in chunks.remainder().iter().enumerate() {
            let n = match word {
                Word::Bits(n) => self.int(*n),
                Word::Handle(n) => self.b.ins().iadd_imm(cursor, *n as i64),
            };
            self.store_lane(
                true,
                n,
                dest,
                ((words.len() - chunks.remainder().len() + i) * 4) as i32,
            );
        }
    }

    fn allocate_batch(&mut self, batch: super::record_batch::Batch) -> Value {
        use super::{RefArenaContext, record_batch::Word};
        self.check_layout(&batch.layout);
        let base = self.arena_base();
        let capacity = self.arena_capacity();
        let cursor = self.b.ins().load(
            types::I64,
            MemFlags::new(),
            self.arena_context,
            RefArenaContext::CURSOR,
        );
        // An admitted arena's cursor never exceeds capacity. Every operation
        // in this closed group is an allocation of the same layout, so its
        // only possible error is exhaustion. No partial result escapes.
        let available = self.b.ins().isub(capacity, cursor);
        let fits = self.b.ins().icmp_imm(
            IntCC::UnsignedGreaterThanOrEqual,
            available,
            batch.rows.len() as i64,
        );
        self.guard(fits, 9);
        let compact = self.compact_refs.contains(&batch.layout);
        let lane = if compact { 4 } else { 8 };
        let stride = (batch.rows[0].len() * lane).next_multiple_of(8);
        let offset = self.b.ins().imul_imm(cursor, stride as i64);
        let dest = self.b.ins().iadd(base, offset);
        if compact && self.simd && cfg!(target_endian = "little") {
            self.store_compact_batch(&batch, cursor, dest);
        } else {
            let mut handles = Vec::with_capacity(batch.rows.len());
            for (i, row) in batch.rows.iter().enumerate() {
                for (j, field) in row.iter().enumerate() {
                    let word = match *field {
                        Word::Bits(n) => self.b.ins().iconst(types::I64, n as i64),
                        Word::Handle(n) => handles[n - 1],
                    };
                    self.store_lane(compact, word, dest, (i * stride + j * lane) as i32);
                }
                handles.push(self.b.ins().iadd_imm(cursor, (i + 1) as i64));
            }
        }
        let last = self.b.ins().iadd_imm(cursor, batch.rows.len() as i64);
        self.b.ins().store(
            MemFlags::new(),
            last,
            self.arena_context,
            RefArenaContext::CURSOR,
        );
        last
    }
    fn arena_base(&mut self) -> Value {
        if let Some(value) = self.context_facts.base {
            return value;
        }
        let value = self.b.ins().load(
            types::I64,
            MemFlags::new(),
            self.arena_context,
            super::RefArenaContext::BASE,
        );
        self.context_facts.base = Some(value);
        value
    }
    fn arena_capacity(&mut self) -> Value {
        if let Some(value) = self.context_facts.capacity {
            return value;
        }
        let value = self.b.ins().load(
            types::I64,
            MemFlags::new(),
            self.arena_context,
            super::RefArenaContext::CAPACITY,
        );
        self.context_facts.capacity = Some(value);
        value
    }
    // A scalar is a particular byte of a vector at the join only when both
    // incoming edges establish that relation. Check the initial SSA values
    // and the corresponding expressions returned by the step. The step
    // expression memo shares each repeated value within one invocation.
    fn loop_projections(&mut self, initial: &[Value], state: &[Value], step: &Expr) {
        let Op::Tuple(next) = &returned(step).op else {
            return;
        };
        if next.len() != state.len() || next.iter().any(|e| types_for(&e.kind).len() != 1) {
            return;
        }
        for (i, e) in next.iter().enumerate() {
            if let Some(&(vector, lane)) = self.byte_lanes.get(&initial[i])
                && let Op::Primitive(op, args) = &e.op
                && op == "sequence/get"
                && let [data, index] = args.as_slice()
                && matches!(data.kind, ControlKind::Bytes(1..=16))
                && matches!(index.op, Op::Integer(k) if k==u64::from(lane)+1)
                && let Some(j) = initial
                    .iter()
                    .zip(next)
                    .position(|(&v, x)| v == vector && x == data)
            {
                self.byte_lanes.insert(state[i], (state[j], lane));
            }
        }
    }

    /// Start at zero and execute at most 255 steps before returning to the
    /// ordinary checked loop. The predicate is tested before each step.
    /// On exhaustion, resume at the next head with *all* fields restored.
    fn emit_counter_prefix(
        &mut self,
        plan: PackedCounters,
        initial: &[Value],
        bounds: &[Option<u64>],
        step: &str,
        predicate: &str,
        exit: Block,
        head: Block,
    ) -> Result<(), String> {
        let fast = self.b.create_block();
        let advance = self.b.create_block();
        let done = self.b.create_block();
        let resume = self.b.create_block();
        self.b.set_cold_block(resume);
        let zero = self.int(0);
        let entry = plan.pack_state(initial, zero, self.int(255));
        for &v in &entry {
            self.b
                .append_block_param(fast, self.b.func.dfg.value_type(v));
        }
        self.b
            .ins()
            .jump(fast, &entry.into_iter().map(Into::into).collect::<Vec<_>>());
        self.b.switch_to_block(fast);
        let mut state = self.b.block_params(fast).to_vec();
        let fuel = state.pop().unwrap();
        let word = state.pop().unwrap();
        for &(i, _) in &plan.lanes {
            state.insert(i, zero);
        }
        for (&v, &bound) in state.iter().zip(bounds) {
            if let Some(max) = bound {
                self.facts.insert(v, max);
            }
        }
        let out = &self.program.functions[step].output;
        self.loop_projections(initial, &state, out);
        // Independent OR chains avoid serializing all shifts behind one another.
        let mut parts = [zero; 2];
        for (k, &(_, input)) in plan.lanes.iter().enumerate() {
            let shifted = self.b.ins().ishl_imm(state[input], (k * 8) as i64);
            parts[k % 2] = self.b.ins().bor(parts[k % 2], shifted);
        }
        let digits = self.b.ins().bor(parts[0], parts[1]);
        if plan.tests_inputs {
            let end = self.b.ins().icmp_imm(IntCC::Equal, digits, 0);
            self.b.ins().brif(end, done, &[], advance, &[]);
        } else {
            plan.unpack(self.b, &mut state, word);
            let test = self.call(predicate, &state)?[0];
            self.b.ins().brif(test, advance, &[], done, &[]);
        }
        self.b.switch_to_block(done);
        let mut result = state.clone();
        if plan.tests_inputs {
            plan.unpack(self.b, &mut result, word);
        }
        self.b.ins().jump(
            exit,
            &result.into_iter().map(Into::into).collect::<Vec<_>>(),
        );
        self.b.switch_to_block(advance);
        if plan.tests_inputs {
            plan.unpack(self.b, &mut state, word);
        }
        for &(i, _) in &plan.lanes {
            self.facts.insert(state[i], 254);
        }
        let mut next = self.call(step, &state)?;
        self.bigint_frame(42, &out.kind, &next)?;
        // Each input x is in 0..=127. Adding 127 cannot carry into another
        // byte and sets bit 7 iff x != 0. Each counter is at most 254 before
        // this update, so adding its extracted bit cannot carry either.
        let high = self.b.ins().iadd_imm(digits, 0x7f7f_7f7f_7f7f_7f7f);
        let bits = self.b.ins().ushr_imm(high, 7);
        let increments = self.b.ins().band_imm(bits, 0x0101_0101_0101_0101);
        let updated = self.b.ins().iadd(word, increments);
        let remaining = self.b.ins().iadd_imm(fuel, -1);
        let again = plan.pack_state(&next, updated, remaining);
        self.b.ins().brif(
            remaining,
            fast,
            &again.into_iter().map(Into::into).collect::<Vec<_>>(),
            resume,
            &[],
        );
        self.b.switch_to_block(resume);
        plan.unpack(self.b, &mut next, updated);
        self.b
            .ins()
            .jump(head, &next.into_iter().map(Into::into).collect::<Vec<_>>());
        Ok(())
    }

    /// A single, short, unit-stride generator with a Boolean count.
    /// Require exact bounds, never an upper estimate. More involved folds,
    /// unknown lengths and effectful predicates retain the ordinary loop.
    fn fixed_counts<'e>(
        &self,
        fold: usize,
        body: &'e Expr,
        params: &[Value],
    ) -> Option<(usize, u64, u64, &'e Expr)> {
        let Op::Reduce {
            fold: generator,
            index,
            start,
            step,
            end,
            inclusive,
            body,
            ..
        } = &body.op
        else {
            return None;
        };
        let Op::Accumulate {
            fold: target,
            value,
        } = &body.op
        else {
            return None;
        };
        let Op::Primitive(op, args) = &value.op else {
            return None;
        };
        if *generator != fold
            || *target != fold
            || !matches!(step.op, Op::Integer(1))
            || op != "control/select"
            || !matches!(args[1].op, Op::Integer(1))
            || !matches!(args[2].op, Op::Integer(0))
            || !super::scan_stride::straight_line(&args[0])
        {
            return None;
        }
        let bound = |e: &Expr| match &e.op {
            Op::Integer(n) => Some(*n),
            Op::Primitive(op, args) if op == "sequence/length" => match &args[0].op {
                Op::Floats(v) => Some(v.len() as u64),
                Op::ReadBytes(v) => Some(v.len() as u64),
                Op::Parameter(i) => self.constants.get(params.get(*i + 1)?).copied(),
                _ => None,
            },
            _ => None,
        };
        let from = bound(start)?;
        let count = bound(end)?
            .checked_sub(from)?
            .checked_add(u64::from(*inclusive))?;
        (1..=32)
            .contains(&count)
            .then_some((*index, from, count, value))
    }
    fn expression(
        &mut self,
        e: &Expr,
        params: &[Value],
        memo: &mut BTreeMap<Expr, Values>,
    ) -> Result<Values, String> {
        if let Some(value) = memo.get(e) {
            return Ok(value.clone());
        }
        let out = match &e.op {
            Op::Integer(n) => vec![self.int(*n)],
            Op::SignedInteger(n) => vec![self.b.ins().iconst(types::I64, *n)],
            Op::Convert(inner) => {
                let value = self.expression(inner, params, memo)?[0];
                let value = match (&inner.kind, &e.kind) {
                    (ControlKind::Integer, ControlKind::SignedInteger) => {
                        let valid =
                            self.b
                                .ins()
                                .icmp_imm(IntCC::SignedGreaterThanOrEqual, value, 0);
                        self.guard(valid, 2);
                        value
                    }
                    (ControlKind::SignedInteger, ControlKind::Integer) => {
                        let valid =
                            self.b
                                .ins()
                                .icmp_imm(IntCC::SignedGreaterThanOrEqual, value, 0);
                        self.guard(valid, 2);
                        value
                    }
                    (ControlKind::Integer, ControlKind::Float) => {
                        self.b.ins().fcvt_from_uint(types::F64, value)
                    }
                    (ControlKind::SignedInteger, ControlKind::Float) => {
                        self.b.ins().fcvt_from_sint(types::F64, value)
                    }
                    _ => return Err("unsupported native scalar conversion".into()),
                };
                vec![value]
            }
            Op::Float(bits) => {
                let value = self.b.ins().f64const(Ieee64::with_bits(*bits));
                self.float_constants.insert(value, *bits);
                vec![value]
            }
            Op::ReadBytes(data) => vec![
                self.literal_table(data.clone())?,
                self.int(data.len() as u64),
            ],
            Op::Floats(bits) => {
                let ptr =
                    self.literal_table(bits.iter().flat_map(|v| v.to_le_bytes()).collect())?;
                self.float_tables.insert(ptr, bits.clone());
                vec![ptr, self.int(bits.len() as u64)]
            }
            Op::Boolean(b) => vec![self.b.ins().iconst(types::I8, i64::from(*b))],
            Op::Text(_) | Op::Type => vec![],
            Op::Parameter(i) => params[*i..*i + types_for(&e.kind).len()].to_vec(),
            Op::Local(_) => return Err("unbound native comprehension local".into()),
            Op::Tuple(items) => {
                let mut out = Vec::new();
                for item in items {
                    out.extend(self.expression(item, params, memo)?);
                }
                out
            }
            Op::Field(value, i) => {
                let kinds = field_kinds(&value.kind);
                let offset: usize = kinds[..*i].iter().map(|k| types_for(k).len()).sum();
                let values = self.expression(value, params, memo)?;
                values[offset..offset + types_for(&kinds[*i]).len()].to_vec()
            }
            Op::Sequence { effects, output } => {
                for effect in effects {
                    self.expression(effect, params, memo)?;
                }
                self.expression(output, params, memo)?
            }
            Op::Heap {
                action,
                arguments,
                arity,
                layout,
                ..
            } => {
                if (10..=33).contains(action) {
                    let mut values = vec![self.int(*action)];
                    for arg in arguments {
                        values.extend(self.expression(arg, params, memo)?);
                    }
                    while values.len() < 4 {
                        values.push(self.int(0));
                    }
                    let output = self.slot(8);
                    values.push(output);
                    let callee = self.module.declare_func_in_func(
                        self.bigint.ok_or("missing big-integer ABI")?,
                        self.b.func,
                    );
                    let call = self.b.ins().call(callee, &values);
                    let status = self.b.inst_results(call)[0];
                    self.status(status);
                    let result = self.b.ins().load(types::I64, MemFlags::new(), output, 0);
                    vec![self.decoded_scalar(result, types_for(&e.kind)[0])]
                } else if *action == 0 {
                    vec![self.int(0)]
                } else {
                    let mut values = Vec::new();
                    for arg in arguments {
                        values.extend(self.expression(arg, params, memo)?);
                    }
                    let layout = layout.as_ref().ok_or("record layout")?;
                    self.check_layout(layout);
                    let compact = self.compact_refs.contains(layout);
                    let lane = if compact { 4 } else { 8 };
                    let stride = (*arity * lane).next_multiple_of(8);
                    let base = self.arena_base();
                    let cursor = self.b.ins().load(
                        types::I64,
                        MemFlags::new(),
                        self.arena_context,
                        super::RefArenaContext::CURSOR,
                    );
                    if *action == 1 {
                        let capacity = self.arena_capacity();
                        let valid = self.b.ins().icmp(IntCC::UnsignedLessThan, cursor, capacity);
                        self.guard(valid, 9);
                        // Every Ref originates from null, an allocation, or a
                        // checked read in this live region. Scalar-only scope
                        // boundaries prevent cross-region and retired references.
                        let offset = self.b.ins().imul_imm(cursor, stride as i64);
                        let address = self.b.ins().iadd(base, offset);
                        for (i, value) in values.iter().enumerate() {
                            let value = self.encoded_scalar(*value);
                            self.store_lane(compact, value, address, (i * lane) as i32);
                        }
                        let handle = self.b.ins().iadd_imm(cursor, 1);
                        self.b.ins().store(
                            MemFlags::new(),
                            handle,
                            self.arena_context,
                            super::RefArenaContext::CURSOR,
                        );
                        vec![handle]
                    } else if *action == 2 {
                        let handle = values[0];
                        let index = self.b.ins().iadd_imm(handle, -1);
                        let valid = self.b.ins().icmp(IntCC::UnsignedLessThan, index, cursor);
                        self.guard(valid, 9);
                        let offset = self.b.ins().imul_imm(index, stride as i64);
                        let address = self.b.ins().iadd(base, offset);
                        if compact && cfg!(target_endian = "little") {
                            // The guarded address points to an initialized record.
                            // Combine adjacent fields only. An odd last field
                            // has four bytes of padding which may be uninitialized.
                            let mut fields = Vec::with_capacity(*arity);
                            for i in 0..arity / 2 {
                                let bits = self.b.ins().load(
                                    types::I64,
                                    MemFlags::new(),
                                    address,
                                    (i * 8) as i32,
                                );
                                fields.push(self.b.ins().band_imm(bits, u32::MAX as i64));
                                fields.push(self.b.ins().ushr_imm(bits, 32));
                            }
                            if arity % 2 != 0 {
                                fields.push(self.b.ins().uload32(
                                    MemFlags::new(),
                                    address,
                                    ((*arity - 1) * 4) as i32,
                                ));
                            }
                            for &v in &fields {
                                self.facts.insert(v, u32::MAX as u64);
                            }
                            fields
                        } else {
                            types_for(&e.kind)
                                .into_iter()
                                .enumerate()
                                .map(|(i, kind)| {
                                    let offset = (i * lane) as i32;
                                    if compact {
                                        self.b.ins().uload32(MemFlags::new(), address, offset)
                                    } else {
                                        let bits = self.b.ins().load(
                                            types::I64,
                                            MemFlags::new(),
                                            address,
                                            offset,
                                        );
                                        self.decoded_scalar(bits, kind)
                                    }
                                })
                                .collect()
                        }
                    } else {
                        return Err("unsupported reference record action".into());
                    }
                }
            }
            Op::Arena {
                capacity,
                arity,
                layout,
                function,
                arguments,
                ..
            } => {
                let capacity_value = if let Some(capacity) = capacity {
                    Some(self.expression(capacity, params, memo)?[0])
                } else {
                    None
                };
                let args = self.expression(arguments, params, memo)?;
                if let Some(capacity) = capacity_value {
                    let input = self.slot((args.len() * 8).max(16));
                    for (i, value) in args.iter().enumerate() {
                        let value = self.encoded_scalar(*value);
                        self.b
                            .ins()
                            .store(MemFlags::new(), value, input, (i * 8) as i32);
                    }
                    let output = self.slot((types_for(&e.kind).len() * 8).max(16));
                    let layout_id = self.int(self.layouts[layout]);
                    // Handles are one-based row indices. Null is zero and the
                    // callback boundary admits no external references. The
                    // host reserves whole u64 words, rounding each row up.
                    let words = if self.compact_refs.contains(layout) {
                        let fits = self.b.ins().icmp_imm(
                            IntCC::UnsignedLessThanOrEqual,
                            capacity,
                            u32::MAX as i64,
                        );
                        self.guard(fits, 9);
                        arity.div_ceil(2)
                    } else {
                        *arity
                    };
                    let arity = self.int(words as u64);
                    let count = self.int(args.len() as u64);
                    let callback = self.module.declare_func_in_func(
                        self.arena_callbacks[&(function.clone(), layout.clone())],
                        self.b.func,
                    );
                    let address = self.b.ins().func_addr(types::I64, callback);
                    let callee = self
                        .module
                        .declare_func_in_func(self.arena.ok_or("missing arena ABI")?, self.b.func);
                    let call = self.b.ins().call(
                        callee,
                        &[capacity, arity, layout_id, address, input, count, output],
                    );
                    let status = self.b.inst_results(call)[0];
                    self.status(status);
                    types_for(&e.kind)
                        .iter()
                        .enumerate()
                        .map(|(i, kind)| {
                            self.b
                                .ins()
                                .load(*kind, MemFlags::new(), output, (i * 8) as i32)
                        })
                        .collect()
                } else {
                    self.check_context();
                    let mark = self.b.ins().load(
                        types::I64,
                        MemFlags::new(),
                        self.arena_context,
                        super::RefArenaContext::CURSOR,
                    );
                    let values = self.call(function, &args)?;
                    self.b.ins().store(
                        MemFlags::new(),
                        mark,
                        self.arena_context,
                        super::RefArenaContext::CURSOR,
                    );
                    values
                }
            }
            Op::Print { format, values, .. } => {
                let ptr = self.literal_table(format.as_bytes().to_vec())?;
                let length = self.int(format.len() as u64);
                let fields = self.int(values.len() as u64);
                let input = self.slot((values.len() * 8).max(16));
                let codes = self.literal_table(
                    values
                        .iter()
                        .map(|value| u8::from(value.kind == ControlKind::SignedInteger))
                        .collect(),
                )?;
                for (i, value) in values.iter().enumerate() {
                    let value = self.expression(value, params, memo)?[0];
                    self.b
                        .ins()
                        .store(MemFlags::new(), value, input, (i * 8) as i32);
                }
                let callee = self
                    .module
                    .declare_func_in_func(self.print.ok_or("missing print ABI")?, self.b.func);
                let call = self
                    .b
                    .ins()
                    .call(callee, &[ptr, length, input, fields, codes]);
                let status = self.b.inst_results(call)[0];
                self.status(status);
                vec![self.int(0)]
            }
            Op::Invoke {
                name,
                arguments: args,
                ..
            }
            | Op::Call(name, args) => {
                let mut values = Vec::new();
                for arg in args {
                    values.extend(self.expression(arg, params, memo)?);
                }
                self.call(name, &values)?
            }
            Op::Loop {
                initial,
                predicate,
                step,
                ..
            } => {
                let initial_values = self.expression(initial, params, memo)?;
                self.bigint_frame(40, &ControlKind::Integer, &[])?;
                let loop_context = self.context_facts.clone();
                let loop_facts = self.facts.clone();
                let head = self.b.create_block();
                let body = self.b.create_block();
                let exit = self.b.create_block();
                for t in types_for(&e.kind) {
                    self.b.append_block_param(head, t);
                    self.b.append_block_param(exit, t);
                }
                let step_expr = &self.program.functions[step].output;
                let invariant = identity_fields(step_expr);
                let initial_bounds: Vec<_> = initial_values
                    .iter()
                    .map(|v| self.facts.get(v).copied())
                    .collect();
                let bounds = loop_bounds(initial_bounds.clone(), step, &e.kind, self.program);
                if (!self.program.native_functions
                    || [step, predicate].iter().all(|name| {
                        let summary = &self.program.computation.functions[*name];
                        self.program.functions[*name].native_inline
                            && summary.independent_worker()
                            && !summary.uses_managed_memory
                    }))
                    && !nested_loop(step_expr, self.program, &mut BTreeSet::new())
                    && let Some(plan) = PackedCounters::plan(
                        step_expr,
                        &self.program.functions[predicate].output,
                        &initial_bounds,
                        &bounds,
                    )
                {
                    self.emit_counter_prefix(
                        plan,
                        &initial_values,
                        &bounds,
                        step,
                        predicate,
                        exit,
                        head,
                    )?;
                    self.facts = loop_facts.clone();
                    self.context_facts = loop_context.clone();
                    self.b.set_cold_block(head);
                    self.b.set_cold_block(body);
                } else {
                    self.b.ins().jump(
                        head,
                        &initial_values
                            .iter()
                            .copied()
                            .map(Into::into)
                            .collect::<Vec<_>>(),
                    );
                }
                self.b.switch_to_block(head);
                let mut state = self.b.block_params(head).to_vec();
                for (i, value) in state.iter_mut().enumerate() {
                    if invariant[i] == Some(i) {
                        *value = initial_values[i];
                    }
                }
                self.loop_projections(&initial_values, &state, step_expr);
                for (v, bound) in state.iter().zip(bounds) {
                    if let Some(bound) = bound {
                        self.facts.insert(*v, bound);
                    }
                }
                let condition = self.call(predicate, &state)?[0];
                self.b.ins().brif(
                    condition,
                    body,
                    &[],
                    exit,
                    &state.iter().copied().map(Into::into).collect::<Vec<_>>(),
                );
                self.b.switch_to_block(body);
                let next = self.call(step, &state)?;
                self.bigint_frame(42, &e.kind, &next)?;
                self.b.ins().jump(
                    head,
                    &next.iter().copied().map(Into::into).collect::<Vec<_>>(),
                );
                self.context_facts = loop_context;
                // Invariant fields can alias the caller's SSA values. A check
                // in the body does not dominate an exit after zero iterations.
                // Only the inductive bounds below may refine the loop result.
                self.facts = loop_facts;
                self.b.switch_to_block(exit);
                let result = self
                    .b
                    .block_params(exit)
                    .iter()
                    .enumerate()
                    .map(|(i, &value)| {
                        if invariant[i] == Some(i) {
                            initial_values[i]
                        } else {
                            value
                        }
                    })
                    .collect::<Values>();
                self.bigint_frame(41, &e.kind, &result)?;
                result
            }
            Op::Branch {
                condition,
                yes,
                no,
                state,
                ..
            } => {
                let condition = self.expression(condition, params, memo)?[0];
                let state = self.expression(state, params, memo)?;
                let branch_facts = self.facts.clone();
                let branch_context = self.context_facts.clone();
                let y = self.b.create_block();
                let n = self.b.create_block();
                let exit = self.b.create_block();
                for t in types_for(&e.kind) {
                    self.b.append_block_param(exit, t);
                }
                self.b.ins().brif(condition, y, &[], n, &[]);
                self.b.switch_to_block(y);
                let out = self.call(yes, &state)?;
                self.b.ins().jump(
                    exit,
                    &out.iter().copied().map(Into::into).collect::<Vec<_>>(),
                );
                self.facts = branch_facts.clone();
                self.context_facts = branch_context.clone();
                self.b.switch_to_block(n);
                let out = self.call(no, &state)?;
                self.b.ins().jump(
                    exit,
                    &out.iter().copied().map(Into::into).collect::<Vec<_>>(),
                );
                self.facts = branch_facts;
                self.context_facts = branch_context;
                self.b.switch_to_block(exit);
                self.b.block_params(exit).to_vec()
            }
            Op::Fold { fold, body } => {
                if self.folds.contains_key(fold) {
                    return Err("duplicate active comprehension fold".into());
                }
                let kind = match e.kind {
                    ControlKind::Integer | ControlKind::SignedInteger => types::I64,
                    ControlKind::Float => types::F64,
                    _ => return Err("unsupported comprehension accumulator kind".into()),
                };
                if let Some((index, from, count, value)) = self.fixed_counts(*fold, body, params) {
                    // The accumulator starts at zero and each selected row
                    // contributes at most one, so all partial sums fit u64.
                    // Evaluate the original predicate once per index, in order.
                    let mut sum = self.int(0);
                    let local = Expr {
                        kind: ControlKind::Integer,
                        op: Op::Local(index),
                    };
                    for offset in 0..count {
                        let mut row = memo.clone();
                        row.insert(local.clone(), vec![self.int(from + offset)]);
                        let term = self.expression(value, params, &mut row)?[0];
                        let scalar = self.b.ins().iadd(sum, term);
                        sum = self.add_counts(sum, term, scalar);
                        self.facts.insert(sum, offset + 1);
                    }
                    memo.insert(e.clone(), vec![sum]);
                    return Ok(vec![sum]);
                }
                let variable = self.b.declare_var(kind);
                let zero = self.zero(kind);
                self.b.def_var(variable, zero);
                self.folds.insert(*fold, variable);
                let emitted = self.expression(body, params, &mut memo.clone());
                self.folds.remove(fold);
                emitted?;
                vec![self.b.use_var(variable)]
            }
            Op::Reduce {
                fold,
                index,
                start,
                step,
                end,
                inclusive,
                body,
                ..
            } => {
                let start = self.expression(start, params, memo)?[0];
                let step = self.expression(step, params, memo)?[0];
                let end = self.expression(end, params, memo)?[0];
                let positive = self.b.ins().icmp_imm(IntCC::NotEqual, step, 0);
                self.guard(positive, 2);
                let before_memo = memo.clone();
                let before_facts = self.facts.clone();
                let before_context = self.context_facts.clone();
                let accumulator = *self.folds.get(fold).ok_or("unbound comprehension fold")?;
                let head = self.b.create_block();
                self.b.append_block_param(head, types::I64);
                let advance = self.b.create_block();
                let exit = self.b.create_block();
                let comparison = if *inclusive {
                    IntCC::UnsignedLessThanOrEqual
                } else {
                    IntCC::UnsignedLessThan
                };
                let has_items = self.b.ins().icmp(comparison, start, end);
                self.b
                    .ins()
                    .brif(has_items, head, &[start.into()], exit, &[]);
                self.b.switch_to_block(head);
                let current = self.b.block_params(head)[0];
                let mut body_memo = before_memo.clone();
                body_memo.insert(
                    Expr {
                        kind: ControlKind::Integer,
                        op: Op::Local(*index),
                    },
                    vec![current],
                );
                self.bigint_frame(40, &ControlKind::Integer, &[])?;
                self.expression(body, params, &mut body_memo)?;
                self.bigint_frame(41, &ControlKind::Integer, &[])?;
                // Compare remaining distance before incrementing: inclusive
                // ranges ending at u64::MAX terminate without wrapping.
                let remaining = self.b.ins().isub(end, current);
                let another = self.b.ins().icmp(comparison, step, remaining);
                self.b.ins().brif(another, advance, &[], exit, &[]);
                self.b.switch_to_block(advance);
                let next = self.b.ins().iadd(current, step);
                self.b.ins().jump(head, &[next.into()]);
                self.b.switch_to_block(exit);
                let value = self.b.use_var(accumulator);
                *memo = before_memo;
                self.facts = before_facts;
                self.context_facts = before_context;
                vec![value]
            }
            Op::Accumulate { fold, value } => {
                let item = self.expression(value, params, memo)?[0];
                let variable = *self.folds.get(fold).ok_or("unbound comprehension fold")?;
                let previous = self.b.use_var(variable);
                let sum = match e.kind {
                    ControlKind::Float => self.b.ins().fadd(previous, item),
                    ControlKind::SignedInteger => {
                        self.checked_arithmetic("+", previous, item, true)
                    }
                    ControlKind::Integer => self.integer_arithmetic("+", previous, item),
                    _ => return Err("unsupported comprehension accumulator kind".into()),
                };
                self.b.def_var(variable, sum);
                vec![sum]
            }
            Op::Match {
                scrutinee, arms, ..
            } => {
                // Evaluate once, even when the first arm is a wildcard.
                self.expression(scrutinee, params, memo)?;
                // Only an exhaustive pair of unsigned literals can be
                // selected eagerly. The scrutinee and first test still run
                // once, in order. No unused arm can fail or perform effects.
                if let [(cond, a), (otherwise, b)] = arms.as_slice()
                    && matches!(otherwise.op, Op::Boolean(true))
                    && let (Op::Integer(x), Op::Integer(y)) = (&a.op, &b.op)
                    && e.kind == ControlKind::Integer
                    && !matches!(cond.op, Op::Boolean(true))
                {
                    let test = self.expression(cond, params, memo)?[0];
                    let result = match (x, y) {
                        (1, 0) => self.b.ins().uextend(types::I64, test),
                        (0, 1) => {
                            let inv = self.b.ins().bxor_imm(test, 1);
                            self.b.ins().uextend(types::I64, inv)
                        }
                        _ => {
                            let a = self.int(*x);
                            let b = self.int(*y);
                            self.b.ins().select(test, a, b)
                        }
                    };
                    self.facts.insert(result, (*x).max(*y));
                    memo.insert(e.clone(), vec![result]);
                    return Ok(vec![result]);
                }
                let before_memo = memo.clone();
                let before_facts = self.facts.clone();
                let before_context = self.context_facts.clone();
                let exit = self.b.create_block();
                let kinds = types_for(&e.kind);
                for &kind in &kinds {
                    self.b.append_block_param(exit, kind);
                }
                let mut exhaustive = false;
                for (condition, body) in arms {
                    // An irrefutable arm is the remaining path, not another
                    // runtime boolean test or an unmatched-call failure.
                    if matches!(condition.op, Op::Boolean(true)) {
                        let out = self.expression(body, params, memo)?;
                        self.b.ins().jump(
                            exit,
                            &out.iter().copied().map(Into::into).collect::<Vec<_>>(),
                        );
                        exhaustive = true;
                        break;
                    }
                    let condition = self.expression(condition, params, memo)?[0];
                    let matched = self.b.create_block();
                    let next = self.b.create_block();
                    self.b.ins().brif(condition, matched, &[], next, &[]);
                    self.b.switch_to_block(matched);
                    let out = self.expression(body, params, memo)?;
                    self.b.ins().jump(
                        exit,
                        &out.iter().copied().map(Into::into).collect::<Vec<_>>(),
                    );
                    self.b.switch_to_block(next);
                    *memo = before_memo.clone();
                    self.facts = before_facts.clone();
                    self.context_facts = before_context.clone();
                }
                if !exhaustive {
                    // Partial pattern functions retain checked-call failure.
                    let no_match = self.b.ins().iconst(types::I8, 0);
                    self.guard(no_match, 10);
                    let empty = kinds
                        .into_iter()
                        .map(|kind| self.zero(kind))
                        .collect::<Vec<_>>();
                    self.b
                        .ins()
                        .jump(exit, &empty.into_iter().map(Into::into).collect::<Vec<_>>());
                }
                self.b.switch_to_block(exit);
                *memo = before_memo;
                self.facts = before_facts;
                self.context_facts = before_context;
                self.b.block_params(exit).to_vec()
            }
            Op::Parallel {
                start,
                end,
                grain,
                function,
                arguments,
                reductions,
                ..
            } => {
                let first = self.expression(start, params, memo)?[0];
                let last = self.expression(end, params, memo)?[0];
                let grain = self.expression(grain, params, memo)?[0];
                let args = self.expression(arguments, params, memo)?;
                let argptr = self.slot(args.len() * 8);
                for (i, v) in args.iter().enumerate() {
                    self.b
                        .ins()
                        .store(MemFlags::new(), *v, argptr, (i * 8) as i32);
                }
                let arglen = self.int(args.len() as u64);
                let function = self
                    .module
                    .declare_func_in_func(self.callbacks[function], self.b.func);
                let function = self.b.ins().func_addr(types::I64, function);
                let codes = super::runtime::reducer_codes(&e.kind, reductions)?;
                let table = self.table(format!("mech_control_reducers_{codes:?}"), codes)?;
                let len = self.int(reductions.len() as u64);
                let out = self.slot(reductions.len() * 8);
                let reduce = self.module.declare_func_in_func(self.reduce, self.b.func);
                let call = self.b.ins().call(
                    reduce,
                    &[
                        first, last, grain, argptr, arglen, function, table, len, out,
                    ],
                );
                let status = self.b.inst_results(call)[0];
                let valid = self.b.ins().icmp_imm(IntCC::Equal, status, 0);
                self.guard(valid, 5);
                (0..reductions.len())
                    .map(|i| {
                        self.b
                            .ins()
                            .load(types::I64, MemFlags::new(), out, (i * 8) as i32)
                    })
                    .collect()
            }
            Op::Write { text, .. } => {
                let data = self.literal_table(text.as_bytes().to_vec())?;
                let len = self.int(text.len() as u64);
                let f = self
                    .module
                    .declare_func_in_func(self.write.ok_or("missing writer import")?, self.b.func);
                let call = self.b.ins().call(f, &[data, len]);
                let status = self.b.inst_results(call)[0];
                let valid = self.b.ins().icmp_imm(IntCC::Equal, status, 0);
                self.guard(valid, 6);
                vec![self.int(0)]
            }
            Op::Scan {
                count,
                state,
                function,
                width,
                separator,
                buffer,
                ..
            } => {
                let count = self.expression(count, params, memo)?[0];
                let values = self.expression(state, params, memo)?;
                let stateptr = self.slot(values.len() * 8);
                for (i, value) in values.iter().enumerate() {
                    let encoded = self.encoded_scalar(*value);
                    self.b
                        .ins()
                        .store(MemFlags::new(), encoded, stateptr, (i * 8) as i32);
                }
                let fields = self.int(values.len() as u64);
                let f = self
                    .module
                    .declare_func_in_func(self.scan_callbacks[function], self.b.func);
                let callback = self.b.ins().func_addr(types::I64, f);
                let width = self.expression(width, params, memo)?[0];
                let sep = self.literal_table(separator.as_bytes().to_vec())?;
                let seplen = self.int(separator.len() as u64);
                let stride = if std::env::var("MECH_CONTROL_SCAN_BLOCKS").as_deref() != Ok("0")
                    && std::env::var("MECH_CONTROL_SCAN_PIPELINE").unwrap_or_else(|_| "auto".into())
                        == "auto"
                {
                    super::scan_stride::plan(self.program, function, buffer)
                } else {
                    None
                };
                let buffer = self.expression(buffer, params, memo)?[0];
                let out = self.slot(values.len() * 8);
                let period = (std::env::var("MECH_CONTROL_SCAN_CACHE").as_deref() != Ok("0"))
                    .then(|| scan_period(&self.program.functions[function]))
                    .flatten();
                let mut arguments = vec![
                    count, stateptr, fields, callback, width, sep, seplen, buffer, out,
                ];
                let import = if let Some(period) = period {
                    arguments.push(self.int(period));
                    self.periodic_scan.ok_or("missing periodic scan import")?
                } else if let Some(coefficients) = stride {
                    for n in coefficients {
                        arguments.push(self.int(n));
                    }
                    self.block_scan.ok_or("missing block scan import")?
                } else if let Some(&(producer, mapper)) = self.pipeline_callbacks.get(function) {
                    for id in [producer, mapper] {
                        let f = self.module.declare_func_in_func(id, self.b.func);
                        arguments.push(self.b.ins().func_addr(types::I64, f));
                    }
                    self.pipeline_scan.ok_or("missing pipeline scan import")?
                } else {
                    self.scan.ok_or("missing scan import")?
                };
                let scan = self.module.declare_func_in_func(import, self.b.func);
                let call = self.b.ins().call(scan, &arguments);
                let status = self.b.inst_results(call)[0];
                let valid = self.b.ins().icmp_imm(IntCC::Equal, status, 0);
                self.guard(valid, 6);
                types_for(&state.kind)
                    .iter()
                    .enumerate()
                    .map(|(i, kind)| {
                        let v = self
                            .b
                            .ins()
                            .load(types::I64, MemFlags::new(), out, (i * 8) as i32);
                        self.decoded_scalar(v, *kind)
                    })
                    .collect()
            }
            Op::Primitive(name, args) => {
                let mut v = Vec::new();
                for arg in args {
                    v.push(self.expression(arg, params, memo)?);
                }
                let x = v.first().and_then(|v| v.first()).copied();
                if args
                    .first()
                    .is_some_and(|arg| arg.kind == ControlKind::SignedInteger)
                {
                    let a = x.ok_or("signed operand required")?;
                    let value = match name.as_str() {
                        // The checked conversion proves a nonnegative addend.
                        // Signed overflow is then equivalent to reversing the
                        // expected ordering of the wrapped result and the LHS.
                        "+" | "-"
                            if v.len() == 2
                                && matches!(&args[1].op,Op::Convert(inner) if inner.kind==ControlKind::Integer) =>
                        {
                            let addition = name == "+";
                            let result = if addition {
                                self.b.ins().iadd(a, v[1][0])
                            } else {
                                self.b.ins().isub(a, v[1][0])
                            };
                            let cc = if addition {
                                IntCC::SignedGreaterThanOrEqual
                            } else {
                                IntCC::SignedLessThanOrEqual
                            };
                            let valid = self.b.ins().icmp(cc, result, a);
                            self.guard(valid, 2);
                            result
                        }
                        "+" | "*" => self.checked_arithmetic(name, a, v[1][0], true),
                        "-" if v.len() == 1 => {
                            let zero = self.b.ins().iconst(types::I64, 0);
                            self.checked_arithmetic("-", zero, a, true)
                        }
                        "-" => self.checked_arithmetic("-", a, v[1][0], true),
                        "/" | "number/mod" | "%" => {
                            let d = v[1][0];
                            let nonzero = self.b.ins().icmp_imm(IntCC::NotEqual, d, 0);
                            let minimum = self.b.ins().icmp_imm(IntCC::Equal, a, i64::MIN);
                            let negative_one = self.b.ins().icmp_imm(IntCC::Equal, d, -1);
                            let overflow = self.b.ins().band(minimum, negative_one);
                            let safe = self.b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                            let valid = self.b.ins().band(nonzero, safe);
                            self.guard(valid, 2);
                            // Keep the unreachable continuation nontrapping as
                            // well when a constant invalid arm is optimized.
                            let one = self.b.ins().iconst(types::I64, 1);
                            let divisor = self.b.ins().select(valid, d, one);
                            if name == "/" {
                                self.b.ins().sdiv(a, divisor)
                            } else {
                                self.b.ins().srem(a, divisor)
                            }
                        }
                        "==" | "!=" | "<" | "<=" | ">" | ">=" => {
                            let cc = match name.as_str() {
                                "==" => IntCC::Equal,
                                "!=" => IntCC::NotEqual,
                                "<" => IntCC::SignedLessThan,
                                "<=" => IntCC::SignedLessThanOrEqual,
                                ">" => IntCC::SignedGreaterThan,
                                _ => IntCC::SignedGreaterThanOrEqual,
                            };
                            self.b.ins().icmp(cc, a, v[1][0])
                        }
                        "number/max" => {
                            let b = v[1][0];
                            let greater = self.b.ins().icmp(IntCC::SignedGreaterThan, a, b);
                            self.b.ins().select(greater, a, b)
                        }
                        "number/bounded" => {
                            let lower =
                                self.b
                                    .ins()
                                    .icmp(IntCC::SignedGreaterThanOrEqual, a, v[1][0]);
                            let upper = self.b.ins().icmp(IntCC::SignedLessThanOrEqual, a, v[2][0]);
                            let valid = self.b.ins().band(lower, upper);
                            self.guard(valid, 4);
                            a
                        }
                        "number/to-f64" => self.b.ins().fcvt_from_sint(types::F64, a),
                        _ => return Err(format!("unsupported signed control operation {name}")),
                    };
                    memo.insert(e.clone(), vec![value]);
                    return Ok(vec![value]);
                }
                if args.first().is_some_and(|e| e.kind == ControlKind::Float) {
                    let a = x.unwrap();
                    let b = v.get(1).map_or(a, |values| values[0]);
                    let comparison = match name.as_str() {
                        "<" => Some(FloatCC::LessThan),
                        "<=" => Some(FloatCC::LessThanOrEqual),
                        ">" => Some(FloatCC::GreaterThan),
                        ">=" => Some(FloatCC::GreaterThanOrEqual),
                        _ => None,
                    };
                    if let Some(value) =
                        comparison.and_then(|cc| self.exact_division_compare(cc, a, b))
                    {
                        memo.insert(e.clone(), vec![value]);
                        return Ok(vec![value]);
                    }
                    let value = match name.as_str() {
                        "+" => self.b.ins().fadd(a, b),
                        "-" if v.len() == 1 => self.b.ins().fneg(a),
                        "-" => self.b.ins().fsub(a, b),
                        "*" => self.b.ins().fmul(a, b),
                        "/" => self.b.ins().fdiv(a, b),
                        "==" => self.b.ins().fcmp(FloatCC::Equal, a, b),
                        "!=" => self.b.ins().fcmp(FloatCC::NotEqual, a, b),
                        "<" => self.b.ins().fcmp(FloatCC::LessThan, a, b),
                        "<=" => self.b.ins().fcmp(FloatCC::LessThanOrEqual, a, b),
                        ">" => self.b.ins().fcmp(FloatCC::GreaterThan, a, b),
                        ">=" => self.b.ins().fcmp(FloatCC::GreaterThanOrEqual, a, b),
                        _ => return Err("floating control operation".into()),
                    };
                    if name == "/" && self.exact_float_compare {
                        if let Some((&integer, &bits)) =
                            self.uint_floats.get(&a).zip(self.float_constants.get(&b))
                        {
                            let divisor = f64::from_bits(bits);
                            if divisor.is_finite() && divisor > 0.0 {
                                self.uint_divisions.insert(value, (integer, divisor));
                            }
                        }
                    }
                    let comparison = match name.as_str() {
                        "==" => Some(FloatCC::Equal),
                        "!=" => Some(FloatCC::NotEqual),
                        "<" => Some(FloatCC::LessThan),
                        "<=" => Some(FloatCC::LessThanOrEqual),
                        ">" => Some(FloatCC::GreaterThan),
                        ">=" => Some(FloatCC::GreaterThanOrEqual),
                        _ => None,
                    };
                    if let Some(cc) = comparison {
                        self.float_conditions.insert(value, (cc, a, b));
                    }
                    memo.insert(e.clone(), vec![value]);
                    return Ok(vec![value]);
                }
                match name.as_str() {
                    "number/shift-left" => {
                        let valid = self.b.ins().icmp_imm(IntCC::UnsignedLessThan, v[1][0], 64);
                        self.guard(valid, 2);
                        vec![self.b.ins().ishl(x.unwrap(), v[1][0])]
                    }
                    "number/to-f64" => {
                        let integer = x.unwrap();
                        let mut value = integer;
                        if self.narrow_uint
                            && self
                                .facts
                                .get(&value)
                                .is_some_and(|&max| max <= u32::MAX as u64)
                        {
                            value = self.b.ins().ireduce(types::I32, value);
                        }
                        let value = self.b.ins().fcvt_from_uint(types::F64, value);
                        if self.exact_float_compare
                            && self
                                .facts
                                .get(&integer)
                                .is_some_and(|&maximum| maximum <= (1 << 53))
                        {
                            self.uint_floats.insert(value, integer);
                        }
                        vec![value]
                    }
                    "sequence/length" => vec![v[0][1]],
                    "sequence/get"
                        if matches!(args[0].kind, ControlKind::ReadBytes | ControlKind::Floats) =>
                    {
                        let index = v[1][0];
                        let lower_proved = self.constants.get(&index).is_some_and(|n| *n > 0)
                            || positive(
                                &args[1],
                                &params
                                    .iter()
                                    .map(|v| self.facts.get(v).copied())
                                    .collect::<Vec<_>>(),
                                self.program,
                            );
                        // A length's upper bound is insufficient here: only an
                        // exact length can establish that every index fits.
                        let upper_proved = self
                            .facts
                            .get(&index)
                            .zip(self.constants.get(&v[0][1]))
                            .is_some_and(|(&maximum, &length)| maximum <= length);
                        let mut valid = None;
                        if !lower_proved {
                            valid = Some(self.b.ins().icmp_imm(
                                IntCC::UnsignedGreaterThanOrEqual,
                                index,
                                1,
                            ));
                        }
                        if !upper_proved {
                            let upper =
                                self.b
                                    .ins()
                                    .icmp(IntCC::UnsignedLessThanOrEqual, index, v[0][1]);
                            valid = Some(if let Some(lower) = valid {
                                self.b.ins().band(lower, upper)
                            } else {
                                upper
                            });
                        }
                        if let Some(valid) = valid {
                            self.guard(valid, 4);
                        }
                        let mut offset = self.b.ins().iadd_imm(index, -1);
                        if args[0].kind == ControlKind::Floats {
                            offset = self.b.ins().ishl_imm(offset, 3);
                        }
                        let address = self.b.ins().iadd(v[0][0], offset);
                        if args[0].kind == ControlKind::Floats {
                            if let Some(bits) = self
                                .constants
                                .get(&index)
                                .and_then(|i| i.checked_sub(1))
                                .and_then(|i| usize::try_from(i).ok())
                                .and_then(|i| {
                                    self.float_tables
                                        .get(&v[0][0])
                                        .and_then(|table| table.get(i))
                                })
                                .copied()
                            {
                                let value = self.b.ins().f64const(Ieee64::with_bits(bits));
                                self.float_constants.insert(value, bits);
                                vec![value]
                            } else {
                                let value =
                                    self.b.ins().load(types::F64, MemFlags::new(), address, 0);
                                if let Some(bits) = self.float_tables.get(&v[0][0]) {
                                    self.indexed_float_tables
                                        .insert(value, (index, bits.clone()));
                                }
                                vec![value]
                            }
                        } else {
                            let byte = self.b.ins().load(types::I8, MemFlags::new(), address, 0);
                            vec![self.b.ins().uextend(types::I64, byte)]
                        }
                    }
                    "io/argument-u64" => {
                        let Op::Integer(index) = args[0].op else {
                            return Err("argument index".into());
                        };
                        vec![self.b.ins().load(
                            types::I64,
                            MemFlags::new(),
                            self.arguments,
                            ((index - 1) * 8) as i32,
                        )]
                    }
                    "sequence/iota-bytes" | "sequence/zero-bytes" => {
                        let ControlKind::Bytes(n) = e.kind else {
                            return Err("byte constructor".into());
                        };
                        (0..n.div_ceil(16))
                            .map(|block| {
                                self.vector(std::array::from_fn(|i| {
                                    if name == "sequence/iota-bytes" && block * 16 + i < n {
                                        (block * 16 + i) as u8
                                    } else {
                                        0
                                    }
                                }))
                            })
                            .collect()
                    }
                    "+" => {
                        let a = x.unwrap();
                        let b = v[1][0];
                        // Preserve every source-node overflow check before a
                        // count-packing optimization changes its value tree.
                        let checked = self.integer_arithmetic("+", a, b);
                        let result = self.add_counts(a, b, checked);
                        if self.constants.get(&b) == Some(&1) {
                            self.plus_one.insert(result, a);
                        }
                        vec![result]
                    }
                    "-" if v.len() == 1 => {
                        return Err("unsigned negation is unsupported".into());
                    }
                    "-" => vec![self.checked_arithmetic("-", x.unwrap(), v[1][0], false)],
                    "*" => vec![self.integer_arithmetic("*", x.unwrap(), v[1][0])],
                    "/" | "number/mod" | "%" => {
                        let a = x.unwrap();
                        let d = v[1][0];
                        if let Some(&n) = self.constants.get(&d) {
                            if n == 0 {
                                // Emitting a lazy arm must not evaluate it.
                                // Fail only when execution reaches this arm,
                                // and keep its unreachable continuation typed.
                                let valid = self.b.ins().iconst(types::I8, 0);
                                self.guard(valid, 2);
                                vec![self.int(0)]
                            } else if n.is_power_of_two() {
                                vec![if name == "/" {
                                    self.b.ins().ushr_imm(a, n.trailing_zeros() as i64)
                                } else {
                                    self.b.ins().band_imm(a, (n - 1) as i64)
                                }]
                            } else {
                                vec![self.divide(name, a, d)]
                            }
                        } else {
                            let valid = self.b.ins().icmp_imm(IntCC::NotEqual, d, 0);
                            self.guard(valid, 2);
                            vec![self.divide(name, a, d)]
                        }
                    }
                    "==" | "!=" | "<" | "<=" | ">" | ">=" => {
                        let cc = match name.as_str() {
                            "==" => IntCC::Equal,
                            "!=" => IntCC::NotEqual,
                            "<" => IntCC::UnsignedLessThan,
                            "<=" => IntCC::UnsignedLessThanOrEqual,
                            ">" => IntCC::UnsignedGreaterThan,
                            _ => IntCC::UnsignedGreaterThanOrEqual,
                        };
                        let a = x.unwrap();
                        let result = if matches!(cc, IntCC::Equal | IntCC::NotEqual)
                            && self.constants.get(&v[1][0]) == Some(&0)
                            && self
                                .facts
                                .get(&a)
                                .is_some_and(|&max| max <= u32::MAX as u64)
                            && self.b.func.dfg.value_type(a) == types::I64
                        {
                            // All discarded bits are known zero.
                            let low = self.b.ins().ireduce(types::I32, a);
                            self.b.ins().icmp_imm(cc, low, 0)
                        } else {
                            self.b.ins().icmp(cc, a, v[1][0])
                        };
                        if cc == IntCC::NotEqual
                            && self.constants.get(&v[1][0]) == Some(&0)
                            && self.b.func.dfg.value_type(a) == types::I64
                        {
                            self.nonzero.insert(result, a);
                        }
                        vec![result]
                    }
                    "&&" => vec![self.b.ins().band(x.unwrap(), v[1][0])],
                    "||" => {
                        let (a, b) = (x.unwrap(), v[1][0]);
                        if let (Some(&x), Some(&y)) = (self.nonzero.get(&a), self.nonzero.get(&b)) {
                            // (x != 0) || (y != 0) iff (x | y) != 0. Both
                            // operands have already been evaluated in order.
                            let union = self.b.ins().bor(x, y);
                            let cond = self.b.ins().icmp_imm(IntCC::NotEqual, union, 0);
                            self.nonzero.insert(cond, union);
                            vec![cond]
                        } else {
                            vec![self.b.ins().bor(a, b)]
                        }
                    }
                    "number/max" => {
                        let a = x.unwrap();
                        let b = v[1][0];
                        let greater = self.b.ins().icmp(IntCC::UnsignedGreaterThan, a, b);
                        vec![self.b.ins().select(greater, a, b)]
                    }
                    "control/select" => {
                        let count = v[1].len() == 1
                            && self.constants.get(&v[1][0]) == Some(&1)
                            && self.constants.get(&v[2][0]) == Some(&0);
                        let values: Values = if count {
                            vec![self.b.ins().uextend(types::I64, x.unwrap())]
                        } else {
                            v[1].iter()
                                .zip(&v[2])
                                .map(|(a, b)| self.b.ins().select(x.unwrap(), *a, *b))
                                .collect()
                        };
                        if count {
                            if let Some(&(comparison, left, right)) =
                                self.float_conditions.get(&x.unwrap())
                            {
                                self.count_sums.insert(
                                    values[0],
                                    CountSum {
                                        terms: vec![FloatCount {
                                            comparison,
                                            left,
                                            right,
                                            scalar: values[0],
                                        }],
                                        integers: vec![],
                                        other: vec![],
                                    },
                                );
                            } else if let Some(&(comparison, left, right)) =
                                self.integer_conditions.get(&x.unwrap())
                            {
                                self.count_sums.insert(
                                    values[0],
                                    CountSum {
                                        terms: vec![],
                                        integers: vec![IntegerCount {
                                            comparison,
                                            left,
                                            right,
                                            scalar: values[0],
                                        }],
                                        other: vec![],
                                    },
                                );
                            }
                        }
                        values
                    }
                    "number/bounded" => {
                        let a = x.unwrap();
                        let low = self
                            .b
                            .ins()
                            .icmp(IntCC::UnsignedGreaterThanOrEqual, a, v[1][0]);
                        let high = self
                            .b
                            .ins()
                            .icmp(IntCC::UnsignedLessThanOrEqual, a, v[2][0]);
                        let valid = self.b.ins().band(low, high);
                        self.guard(valid, 1);
                        vec![a]
                    }
                    "number/factorial" => {
                        let n = x.unwrap();
                        let valid = self.b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, n, 20);
                        self.guard(valid, 3);
                        let head = self.b.create_block();
                        let body = self.b.create_block();
                        let done = self.b.create_block();
                        self.b.append_block_param(head, types::I64);
                        self.b.append_block_param(head, types::I64);
                        self.b.append_block_param(done, types::I64);
                        let one = self.int(1);
                        self.b.ins().jump(head, &[one.into(), one.into()]);
                        self.b.switch_to_block(head);
                        let i = self.b.block_params(head)[0];
                        let product = self.b.block_params(head)[1];
                        let more = self.b.ins().icmp(IntCC::UnsignedLessThanOrEqual, i, n);
                        self.b.ins().brif(more, body, &[], done, &[product.into()]);
                        self.b.switch_to_block(body);
                        let product = self.b.ins().imul(product, i);
                        let next = self.b.ins().iadd_imm(i, 1);
                        self.b.ins().jump(head, &[next.into(), product.into()]);
                        self.b.switch_to_block(done);
                        vec![self.b.block_params(done)[0]]
                    }
                    "sequence/get"
                    | "sequence/set"
                    | "sequence/reverse-prefix"
                    | "sequence/rotate-prefix" => self.bytes(name, args, &v, params)?,
                    _ => return Err(format!("unlowered native primitive {name}")),
                }
            }
        };
        let domains = abstract_bounds(
            e,
            &params
                .iter()
                .map(|v| self.facts.get(v).copied())
                .collect::<Vec<_>>(),
            self.program,
        );
        for (v, bound) in out.iter().zip(domains) {
            if let Some(bound) = bound {
                self.facts.insert(*v, bound);
            }
        }
        if !matches!(e.op, Op::Accumulate { .. }) {
            memo.insert(e.clone(), out.clone());
        }
        Ok(out)
    }
    fn bytes(
        &mut self,
        name: &str,
        args: &[Expr],
        v: &[Values],
        params: &[Value],
    ) -> Result<Values, String> {
        let ControlKind::Bytes(n) = args[0].kind else {
            return Err("byte operand".into());
        };
        let index = v[1][0];
        let upper = self
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, index, n as i64);
        let valid = if name == "sequence/get" || name == "sequence/set" {
            let lower = self
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, index, 1);
            self.b.ins().band(lower, upper)
        } else {
            upper
        };
        let proved = if name == "sequence/get" || name == "sequence/set" {
            self.facts.get(&index).is_some_and(|&max| max <= n as u64)
                && positive(
                    &args[1],
                    &params
                        .iter()
                        .map(|v| self.facts.get(v).copied())
                        .collect::<Vec<_>>(),
                    self.program,
                )
        } else {
            self.facts.get(&index).is_some_and(|&max| max <= n as u64)
        };
        if !proved {
            self.guard(valid, 4);
        }
        if name == "sequence/set" {
            let valid = self
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, v[2][0], 255);
            if !self.facts.get(&v[2][0]).is_some_and(|&max| max <= 255) {
                self.guard(valid, 4);
            }
        }
        if name == "sequence/get" {
            if let Op::Integer(i) = args[1].op {
                if i == 0 || i > n as u64 {
                    // The failing bounds guard above dominates this unreachable
                    // continuation. Avoid indexing the compiler's vector list;
                    // a lazy source branch can still leave this read untaken.
                    return Ok(vec![self.int(0)]);
                }
                let lane = ((i - 1) % 16) as u8;
                let vector = v[0][(i as usize - 1) / 16];
                let byte = if i == 1
                    && let Some(&(data, indices, k)) = self.reversed_heads.get(&vector)
                {
                    // If q = reverse_prefix(p, x+1) and x = t[k], then
                    // q[0] = p[x] = swizzle(p,t)[k]. The original length
                    // guard proves x is in range. The full reversal and the
                    // projection are now independent operations.
                    let projected = self.b.ins().swizzle(data, indices);
                    self.b.ins().extractlane(projected, k)
                } else {
                    self.b.ins().extractlane(vector, lane)
                };
                let value = self.b.ins().uextend(types::I64, byte);
                self.byte_lanes.insert(value, (vector, lane));
                return Ok(vec![value]);
            }
            if !self.simd || self.stack_index {
                let temp = self.slot(n.div_ceil(16) * 16);
                for (i, vector) in v[0].iter().enumerate() {
                    self.b
                        .ins()
                        .store(MemFlags::new(), *vector, temp, (i * 16) as i32);
                }
                let offset = self.b.ins().iadd_imm(index, -1);
                let address = self.b.ins().iadd(temp, offset);
                let byte = self.b.ins().load(types::I8, MemFlags::new(), address, 0);
                return Ok(vec![self.b.ins().uextend(types::I64, byte)]);
            }
            let offset = self.b.ins().iadd_imm(index, -1);
            let byte = self.b.ins().ireduce(types::I8, offset);
            let mask = self.b.ins().splat(types::I8X16, byte);
            let mut selected = self.b.ins().swizzle(v[0][0], mask);
            for (chunk, vector) in v[0].iter().enumerate().skip(1) {
                let byte = self.b.ins().iadd_imm(byte, -((chunk * 16) as i64));
                let mask = self.b.ins().splat(types::I8X16, byte);
                let candidate = self.b.ins().swizzle(*vector, mask);
                selected = self.b.ins().bor(selected, candidate);
            }
            let byte = self.b.ins().extractlane(selected, 0);
            return Ok(vec![self.b.ins().uextend(types::I64, byte)]);
        }
        if name == "sequence/set" && self.simd {
            let offset = self.b.ins().iadd_imm(index, -1);
            let byte = self.b.ins().ireduce(types::I8, offset);
            let indices = self.b.ins().splat(types::I8X16, byte);
            let data = self.b.ins().ireduce(types::I8, v[2][0]);
            let data = self.b.ins().splat(types::I8X16, data);
            return Ok(v[0]
                .iter()
                .enumerate()
                .map(|(chunk, vector)| {
                    let lanes = self.vector(std::array::from_fn(|i| (chunk * 16 + i) as u8));
                    let mask = self.b.ins().icmp(IntCC::Equal, indices, lanes);
                    self.b.ins().bitselect(mask, data, *vector)
                })
                .collect());
        }
        if self.simd && n <= 16 && name != "sequence/set" {
            // Exhaustively precompute each legal byte permutation; only shape and
            // operation semantics determine this immutable shuffle table.
            let rotate = name == "sequence/rotate-prefix";
            if let Op::Integer(length) = args[1].op
                && length <= n as u64
                && let Some(shift) = if rotate {
                    match args[2].op {
                        Op::Integer(shift) => Some(shift),
                        _ => None,
                    }
                } else {
                    Some(0)
                }
            {
                let length = length as usize;
                let shift = if rotate && length > 0 {
                    shift % length as u64
                } else {
                    0
                };
                let mask = self.vector(std::array::from_fn(|i| {
                    if i >= length {
                        i as u8
                    } else if rotate {
                        ((i + shift as usize) % length) as u8
                    } else {
                        (length - 1 - i) as u8
                    }
                }));
                return Ok(vec![self.b.ins().swizzle(v[0][0], mask)]);
            }
            let one = rotate && matches!(args[2].op, Op::Integer(1));
            let rows = if one || !rotate { 1 } else { 16 };
            let shift = if rows == 1 {
                self.int(0)
            } else {
                let length_nonzero = self.b.ins().icmp_imm(IntCC::NotEqual, index, 0);
                let one_value = self.int(1);
                let safe = self.b.ins().select(length_nonzero, index, one_value);
                self.b.ins().urem(v[2][0], safe)
            };
            let mut data = Vec::new();
            for length in 0..=n {
                for shift in 0..rows {
                    for i in 0..16 {
                        data.push(if i >= length {
                            i as u8
                        } else if rotate {
                            ((i + if one { 1 } else { shift }) % length) as u8
                        } else {
                            (length - 1 - i) as u8
                        });
                    }
                }
            }
            let key = format!(
                "mech_control_{}_{}_{}",
                if rotate { "rotate" } else { "reverse" },
                n,
                rows
            );
            let mut table = self.table(key, data)?;
            // For a checked x+1 length, bias the single-row table base by
            // one vector and use x directly as the scaled index.
            let index = if rows == 1
                && let Some(&x) = self.plus_one.get(&index)
            {
                table = self.b.ins().iadd_imm(table, 16);
                x
            } else {
                index
            };
            let offset = if rows == 1 {
                self.b.ins().ishl_imm(index, 4)
            } else {
                let row = self.b.ins().ishl_imm(index, 4);
                let row = self.b.ins().iadd(row, shift);
                self.b.ins().ishl_imm(row, 4)
            };
            let address = self.b.ins().iadd(table, offset);
            let mask = self.b.ins().load(types::I8X16, MemFlags::new(), address, 0);
            let result = self.b.ins().swizzle(v[0][0], mask);
            if !rotate
                && let Some(&x) = self.plus_one.get(&v[1][0])
                && let Some(&(indices, lane)) = self.byte_lanes.get(&x)
            {
                self.reversed_heads.insert(result, (v[0][0], indices, lane));
            }
            return Ok(vec![result]);
        }
        let source = self.slot(n.div_ceil(16) * 16);
        let out = self.slot(n.div_ceil(16) * 16);
        for (i, vector) in v[0].iter().enumerate() {
            self.b
                .ins()
                .store(MemFlags::new(), *vector, source, (i * 16) as i32);
            self.b
                .ins()
                .store(MemFlags::new(), *vector, out, (i * 16) as i32);
        }
        if name == "sequence/set" {
            let offset = self.b.ins().iadd_imm(index, -1);
            let address = self.b.ins().iadd(out, offset);
            let byte = self.b.ins().ireduce(types::I8, v[2][0]);
            self.b.ins().store(MemFlags::new(), byte, address, 0);
        } else {
            let head = self.b.create_block();
            let body = self.b.create_block();
            let exit = self.b.create_block();
            self.b.append_block_param(head, types::I64);
            let zero = self.int(0);
            self.b.ins().jump(head, &[zero.into()]);
            self.b.switch_to_block(head);
            let i = self.b.block_params(head)[0];
            let more = self.b.ins().icmp(IntCC::UnsignedLessThan, i, index);
            self.b.ins().brif(more, body, &[], exit, &[]);
            self.b.switch_to_block(body);
            let from = if name == "sequence/reverse-prefix" {
                let last = self.b.ins().iadd_imm(index, -1);
                self.b.ins().isub(last, i)
            } else {
                let shift = self.b.ins().urem(v[2][0], index);
                let shifted = self.b.ins().iadd(i, shift);
                self.b.ins().urem(shifted, index)
            };
            let from = self.b.ins().iadd(source, from);
            let byte = self.b.ins().load(types::I8, MemFlags::new(), from, 0);
            let dest = self.b.ins().iadd(out, i);
            self.b.ins().store(MemFlags::new(), byte, dest, 0);
            let next = self.b.ins().iadd_imm(i, 1);
            self.b.ins().jump(head, &[next.into()]);
            self.b.switch_to_block(exit);
        }
        Ok((0..n.div_ceil(16))
            .map(|i| {
                self.b
                    .ins()
                    .load(types::I8X16, MemFlags::new(), out, (i * 16) as i32)
            })
            .collect())
    }
}
fn flatten_parameters(e: &mut Expr, inputs: &[ControlKind]) {
    match &mut e.op {
        Op::Parameter(i) => {
            *i = inputs[..*i].iter().map(|k| types_for(k).len()).sum();
        }
        Op::Tuple(a)
        | Op::Call(_, a)
        | Op::Primitive(_, a)
        | Op::Invoke { arguments: a, .. }
        | Op::Heap { arguments: a, .. }
        | Op::Print { values: a, .. } => {
            for e in a {
                flatten_parameters(e, inputs)
            }
        }
        Op::Sequence { effects, output } => {
            for e in effects {
                flatten_parameters(e, inputs);
            }
            flatten_parameters(output, inputs);
        }
        Op::Arena {
            capacity,
            arguments,
            ..
        } => {
            if let Some(e) = capacity {
                flatten_parameters(e, inputs);
            }
            flatten_parameters(arguments, inputs);
        }
        Op::Match {
            scrutinee, arms, ..
        } => {
            flatten_parameters(scrutinee, inputs);
            for (condition, body) in arms {
                flatten_parameters(condition, inputs);
                flatten_parameters(body, inputs);
            }
        }
        Op::Reduce {
            start,
            step,
            end,
            body,
            ..
        } => {
            for e in [start, step, end, body] {
                flatten_parameters(e, inputs);
            }
        }
        Op::Field(e, _)
        | Op::Convert(e)
        | Op::Fold { body: e, .. }
        | Op::Accumulate { value: e, .. } => flatten_parameters(e, inputs),
        Op::Loop { initial, .. } => flatten_parameters(initial, inputs),
        Op::Branch {
            condition, state, ..
        } => {
            flatten_parameters(condition, inputs);
            flatten_parameters(state, inputs)
        }
        Op::Parallel {
            start,
            end,
            grain,
            arguments,
            ..
        } => {
            for e in [start, end, grain, arguments] {
                flatten_parameters(e, inputs)
            }
        }
        _ => {}
    }
}
fn parallel_names(e: &Expr, out: &mut Vec<String>) {
    match &e.op {
        Op::Parallel {
            function,
            start,
            end,
            grain,
            arguments,
            ..
        } => {
            if !out.contains(function) {
                out.push(function.clone());
            }
            for e in [start, end, grain, arguments] {
                parallel_names(e, out)
            }
        }
        Op::Tuple(a)
        | Op::Call(_, a)
        | Op::Primitive(_, a)
        | Op::Invoke { arguments: a, .. }
        | Op::Heap { arguments: a, .. }
        | Op::Print { values: a, .. } => {
            for e in a {
                parallel_names(e, out)
            }
        }
        Op::Sequence { effects, output } => {
            for e in effects {
                parallel_names(e, out);
            }
            parallel_names(output, out);
        }
        Op::Arena {
            capacity,
            arguments,
            ..
        } => {
            if let Some(e) = capacity {
                parallel_names(e, out);
            }
            parallel_names(arguments, out);
        }
        Op::Match {
            scrutinee, arms, ..
        } => {
            parallel_names(scrutinee, out);
            for (condition, body) in arms {
                parallel_names(condition, out);
                parallel_names(body, out);
            }
        }
        Op::Reduce {
            start,
            step,
            end,
            body,
            ..
        } => {
            for e in [start, step, end, body] {
                parallel_names(e, out);
            }
        }
        Op::Field(e, _)
        | Op::Convert(e)
        | Op::Fold { body: e, .. }
        | Op::Accumulate { value: e, .. } => parallel_names(e, out),
        _ => {}
    }
}
fn scan_names(e: &Expr, out: &mut Vec<String>) {
    match &e.op {
        Op::Scan {
            function,
            count,
            state,
            width,
            buffer,
            ..
        } => {
            if !out.contains(function) {
                out.push(function.clone());
            }
            for e in [count, state, width, buffer] {
                scan_names(e, out);
            }
        }
        Op::Tuple(a)
        | Op::Call(_, a)
        | Op::Primitive(_, a)
        | Op::Invoke { arguments: a, .. }
        | Op::Heap { arguments: a, .. }
        | Op::Print { values: a, .. } => {
            for e in a {
                scan_names(e, out);
            }
        }
        Op::Sequence { effects, output } => {
            for e in effects {
                scan_names(e, out);
            }
            scan_names(output, out);
        }
        Op::Arena {
            capacity,
            arguments,
            ..
        } => {
            if let Some(e) = capacity {
                scan_names(e, out);
            }
            scan_names(arguments, out);
        }
        Op::Match {
            scrutinee, arms, ..
        } => {
            scan_names(scrutinee, out);
            for (condition, body) in arms {
                scan_names(condition, out);
                scan_names(body, out);
            }
        }
        Op::Reduce {
            start,
            step,
            end,
            body,
            ..
        } => {
            for e in [start, step, end, body] {
                scan_names(e, out);
            }
        }
        Op::Field(e, _)
        | Op::Convert(e)
        | Op::Fold { body: e, .. }
        | Op::Accumulate { value: e, .. } => scan_names(e, out),
        Op::Loop { initial, .. } => scan_names(initial, out),
        Op::Branch {
            condition, state, ..
        } => {
            scan_names(condition, out);
            scan_names(state, out);
        }
        _ => {}
    }
}
fn register_result(kind: &ControlKind) -> bool {
    let kinds = types_for(kind);
    kinds.len() == 1 && matches!(kinds[0], types::I64 | types::F64 | types::I8)
}
/// Match only unconditional, checked upper bounds. Small helpers that
/// return a bounded value preserve the proof even with dynamic arguments.
fn compact_capacity(e: &Expr, program: &Program, depth: usize) -> bool {
    if e.kind != ControlKind::Integer || depth >= 8 {
        return false;
    }
    match &e.op {
        Op::Integer(n) => u32::try_from(*n).is_ok(),
        Op::Primitive(name, a) if name == "number/bounded" && a.len() == 3 => {
            matches!(a[2].op, Op::Integer(n) if u32::try_from(n).is_ok())
        }
        Op::Invoke { name, .. } | Op::Call(name, _) => program
            .functions
            .get(name)
            .is_some_and(|f| compact_capacity(&f.output, program, depth + 1)),
        Op::Sequence { output, .. } => compact_capacity(output, program, depth + 1),
        _ => false,
    }
}

/// All callbacks sharing a layout must agree on the physical width of its
/// handles, including a callback reused at several capacity expressions.
#[derive(Default)]
struct ArenaUses<'p> {
    callbacks: BTreeSet<(String, ControlKind)>,
    capacities: BTreeMap<ControlKind, Vec<&'p Expr>>,
}

fn arena_names<'p>(e: &'p Expr, out: &mut ArenaUses<'p>) {
    match &e.op {
        Op::Arena {
            capacity,
            function,
            layout,
            arguments,
            ..
        } => {
            if let Some(capacity) = capacity {
                out.callbacks.insert((function.clone(), layout.clone()));
                out.capacities
                    .entry(layout.clone())
                    .or_default()
                    .push(capacity);
                arena_names(capacity, out);
            }
            arena_names(arguments, out);
        }
        Op::Sequence { effects, output } => {
            for e in effects {
                arena_names(e, out);
            }
            arena_names(output, out);
        }
        Op::Tuple(a)
        | Op::Call(_, a)
        | Op::Primitive(_, a)
        | Op::Invoke { arguments: a, .. }
        | Op::Heap { arguments: a, .. }
        | Op::Print { values: a, .. } => {
            for e in a {
                arena_names(e, out);
            }
        }
        Op::Match {
            scrutinee, arms, ..
        } => {
            arena_names(scrutinee, out);
            for (condition, body) in arms {
                arena_names(condition, out);
                arena_names(body, out);
            }
        }
        Op::Reduce {
            start,
            step,
            end,
            body,
            ..
        } => {
            for e in [start, step, end, body] {
                arena_names(e, out);
            }
        }
        Op::Field(e, _)
        | Op::Convert(e)
        | Op::Fold { body: e, .. }
        | Op::Accumulate { value: e, .. }
        | Op::Loop { initial: e, .. } => arena_names(e, out),
        Op::Branch {
            condition, state, ..
        } => {
            arena_names(condition, out);
            arena_names(state, out);
        }
        Op::Parallel {
            start,
            end,
            grain,
            arguments,
            ..
        } => {
            for e in [start, end, grain, arguments] {
                arena_names(e, out);
            }
        }
        _ => {}
    }
}
#[derive(Clone, Default)]
struct ContextFacts {
    valid: bool,
    layout: Option<ControlKind>,
    base: Option<Value>,
    capacity: Option<Value>,
}
fn field_kinds(kind: &ControlKind) -> Vec<ControlKind> {
    match kind {
        ControlKind::Tuple(kinds) => kinds.clone(),
        ControlKind::Record(fields) => fields.iter().map(|(_, k)| k.clone()).collect(),
        _ => unreachable!("aggregate field kind"),
    }
}
fn memory_layouts(
    e: &Expr,
    program: &Program,
    active: &mut BTreeSet<String>,
    out: &mut BTreeSet<ControlKind>,
    regions: bool,
) {
    let visit = |name: &str, active: &mut BTreeSet<String>, out: &mut BTreeSet<ControlKind>| {
        if active.insert(name.to_owned()) {
            memory_layouts(
                &program.functions[name].output,
                program,
                active,
                out,
                regions,
            );
            active.remove(name);
        }
    };
    match &e.op {
        Op::Heap {
            layout, arguments, ..
        } => {
            if let Some(layout) = layout {
                out.insert(layout.clone());
            }
            for e in arguments {
                memory_layouts(e, program, active, out, regions);
            }
        }
        Op::Arena {
            capacity,
            layout,
            function,
            arguments,
            ..
        } => {
            if let Some(capacity) = capacity {
                if regions {
                    out.insert(layout.clone());
                }
                memory_layouts(capacity, program, active, out, regions);
            } else {
                visit(function, active, out);
            }
            memory_layouts(arguments, program, active, out, regions);
        }
        Op::Invoke {
            name, arguments, ..
        }
        | Op::Call(name, arguments) => {
            visit(name, active, out);
            for e in arguments {
                memory_layouts(e, program, active, out, regions);
            }
        }
        Op::Sequence { effects, output } => {
            for e in effects {
                memory_layouts(e, program, active, out, regions);
            }
            memory_layouts(output, program, active, out, regions);
        }
        Op::Tuple(a) | Op::Primitive(_, a) | Op::Print { values: a, .. } => {
            for e in a {
                memory_layouts(e, program, active, out, regions);
            }
        }
        Op::Match {
            scrutinee, arms, ..
        } => {
            memory_layouts(scrutinee, program, active, out, regions);
            for (condition, body) in arms {
                memory_layouts(condition, program, active, out, regions);
                memory_layouts(body, program, active, out, regions);
            }
        }
        Op::Reduce {
            start,
            step,
            end,
            body,
            ..
        } => {
            for e in [start, step, end, body] {
                memory_layouts(e, program, active, out, regions);
            }
        }
        Op::Field(e, _)
        | Op::Convert(e)
        | Op::Fold { body: e, .. }
        | Op::Accumulate { value: e, .. } => memory_layouts(e, program, active, out, regions),
        Op::Loop {
            initial,
            predicate,
            step,
            ..
        } => {
            memory_layouts(initial, program, active, out, regions);
            visit(predicate, active, out);
            visit(step, active, out);
        }
        Op::Branch {
            condition,
            state,
            yes,
            no,
            ..
        } => {
            memory_layouts(condition, program, active, out, regions);
            memory_layouts(state, program, active, out, regions);
            visit(yes, active, out);
            visit(no, active, out);
        }
        Op::Parallel {
            start,
            end,
            grain,
            arguments,
            ..
        } => {
            for e in [start, end, grain, arguments] {
                memory_layouts(e, program, active, out, regions);
            }
        }
        _ => {}
    }
}
pub fn emit(source: &str, directory: &Path, simd: bool) -> Result<(), String> {
    let mut flags = settings::builder();
    flags.set("is_pic", "true").map_err(|e| e.to_string())?;
    flags.set("opt_level", "speed").map_err(|e| e.to_string())?;
    let isa = cranelift_native::builder()
        .map_err(|e| e.to_string())?
        .finish(settings::Flags::new(flags))
        .map_err(|e| e.to_string())?;
    let mut module = ObjectModule::new(
        ObjectBuilder::new(isa, "mech_control", default_libcall_names())
            .map_err(|e| e.to_string())?,
    );
    let (_, descriptor) = define(source, &mut module, simd)?;
    let object = module.finish().emit().map_err(|e| e.to_string())?;
    std::fs::write(directory.join("mech-control.o"), object).map_err(|e| e.to_string())?;
    std::fs::write(
        directory.join("control.json"),
        serde_json::to_string(&descriptor).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn define<M: Module>(
    source: &str,
    module: &mut M,
    simd: bool,
) -> Result<(FuncId, serde_json::Value), String> {
    let program = mech_engine::native_sequence::control::compile(
        source,
        mech_stdlib::native_control_catalog(),
    )?;
    define_program(program, module, simd)
}
fn define_program<M: Module>(
    mut program: Program,
    module: &mut M,
    simd: bool,
) -> Result<(FuncId, serde_json::Value), String> {
    let stack_index = match std::env::var("MECH_CONTROL_BYTE_INDEX")
        .unwrap_or_else(|_| "auto".into())
        .as_str()
    {
        // Scalar byte results with dynamic indices need a shuffle and lane
        // transfer on ARM. A private vector store plus indexed byte load has a
        // shorter dependent instruction chain. Constant indices still extract
        // a lane directly; prefix operations retain their SIMD lowering.
        "auto" => cfg!(target_arch = "aarch64"),
        "vector" => false,
        "stack" => true,
        _ => return Err("MECH_CONTROL_BYTE_INDEX must be auto, vector or stack".into()),
    };
    for function in program.functions.values_mut() {
        flatten_parameters(&mut function.output, &function.inputs);
    }
    if module.target_config().pointer_type() != types::I64 {
        return Err("native control requires a 64-bit host".into());
    }
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); 9];
    signature.returns.push(AbiParam::new(types::I64));
    let reduce = module
        .declare_function("mech_control_reduce", Linkage::Import, &signature)
        .map_err(|e| e.to_string())?;
    let (scan, periodic_scan, pipeline_scan, block_scan, write) = if !program.effects.is_empty() {
        let scan = module
            .declare_function("mech_control_scan", Linkage::Import, &signature)
            .map_err(|e| e.to_string())?;
        let mut periodic_signature = signature.clone();
        periodic_signature.params.push(AbiParam::new(types::I64));
        let periodic_scan = module
            .declare_function(
                "mech_control_scan_periodic",
                Linkage::Import,
                &periodic_signature,
            )
            .map_err(|e| e.to_string())?;
        let mut pipeline_signature = periodic_signature.clone();
        pipeline_signature.params.push(AbiParam::new(types::I64));
        let pipeline_scan = module
            .declare_function(
                "mech_control_scan_pipeline",
                Linkage::Import,
                &pipeline_signature,
            )
            .map_err(|e| e.to_string())?;
        let mut block_signature = pipeline_signature.clone();
        block_signature.params.push(AbiParam::new(types::I64));
        let block_scan = module
            .declare_function(
                "mech_control_scan_blocks",
                Linkage::Import,
                &block_signature,
            )
            .map_err(|e| e.to_string())?;
        let mut sig = module.make_signature();
        sig.params = vec![AbiParam::new(types::I64); 2];
        sig.returns.push(AbiParam::new(types::I64));
        let write = module
            .declare_function("mech_control_write", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?;
        (
            Some(scan),
            Some(periodic_scan),
            Some(pipeline_scan),
            Some(block_scan),
            Some(write),
        )
    } else {
        (None, None, None, None, None)
    };
    let (arena, print) = if program.native_functions {
        let mut sig = module.make_signature();
        sig.params = vec![AbiParam::new(types::I64); 7];
        sig.returns.push(AbiParam::new(types::I64));
        let arena = module
            .declare_function("mech_control_ref_arena", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?;
        sig.params.truncate(5);
        let print = module
            .declare_function("mech_control_print_typed", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?;
        (Some(arena), Some(print))
    } else {
        (None, None)
    };
    let mut names = Vec::new();
    let bigint = if program.computation.entry.coeffects.big_integers {
        let mut sig = module.make_signature();
        sig.params = vec![AbiParam::new(types::I64); 5];
        sig.returns.push(AbiParam::new(types::I64));
        Some(
            module
                .declare_function("mech_control_bigint", Linkage::Import, &sig)
                .map_err(|e| e.to_string())?,
        )
    } else {
        None
    };
    parallel_names(&program.output, &mut names);
    if program.native_functions {
        for e in &program.effects {
            parallel_names(e, &mut names);
        }
        for f in program.functions.values() {
            parallel_names(&f.output, &mut names);
        }
    }
    let mut callbacks = BTreeMap::new();
    for (i, name) in names.iter().enumerate() {
        let mut sig = module.make_signature();
        sig.params = vec![AbiParam::new(types::I64); 4];
        sig.returns.push(AbiParam::new(types::I64));
        let id = module
            .declare_function(&format!("mech_control_range_{i}"), Linkage::Local, &sig)
            .map_err(|e| e.to_string())?;
        callbacks.insert(name.clone(), id);
    }
    let mut units = names
        .iter()
        .map(|name| (Some(name.clone()), callbacks[name], 0))
        .collect::<Vec<_>>();
    let mut scans = Vec::new();
    for e in &program.effects {
        scan_names(e, &mut scans);
    }
    scan_names(&program.output, &mut scans);
    let mut state_domains = BTreeMap::new();
    for e in program
        .effects
        .iter()
        .chain(std::iter::once(&program.output))
    {
        scan_domains(e, &program, &mut state_domains);
    }
    let mut scan_callbacks = BTreeMap::new();
    for (i, name) in scans.iter().enumerate() {
        let mut sig = module.make_signature();
        sig.params = vec![AbiParam::new(types::I64); 4];
        sig.returns.push(AbiParam::new(types::I64));
        let id = module
            .declare_function(
                &format!("mech_control_scan_block_{i}"),
                Linkage::Local,
                &sig,
            )
            .map_err(|e| e.to_string())?;
        scan_callbacks.insert(name.clone(), id);
        units.push((Some(name.clone()), id, 1));
    }
    let mut pipeline_callbacks = BTreeMap::new();
    let pipeline_policy = std::env::var("MECH_CONTROL_SCAN_PIPELINE").unwrap_or("auto".into());
    if !["0", "1", "auto"].contains(&pipeline_policy.as_str()) {
        return Err("MECH_CONTROL_SCAN_PIPELINE must be auto, 0 or 1".into());
    }
    if pipeline_policy != "0" {
        for (i, name) in scans.iter().enumerate() {
            let f = &program.functions[name];
            if f.inputs != [ControlKind::Integer] || scan_period(f).is_some() {
                continue;
            }
            let Op::Tuple(items) = &f.output.op else {
                continue;
            };
            if items.len() != 2 || items.iter().any(|e| e.kind != ControlKind::Integer) {
                continue;
            }
            let Some(maximum) = abstract_bounds(&items[0], &state_domains[name], &program)[0]
            else {
                continue;
            };
            if maximum > u32::MAX as u64 {
                continue;
            }
            let Some(mapping) = scan_sample_expression(&items[1], &items[0]) else {
                continue;
            };
            if pipeline_policy == "auto"
                && scan_mapping_work(&mapping, &program, &mut std::collections::BTreeSet::new()) < 8
            {
                continue;
            }
            let producer_name = format!("__mech_scan_producer_{i}");
            let mapper_name = format!("__mech_scan_mapper_{i}");
            if program.functions.contains_key(&producer_name)
                || program.functions.contains_key(&mapper_name)
            {
                return Err("source name conflicts with internal scan callback".into());
            }
            let producer = mech_engine::native_sequence::control::Function {
                inputs: f.inputs.clone(),
                output: Expr {
                    kind: ControlKind::Tuple(vec![ControlKind::Integer, ControlKind::Integer]),
                    op: Op::Tuple(vec![items[0].clone(), items[0].clone()]),
                },
                native_inline: false,
            };
            program.functions.insert(producer_name.clone(), producer);
            program.functions.insert(
                mapper_name.clone(),
                mech_engine::native_sequence::control::Function {
                    inputs: vec![ControlKind::Integer],
                    output: mapping,
                    native_inline: false,
                },
            );
            state_domains.insert(producer_name.clone(), state_domains[name].clone());
            state_domains.insert(mapper_name.clone(), vec![Some(maximum)]);
            let mut sig = module.make_signature();
            sig.params = vec![AbiParam::new(types::I64); 4];
            sig.returns.push(AbiParam::new(types::I64));
            let producer_id = module
                .declare_function(&producer_name, Linkage::Local, &sig)
                .map_err(|e| e.to_string())?;
            let mapper_id = module
                .declare_function(&mapper_name, Linkage::Local, &sig)
                .map_err(|e| e.to_string())?;
            units.push((Some(producer_name), producer_id, 2));
            units.push((Some(mapper_name), mapper_id, 3));
            pipeline_callbacks.insert(name.clone(), (producer_id, mapper_id));
        }
    }
    // Parameter flattening and scan synthesis changed the IR; refresh facts
    // before selecting context-dependent native entries.
    program.refresh_computation()?;
    let mut sig = module.make_signature();
    sig.params = vec![AbiParam::new(types::I64); 2];
    sig.returns.push(AbiParam::new(types::I64));
    let main = module
        .declare_function("mech_control_entry", Linkage::Export, &sig)
        .map_err(|e| e.to_string())?;
    let mut all_layouts = BTreeSet::new();
    for e in program
        .effects
        .iter()
        .chain(std::iter::once(&program.output))
        .chain(program.functions.values().map(|f| &f.output))
    {
        memory_layouts(e, &program, &mut BTreeSet::new(), &mut all_layouts, true);
    }
    let layouts = all_layouts
        .into_iter()
        .enumerate()
        .map(|(i, layout)| (layout, i as u64 + 1))
        .collect::<BTreeMap<_, _>>();
    let mut function_layouts = BTreeMap::new();
    for (name, summary) in &program.computation.functions {
        let required = summary
            .coeffects
            .arenas
            .iter()
            .filter_map(|requirement| requirement.layout.clone())
            .collect::<BTreeSet<_>>();
        if summary.arena_conflicts.is_empty() && required.len() == 1 {
            function_layouts.insert(name.clone(), required.into_iter().next().unwrap());
        }
    }
    let mut trusted_functions = BTreeMap::new();
    let mut functions = BTreeMap::new();
    if program.native_functions {
        for (i, (name, f)) in program.functions.iter().enumerate() {
            // Structural callbacks belong to their enclosing native expression,
            // even when ordinary source-function inlining is disabled.
            if f.native_inline {
                continue;
            }
            let mut sig = module.make_signature();
            sig.params.push(AbiParam::new(types::I64)); // checked recursion depth
            sig.params.push(AbiParam::new(types::I64)); // exclusive live arena context
            sig.params
                .extend(f.inputs.iter().flat_map(types_for).map(AbiParam::new));
            if !register_result(&f.output.kind) {
                sig.params.push(AbiParam::new(types::I64));
            }
            sig.returns.push(AbiParam::new(types::I64));
            if register_result(&f.output.kind) {
                sig.returns
                    .push(AbiParam::new(types_for(&f.output.kind)[0]));
            }
            let id = module
                .declare_function(&format!("mech_control_function_{i}"), Linkage::Local, &sig)
                .map_err(|e| e.to_string())?;
            functions.insert(name.clone(), id);
            units.push((Some(name.clone()), id, 4));
            if function_layouts.contains_key(name) {
                let trusted = module
                    .declare_function(&format!("mech_control_trusted_{i}"), Linkage::Local, &sig)
                    .map_err(|e| e.to_string())?;
                trusted_functions.insert(name.clone(), trusted);
                units.push((Some(name.clone()), trusted, 6));
            }
        }
    }
    let mut arena_names_set = ArenaUses::default();
    arena_names(&program.output, &mut arena_names_set);
    for e in &program.effects {
        arena_names(e, &mut arena_names_set);
    }
    for f in program.functions.values() {
        arena_names(&f.output, &mut arena_names_set);
    }
    let mut arena_callbacks = BTreeMap::new();
    let mut arena_unit_layouts = BTreeMap::new();
    let compact_refs = arena_names_set
        .capacities
        .into_iter()
        .filter_map(|(layout, capacities)| {
            let ControlKind::Record(fields) = &layout else {
                return None;
            };
            (fields.len() >= 2
                && fields
                    .iter()
                    .all(|(_, kind)| *kind == ControlKind::Reference)
                && capacities.iter().all(|e| compact_capacity(e, &program, 0)))
            .then_some(layout)
        })
        .collect::<BTreeSet<_>>();
    for (i, (name, layout)) in arena_names_set.callbacks.into_iter().enumerate() {
        let mut sig = module.make_signature();
        sig.params = vec![AbiParam::new(types::I64); 3];
        sig.returns.push(AbiParam::new(types::I64));
        let id = module
            .declare_function(&format!("mech_control_arena_{i}"), Linkage::Local, &sig)
            .map_err(|e| e.to_string())?;
        arena_callbacks.insert((name.clone(), layout.clone()), id);
        arena_unit_layouts.insert(id, layout);
        units.push((Some(name), id, 5));
    }
    units.push((None, main, 0));
    let recursive_inline = std::env::var("MECH_CONTROL_RECURSIVE_INLINE")
        .ok()
        .map(|s| s.parse::<usize>())
        .transpose()
        .map_err(|_| "recursive inline budget must be 0, 1 or 2")?
        .unwrap_or(2);
    if recursive_inline > 2 {
        return Err("recursive inline budget must be 0, 1 or 2".into());
    }
    let mut tables = BTreeMap::new();
    for (name, id, scan_stage) in units {
        let is_scan = (1..=3).contains(&scan_stage);
        let is_function = scan_stage == 4 || scan_stage == 6;
        let is_arena = scan_stage == 5;
        let register =
            is_function && register_result(&program.functions[name.as_ref().unwrap()].output.kind);
        let mut ctx = module.make_context();
        ctx.func.signature = module
            .declarations()
            .get_function_decl(id)
            .signature
            .clone();
        let mut fb = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fb);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let p = b.block_params(entry).to_vec();
        let arguments = if is_function {
            b.ins().iconst(types::I64, 0)
        } else if is_scan || is_arena {
            p[1]
        } else if name.is_some() {
            p[2]
        } else {
            p[0]
        };
        let output = if register {
            b.ins().iconst(types::I64, 0)
        } else if is_function {
            *p.last().unwrap()
        } else if is_arena {
            p[2]
        } else if name.is_some() {
            p[3]
        } else {
            p[1]
        };
        let depth = if is_function {
            p[0]
        } else {
            b.ins().iconst(types::I64, 0)
        };
        // AArch64's I32 arithmetic followed by uextend currently retains
        // redundant extension moves. Preserve the source's I64 registers by
        // default, using range proofs for exact low-product division and
        // integer-to-float conversion. Full narrowing remains measurable.
        let width_override = std::env::var("MECH_CONTROL_NARROW_UINT");
        let narrow_uint = is_scan
            && (width_override.as_deref() == Ok("1")
                || (cfg!(target_arch = "aarch64") && width_override.is_err()));
        let narrow_arithmetic = narrow_uint
            && (std::env::var("MECH_CONTROL_NARROW_ARITHMETIC").as_deref() == Ok("1")
                || (width_override.as_deref() == Ok("1")
                    && std::env::var("MECH_CONTROL_NARROW_ARITHMETIC").as_deref() != Ok("0")));
        let mut emit = Emit {
            b: &mut b,
            module,
            program: &program,
            simd,
            narrow_uint,
            narrow_arithmetic,
            stack_index,
            callbacks: &callbacks,
            functions: &functions,
            trusted_functions: &trusted_functions,
            function_layouts: &function_layouts,
            layouts: &layouts,
            compact_refs: &compact_refs,
            context_facts: ContextFacts {
                valid: is_arena || scan_stage == 6,
                layout: if is_arena {
                    Some(arena_unit_layouts[&id].clone())
                } else if scan_stage == 6 {
                    Some(function_layouts[name.as_ref().unwrap()].clone())
                } else {
                    None
                },
                ..ContextFacts::default()
            },
            error_block: None,
            bails: BTreeMap::new(),
            depth,
            arena,
            arena_callbacks: &arena_callbacks,
            arena_context: if is_function {
                p[1]
            } else if is_arena {
                p[0]
            } else {
                depth
            },
            active_inline: if is_function {
                BTreeMap::from([(name.clone().unwrap(), 1)])
            } else {
                BTreeMap::new()
            },
            folds: BTreeMap::new(),
            recursive_inline,
            print,
            bigint,
            bigint_values: name
                .as_ref()
                .map_or(program.computation.entry.big_integer_values, |name| {
                    program.computation.functions[name].big_integer_values
                }),
            reduce,
            scan,
            periodic_scan,
            pipeline_scan,
            block_scan,
            write,
            scan_callbacks: &scan_callbacks,
            pipeline_callbacks: &pipeline_callbacks,
            arguments,
            tables: &mut tables,
            facts: BTreeMap::new(),
            constants: BTreeMap::new(),
            sum_parts: BTreeMap::new(),
            float_constants: BTreeMap::new(),
            float_tables: BTreeMap::new(),
            float_conditions: BTreeMap::new(),
            count_sums: BTreeMap::new(),
            uint_floats: BTreeMap::new(),
            uint_divisions: BTreeMap::new(),
            exact_float_compare: std::env::var("MECH_CONTROL_EXACT_FLOAT_COMPARE").as_deref()
                != Ok("0"),
            indexed_float_tables: BTreeMap::new(),
            integer_conditions: BTreeMap::new(),
            nonzero: BTreeMap::new(),
            plus_one: BTreeMap::new(),
            byte_lanes: BTreeMap::new(),
            reversed_heads: BTreeMap::new(),
            table_pointers: BTreeMap::new(),
        };
        emit.bigint_frame(40, &ControlKind::Integer, &[])?;
        let values = if is_function {
            let valid = emit.b.ins().icmp_imm(IntCC::UnsignedLessThan, depth, 128);
            emit.guard(valid, 8);
            emit.expression(
                &program.functions[name.as_ref().unwrap()].output,
                &p[2..p.len() - usize::from(!register)],
                &mut BTreeMap::new(),
            )?
        } else if is_arena {
            let name = name.as_ref().unwrap();
            let kinds = program.functions[name]
                .inputs
                .iter()
                .flat_map(types_for)
                .collect::<Vec<_>>();
            let args = kinds
                .iter()
                .enumerate()
                .map(|(i, kind)| {
                    let bits =
                        emit.b
                            .ins()
                            .load(types::I64, MemFlags::new(), arguments, (i * 8) as i32);
                    emit.decoded_scalar(bits, *kind)
                })
                .collect::<Vec<_>>();
            emit.call(name, &args)?
        } else if scan_stage == 3 {
            // Mapping consumes independent, range-proved u32 samples. Only the
            // producer carries source state, and output order stays with the IO thread.
            let mapper = name.as_ref().unwrap();
            let head = emit.b.create_block();
            let body = emit.b.create_block();
            let done = emit.b.create_block();
            emit.b.append_block_param(head, types::I64);
            let zero = emit.int(0);
            emit.b.ins().jump(head, &[zero.into()]);
            emit.b.switch_to_block(head);
            let index = emit.b.block_params(head)[0];
            let valid = emit.b.ins().icmp(IntCC::UnsignedLessThan, index, p[0]);
            emit.b.ins().brif(valid, body, &[], done, &[]);
            emit.b.switch_to_block(body);
            let offset = emit.b.ins().ishl_imm(index, 2);
            let address = emit.b.ins().iadd(p[1], offset);
            let sample = emit.b.ins().load(types::I32, MemFlags::new(), address, 0);
            let sample = emit.b.ins().uextend(types::I64, sample);
            let maximum = state_domains[mapper][0].unwrap();
            let valid =
                emit.b
                    .ins()
                    .icmp_imm(IntCC::UnsignedLessThanOrEqual, sample, maximum as i64);
            emit.guard(valid, 4);
            emit.facts.insert(sample, maximum);
            let byte = emit.call(mapper, &[sample])?[0];
            if !emit.facts.get(&byte).is_some_and(|&max| max <= 255) {
                let valid = emit
                    .b
                    .ins()
                    .icmp_imm(IntCC::UnsignedLessThanOrEqual, byte, 255);
                emit.guard(valid, 4);
            }
            let address = emit.b.ins().iadd(p[2], index);
            let byte = emit.b.ins().ireduce(types::I8, byte);
            emit.b.ins().store(MemFlags::new(), byte, address, 0);
            let index = emit.b.ins().iadd_imm(index, 1);
            emit.b.ins().jump(head, &[index.into()]);
            emit.b.switch_to_block(done);
            Vec::new()
        } else if is_scan {
            let f = &program.functions[name.as_ref().unwrap()];
            let state_types = f.inputs.iter().flat_map(types_for).collect::<Vec<_>>();
            let mut state = Vec::new();
            for (i, kind) in state_types.iter().enumerate() {
                let bits =
                    emit.b
                        .ins()
                        .load(types::I64, MemFlags::new(), arguments, (i * 8) as i32);
                state.push(emit.decoded_scalar(bits, *kind));
            }
            let domains = &state_domains[name.as_ref().unwrap()];
            for (value, bound) in state.iter().zip(domains) {
                if let Some(max) = bound {
                    let valid =
                        emit.b
                            .ins()
                            .icmp_imm(IntCC::UnsignedLessThanOrEqual, *value, *max as i64);
                    emit.guard(valid, 4);
                    emit.facts.insert(*value, *max);
                }
            }
            let default_unroll = if state_types.len() <= 4
                && !nested_loop(&f.output, &program, &mut std::collections::BTreeSet::new())
            {
                4
            } else {
                1
            };
            let unroll = std::env::var("MECH_CONTROL_SCAN_UNROLL")
                .ok()
                .map(|v| v.parse::<usize>())
                .transpose()
                .map_err(|_| "scan unroll must be 1, 2, 4 or 8")?
                .unwrap_or(default_unroll);
            if ![1, 2, 4, 8].contains(&unroll) {
                return Err("scan unroll must be 1, 2, 4 or 8".into());
            }
            let zero = emit.int(0);
            let mut carried = vec![zero];
            carried.extend(state);
            // Unroll a pure stateful transducer to expose independent output
            // calculations around its recurrence. The scalar tail preserves
            // every step and handles all lengths, including zero.
            for factor in if unroll == 1 {
                vec![1]
            } else {
                vec![unroll, 1]
            } {
                let head = emit.b.create_block();
                let body = emit.b.create_block();
                let done = emit.b.create_block();
                for block in [head, done] {
                    emit.b.append_block_param(block, types::I64);
                    for kind in &state_types {
                        emit.b.append_block_param(block, *kind);
                    }
                }
                emit.b.ins().jump(
                    head,
                    &carried.iter().copied().map(Into::into).collect::<Vec<_>>(),
                );
                emit.b.switch_to_block(head);
                let values = emit.b.block_params(head).to_vec();
                for (value, bound) in values[1..].iter().zip(domains) {
                    if let Some(max) = bound {
                        emit.facts.insert(*value, *max);
                    }
                }
                let remaining = emit.b.ins().isub(p[0], values[0]);
                let valid = emit.b.ins().icmp_imm(
                    IntCC::UnsignedGreaterThanOrEqual,
                    remaining,
                    factor as i64,
                );
                emit.b.ins().brif(
                    valid,
                    body,
                    &[],
                    done,
                    &values.iter().copied().map(Into::into).collect::<Vec<_>>(),
                );
                emit.b.switch_to_block(body);
                let mut state = values[1..].to_vec();
                for offset in 0..factor {
                    let next = emit.call(name.as_ref().unwrap(), &state)?;
                    let byte = *next.last().ok_or("scan byte output")?;
                    let maximum = if scan_stage == 2 {
                        u32::MAX as u64
                    } else {
                        255
                    };
                    if !emit.facts.get(&byte).is_some_and(|&max| max <= maximum) {
                        let valid = emit.b.ins().icmp_imm(
                            IntCC::UnsignedLessThanOrEqual,
                            byte,
                            maximum as i64,
                        );
                        emit.guard(valid, 4);
                    }
                    let index = emit.b.ins().iadd_imm(values[0], offset as i64);
                    let (offset, kind) = if scan_stage == 2 {
                        (emit.b.ins().ishl_imm(index, 2), types::I32)
                    } else {
                        (index, types::I8)
                    };
                    let address = emit.b.ins().iadd(p[2], offset);
                    let byte = emit.b.ins().ireduce(kind, byte);
                    emit.b.ins().store(MemFlags::new(), byte, address, 0);
                    state = next[..state_types.len()].to_vec();
                }
                let index = emit.b.ins().iadd_imm(values[0], factor as i64);
                let mut arguments = vec![index];
                arguments.extend(state);
                emit.b.ins().jump(
                    head,
                    &arguments
                        .iter()
                        .copied()
                        .map(Into::into)
                        .collect::<Vec<_>>(),
                );
                emit.b.switch_to_block(done);
                carried = emit.b.block_params(done).to_vec();
            }
            let state = carried[1..].to_vec();
            for (i, value) in state.iter().enumerate() {
                let encoded = emit.encoded_scalar(*value);
                emit.b
                    .ins()
                    .store(MemFlags::new(), encoded, p[3], (i * 8) as i32);
            }
            Vec::new()
        } else if let Some(name) = &name {
            let f = &program.functions[name];
            let mut args = vec![p[0], p[1]];
            for i in 2..f.inputs.len() {
                args.push(emit.b.ins().load(
                    types::I64,
                    MemFlags::new(),
                    arguments,
                    ((i - 2) * 8) as i32,
                ));
            }
            emit.call(name, &args)?
        } else {
            let mut memo = BTreeMap::new();
            for e in &program.effects {
                emit.expression(e, &[], &mut memo)?;
            }
            emit.expression(&program.output, &[], &mut memo)?
        };
        let result_kind = if let Some(name) = &name {
            &program.functions[name].output.kind
        } else {
            &program.output.kind
        };
        emit.bigint_frame(41, result_kind, &values)?;
        if !register {
            for (i, v) in values.iter().enumerate() {
                emit.b.ins().store(
                    MemFlags::new(),
                    *v,
                    output,
                    (i * if is_function { 16 } else { 8 }) as i32,
                );
            }
        }
        let zero = emit.int(0);
        if register {
            emit.b.ins().return_(&[zero, values[0]]);
        } else {
            emit.b.ins().return_(&[zero]);
        }
        if let Some(error) = emit.error_block {
            emit.b.switch_to_block(error);
            let status = emit.b.block_params(error)[0];
            emit.failure(status);
        }
        drop(emit);
        b.seal_all_blocks();
        b.finalize();
        module
            .define_function(id, &mut ctx)
            .map_err(|e| format!("native control codegen: {e}"))?;
    }
    let mut descriptor = serde_json::json!({"arguments":program.argument_count,"format":program.format,"outputs":types_for(&program.output.kind).len(),"simd":simd,"dynamic_byte_index_lowering":if !simd || stack_index {"stack"} else {"vector"}});
    descriptor["output_signed"] = super::runtime::signed_fields(&program.output.kind).into();
    if program.computation.entry.coeffects.big_integers {
        descriptor["big_integers"] = true.into();
    }
    if !program.effects.is_empty() {
        descriptor["stream_output"] = true.into();
        descriptor["scan_cache"] =
            (std::env::var("MECH_CONTROL_SCAN_CACHE").as_deref() != Ok("0")).into();
        descriptor["scan_pipeline_policy"] = pipeline_policy.into();
        descriptor["pipelined_scan_functions"] = pipeline_callbacks
            .keys()
            .cloned()
            .collect::<Vec<_>>()
            .into();
    }
    Ok((main, descriptor))
}

/// The JIT owns its code and uses the same definition pass as object emission.
pub struct JitProgram {
    _module: cranelift_jit::JITModule,
    entry: unsafe extern "C" fn(*const u64, *mut u64) -> u64,
    descriptor: serde_json::Value,
}
impl JitProgram {
    pub fn compile(source: &str, simd: bool) -> Result<Self, String> {
        Self::from_program(
            mech_engine::native_sequence::control::compile(
                source,
                mech_stdlib::native_control_catalog(),
            )?,
            simd,
        )
    }
    pub fn from_program(program: Program, simd: bool) -> Result<Self, String> {
        let mut builder = cranelift_jit::JITBuilder::with_flags(
            &[("opt_level", "speed"), ("is_pic", "true")],
            default_libcall_names(),
        )
        .map_err(|e| e.to_string())?;
        super::runtime::register_symbols(&mut builder);
        let mut module = cranelift_jit::JITModule::new(builder);
        let (function, descriptor) = define_program(program, &mut module, simd)?;
        module.finalize_definitions().map_err(|e| e.to_string())?;
        // SAFETY: define emits exactly this ABI; the owning module outlives calls.
        let entry = unsafe {
            std::mem::transmute::<*const u8, unsafe extern "C" fn(*const u64, *mut u64) -> u64>(
                module.get_finalized_function(function),
            )
        };
        Ok(Self {
            _module: module,
            entry,
            descriptor,
        })
    }
    pub fn run(&self, args: &[u64]) -> Result<(), String> {
        super::runtime::execute(&self.descriptor, args, |args, output| {
            // SAFETY: execute validates descriptor lengths; storage stays live.
            let status = unsafe { (self.entry)(args.as_ptr(), output.as_mut_ptr()) };
            if status == 0 {
                Ok(())
            } else {
                Err(format!("native control error {status}"))
            }
        })
    }
}
