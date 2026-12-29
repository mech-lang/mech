//! Checked indirect scans. Reuse each fixed row and each arithmetic value
//! independent of the cursor. A failed admission leaves the source CFG intact.
use super::{
    collections::Collections,
    constants::Initial,
    flow::Flow,
    layout::{Layout, LayoutKind},
    owner_flow::OwnerFlow,
    recipes::Recipe,
};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use crate::native_artifact::{
    codegen::common::ssa_words::Words,
    compiler::{f64_arithmetic, f64_comparison},
};
use cranelift_codegen::ir::AbiParam;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC as I, types};
use cranelift_frontend::FunctionBuilder;
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::Module;
use mech_engine::native_artifact::{
    NativeCollectionSource as Source, NativeControlLoop as Loop, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeMatchValue as Id, NativeProgramArtifactPlan as Plan,
    NativeScalarOp as Op,
};
use std::collections::{BTreeMap, BTreeSet};
mod filter;
pub(super) mod positions;
mod reduce;
pub(super) use reduce::Fusion;

pub(super) struct Input<'a> {
    pub plan: &'a Plan,
    pub layout: &'a Layout,
    pub flow: &'a Flow,
    pub owners: &'a OwnerFlow,
    pub actions: &'a [Recipe],
    pub initial: &'a BTreeMap<usize, Initial>,
}

const INDEX: LayoutKind = LayoutKind::Scalar {
    bytes: 8,
    signed: false,
    float: false,
};
const DOUBLE: LayoutKind = LayoutKind::Scalar {
    bytes: 8,
    signed: false,
    float: true,
};

// The cursor and result indices stay u64. Only packed index vectors
// (including their speculative lookahead) use the element's actual width.
#[derive(Clone, Copy, PartialEq, Eq)]
enum IndexWidth {
    U32,
    U64,
}

impl IndexWidth {
    fn of(ty: &super::layout::Type) -> Option<Self> {
        match (&ty.kind, ty.packed_bytes) {
            (
                LayoutKind::Scalar {
                    bytes: 4,
                    signed: false,
                    float: false,
                },
                Some(4),
            ) => Some(Self::U32),
            (kind, Some(8)) if *kind == INDEX => Some(Self::U64),
            _ => None,
        }
    }

    fn address(self, b: &mut FunctionBuilder, ptr: Value, index: Value) -> Value {
        let shift = match self {
            Self::U32 => 2,
            Self::U64 => 3,
        };
        let offset = b.ins().ishl_imm(index, shift);
        b.ins().iadd(ptr, offset)
    }

    fn store(self, b: &mut FunctionBuilder, ptr: Value, len: Value, item: Value) {
        let dst = self.address(b, ptr, len);
        match self {
            IndexWidth::U32 => b.ins().istore32(MemFlags::new(), item, dst, 0),
            IndexWidth::U64 => b.ins().store(MemFlags::new(), item, dst, 0),
        };
    }

    fn load(self, b: &mut FunctionBuilder, addr: Value, lane: i64) -> Value {
        match self {
            Self::U32 => b.ins().uload32(MemFlags::new(), addr, (lane * 4) as i32),
            Self::U64 => b
                .ins()
                .load(types::I64, MemFlags::new(), addr, (lane * 8) as i32),
        }
    }
}

impl Input<'_> {
    fn bits(&self, id: Id) -> Option<u64> {
        match self.initial.get(&self.layout.slot(id.get()))? {
            Initial::Bits(x) => Some(*x),
            _ => None,
        }
    }
    fn array(&self, id: Id, element: LayoutKind) -> Option<usize> {
        let ty = self.layout.ty(id.get()).element().ok()?;
        (ty.kind == element && ty.packed_bytes == Some(8)).then(|| self.layout.slot(id.get()))
    }
    // No local results can be observed outside the iteration. In particular
    // there is no transfer or retirement to perform on a skipped backedge.
    fn closed(&self, sites: &BTreeSet<usize>, latch: usize, inactive: &BTreeSet<usize>) -> bool {
        let mut locals = BTreeSet::new();
        for &at in sites {
            if !self.flow.reachable[at]
                || self.flow.skip_action[at]
                || self
                    .owners
                    .retire_after(at)
                    .iter()
                    .any(|slot| !inactive.contains(slot))
                || self.flow.successors[at].iter().any(|&next| {
                    (next == latch || sites.contains(&next))
                        && self
                            .owners
                            .retire_on_edge(at, next)
                            .iter()
                            .any(|slot| !inactive.contains(slot))
                })
            {
                return false;
            }
            for &id in &self.flow.defs[at] {
                if self
                    .layout
                    .ty(id)
                    .owners
                    .iter()
                    .any(|offset| !inactive.contains(&(self.layout.slot(id) + offset)))
                {
                    return false;
                }
                locals.insert(id);
            }
        }
        !self.flow.outputs.iter().any(|id| locals.contains(id))
            && !self.flow.uses.iter().enumerate().any(|(s, uses)| {
                s != latch && !sites.contains(&s) && uses.iter().any(|id| locals.contains(id))
            })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Cell { row: Option<usize>, column: u32 },
    Capture(usize),
    Binary(Op, usize, usize),
    Finite(usize),
}

#[derive(Clone, Copy, PartialEq)]
enum CellKind {
    F64,
    U32,
}

impl CellKind {
    fn of(ty: &super::layout::Type) -> Option<Self> {
        match (&ty.kind, ty.packed_bytes) {
            (kind, Some(8)) if *kind == DOUBLE => Some(Self::F64),
            _ if IndexWidth::of(ty) == Some(IndexWidth::U32) => Some(Self::U32),
            _ => None,
        }
    }

    fn bytes(self) -> i64 {
        match self {
            Self::F64 => 8,
            Self::U32 => 4,
        }
    }
    fn load(self, b: &mut FunctionBuilder, addr: Value, column: u32) -> Value {
        match self {
            Self::F64 => b
                .ins()
                .load(types::F64, MemFlags::new(), addr, (column * 8) as i32),
            Self::U32 => {
                let word = b.ins().uload32(MemFlags::new(), addr, (column * 4) as i32);
                b.ins().fcvt_from_uint(types::F64, word)
            }
        }
    }
}

#[derive(Default, PartialEq)]
struct Formula {
    kind: Option<CellKind>,
    matrix: Option<usize>,
    width: u32,
    steps: Vec<Step>,
    // Some(e) proves |value| <= 2^e on every row, including both SIMD lanes.
    powers: Vec<Option<i64>>,
    slots: BTreeMap<u32, usize>,
}

impl Formula {
    fn stride(&self) -> i64 {
        self.kind.unwrap().bytes() * i64::from(self.width)
    }

    fn power(&self, step: Step) -> Option<i64> {
        use crate::native_artifact::program::prepare::numeric_maps::checks;
        match step {
            // An unsigned word widens exactly. The checked formula builder
            // accepts only the original cell and its widening conversions.
            Step::Cell { .. } if self.kind == Some(CellKind::U32) => Some(32),
            Step::Binary(op, l, r) => checks::binary(op, self.powers[l]?, self.powers[r]?),
            // No magnitude follows from a finite check alone.
            Step::Cell { .. } | Step::Capture(_) | Step::Finite(_) => None,
        }
    }

    fn push(&mut self, id: Id, step: Step) -> usize {
        if let Step::Finite(source) = step
            && self.powers[source].is_some()
        {
            // The checked value is bit-identical. Keep the arithmetic and
            // its original order, removing only this redundant guard.
            self.slots.insert(id.get(), source);
            return source;
        }
        let at = self.steps.len();
        self.powers.push(self.power(step));
        self.steps.push(step);
        self.slots.insert(id.get(), at);
        at
    }
    fn operand(&mut self, input: &Input, id: Id) -> Option<usize> {
        if let Some(i) = self.slots.get(&id.get()) {
            return Some(*i);
        }
        (input.layout.ty(id.get()).kind == DOUBLE)
            .then(|| self.push(id, Step::Capture(input.layout.slot(id.get()))))
    }
    fn extend(&mut self, input: &Input, at: usize, item: Id) -> Option<()> {
        let (out, step) = match &input.actions[at] {
            Recipe::Read {
                source,
                index,
                column: Some(column),
                output,
            } => {
                let element = input.layout.ty(source.get()).element().ok()?;
                let kind = CellKind::of(element)?;
                let base = input.layout.slot(source.get());
                if *self.kind.get_or_insert(kind) != kind
                    || *self.matrix.get_or_insert(base) != base
                    || input.layout.ty(index.get()).kind != INDEX
                    // A widened cell can itself be an index. It changes
                    // with the row, so it cannot be bound at loop entry.
                    || (*index != item && self.slots.contains_key(&index.get()))
                {
                    return None;
                }
                let column = u32::try_from(input.bits(*column)?).ok()?.checked_sub(1)?;
                if column >= 32 {
                    return None;
                }
                self.width = self.width.max(column + 1);
                let row = (*index != item).then(|| input.layout.slot(index.get()));
                (*output, Step::Cell { row, column })
            }
            Recipe::None => match input.plan.blocks()[at].action() {
                Action::Scalar(Scalar::None) => return Some(()),
                // Only the exact widening chain from an unsigned cell is
                // transparent. A conversion of an arbitrary ID or an
                // arithmetic result is not a packed floating-point load.
                Action::Scalar(Scalar::Primitive {
                    op: Op::U32ToU64 | Op::U64ToF64,
                    operands,
                    output,
                }) if self.kind == Some(CellKind::U32) => {
                    let &[value] = operands.as_ref() else {
                        return None;
                    };
                    let k = *self.slots.get(&value.get())?;
                    if !matches!(self.steps[k], Step::Cell { .. }) {
                        return None;
                    }
                    self.slots.insert(output.get(), k);
                    return Some(());
                }
                Action::Scalar(Scalar::Primitive {
                    op: Op::F64RequireFinite,
                    operands,
                    output,
                }) => {
                    let &[x] = operands.as_ref() else {
                        return None;
                    };
                    (*output, Step::Finite(self.operand(input, x)?))
                }
                Action::Scalar(Scalar::Primitive {
                    op: op @ (Op::F64Add | Op::F64Sub | Op::F64Mul | Op::F64Div),
                    operands,
                    output,
                }) => {
                    let &[a, b] = operands.as_ref() else {
                        return None;
                    };
                    (
                        *output,
                        Step::Binary(*op, self.operand(input, a)?, self.operand(input, b)?),
                    )
                }
                _ => return None,
            },
            _ => return None,
        };
        self.push(out, step);
        Some(())
    }

    // Sparse index streams hide the dependent row load poorly. Only look
    // ahead in a checked full group. Clamp speculative IDs to a valid row
    // for the hint. The consuming iteration still checks each source ID.
    fn prefetch(
        &self,
        b: &mut FunctionBuilder,
        bound: &Bound,
        (src, width): (Value, IndexWidth),
        index: Value,
        count: Value,
        remaining: Value,
    ) {
        const AHEAD: i64 = 32;
        let issue = b.create_block();
        let resume = b.create_block();
        let enough = b
            .ins()
            .icmp_imm(I::UnsignedGreaterThanOrEqual, remaining, AHEAD + 4);
        let limit = b.ins().ushr_imm(bound.rows, 3);
        let sparse = b.ins().icmp(I::UnsignedLessThan, count, limit);
        let enabled = b.ins().band(enough, sparse);
        b.ins().brif(enabled, issue, &[], resume, &[]);
        b.switch_to_block(issue);
        // The preceding checked group establishes at least one readable row.
        let last = b.ins().iadd_imm(bound.rows, -1);
        let base = width.address(b, src, index);
        for j in 0..4 {
            let id = width.load(b, base, AHEAD + j);
            let row = b.ins().iadd_imm(id, -1);
            let safe = b.ins().umin(row, last);
            let offset = b.ins().imul_imm(safe, self.stride());
            let addr = b.ins().iadd(bound.ptr, offset);
            b.ins().prefetch_read(addr);
        }
        b.ins().jump(resume, &[]);
        b.switch_to_block(resume);
    }

    // The column count is a runtime specialization. Both logical rows and
    // initialized physical storage must admit the complete fixed-width read.
    fn bind(&self, b: &mut FunctionBuilder, words: &Words, miss: Block) -> Bound {
        let base = self.matrix.unwrap();
        let ptr = words.read(b, base);
        let len = words.read(b, base + 1);
        let rows = words.read(b, base + 3);
        let cols = words.read(b, base + 4);
        let width = i64::from(self.width);
        let valid = b.ins().icmp_imm(I::Equal, cols, width);
        check(b, valid, miss);
        let limit = b.ins().udiv_imm(len, width);
        let rows = b.ins().umin(rows, limit);
        let mut fixed: Vec<Option<Value>> = Vec::new();
        let mut addresses = BTreeMap::new();
        for &step in &self.steps {
            let value = match step {
                Step::Cell {
                    row: Some(slot),
                    column,
                } => {
                    let addr = *addresses.entry(slot).or_insert_with(|| {
                        let index = words.read(b, slot);
                        row_address(b, ptr, rows, self.stride(), index, miss)
                    });
                    Some(self.kind.unwrap().load(b, addr, column))
                }
                Step::Cell { row: None, .. } => None,
                Step::Capture(slot) => {
                    let bits = words.read(b, slot);
                    Some(b.ins().bitcast(types::F64, MemFlags::new(), bits))
                }
                Step::Finite(k) => fixed[k].map(|x| finite(b, x, miss)),
                Step::Binary(op, l, r) => match (fixed[l], fixed[r]) {
                    (Some(x), Some(y)) => Some(f64_arithmetic(b, op, x, y)),
                    _ => None,
                },
            };
            fixed.push(value);
        }
        Bound { ptr, rows, fixed }
    }

    fn eval(&self, b: &mut FunctionBuilder, bound: &Bound, item: Value, miss: Block) -> Vec<Value> {
        let addr = row_address(b, bound.ptr, bound.rows, self.stride(), item, miss);
        self.eval_at(b, bound, addr, miss)
    }

    fn eval_at(
        &self,
        b: &mut FunctionBuilder,
        bound: &Bound,
        addr: Value,
        miss: Block,
    ) -> Vec<Value> {
        let mut values = Vec::new();
        for (&step, &fixed) in self.steps.iter().zip(&bound.fixed) {
            let v = fixed.unwrap_or_else(|| match step {
                Step::Cell { column, .. } => self.kind.unwrap().load(b, addr, column),
                Step::Binary(op, l, r) => f64_arithmetic(b, op, values[l], values[r]),
                Step::Finite(k) => finite(b, values[k], miss),
                Step::Capture(_) => unreachable!(),
            });
            values.push(v);
        }
        values
    }
}

struct Bound {
    ptr: Value,
    rows: Value,
    fixed: Vec<Option<Value>>,
}

// A speculative row may fail before a subsequent comparison or divide
// hides the nonfinite value. Replay the original cursor on either lane's
// failure so the ordinary checked path reports the exact source origin.
fn finite(b: &mut FunctionBuilder, value: Value, miss: Block) -> Value {
    let pair = b.func.dfg.value_type(value) == types::F64X2;
    let mask = b.ins().iconst(types::I64, 0x7ff0_0000_0000_0000);
    let (ty, mask) = if pair {
        (types::I64X2, b.ins().splat(types::I64X2, mask))
    } else {
        (types::I64, mask)
    };
    let bits = b.ins().bitcast(ty, MemFlags::new(), value);
    let exp = b.ins().band(bits, mask);
    let bad = b.ins().icmp(I::Equal, exp, mask);
    let any = if pair { b.ins().vany_true(bad) } else { bad };
    let ok = b.ins().icmp_imm(I::Equal, any, 0);
    check(b, ok, miss);
    value
}

fn check(b: &mut FunctionBuilder, ok: Value, miss: Block) {
    let yes = b.create_block();
    b.ins().brif(ok, yes, &[], miss, &[]);
    b.switch_to_block(yes);
}

// A checked unique row has spare capacity for the whole group. A
// rejected index leaves its slot unpublished for the next candidate.
fn put_index(
    b: &mut FunctionBuilder,
    (ptr, width): (Value, IndexWidth),
    len: Value,
    item: Value,
    keep: Value,
) -> Value {
    width.store(b, ptr, len, item);
    let inc = b.ins().uextend(types::I64, keep);
    b.ins().iadd(len, inc)
}

fn row_address(
    b: &mut FunctionBuilder,
    ptr: Value,
    rows: Value,
    stride: i64,
    id: Value,
    miss: Block,
) -> Value {
    let at = b.ins().iadd_imm(id, -1);
    let ok = b.ins().icmp(I::UnsignedLessThan, at, rows);
    check(b, ok, miss);
    let offset = b.ins().imul_imm(at, stride);
    b.ins().iadd(ptr, offset)
}

// Bind fixed partial expressions once per call. An isolated scalar loop keeps
// the cursor, pointers, and invariant coefficients live in registers even in
// a large enclosing state machine.
impl Bound {
    fn call<M: Module, const N: usize>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder,
        inputs: [Value; N],
        emit: impl FnOnce(&mut FunctionBuilder, Bound, [Value; N]),
    ) -> Result<[Value; 2], NativeCompileError> {
        let mut args = vec![self.ptr, self.rows];
        args.extend(inputs);
        args.extend(self.fixed.iter().flatten().copied());
        let mut signature = module.make_signature();
        signature.params = args
            .iter()
            .map(|&v| AbiParam::new(b.func.dfg.value_type(v)))
            .collect();
        signature.returns = vec![AbiParam::new(types::I64); 2];
        let function = module
            .declare_anonymous_function(&signature)
            .map_err(backend)?;
        let mut ctx = module.make_context();
        ctx.func.signature = signature;
        let mut frontend = FunctionBuilderContext::new();
        let mut leaf = FunctionBuilder::new(&mut ctx.func, &mut frontend);
        let entry = leaf.create_block();
        leaf.append_block_params_for_function_params(entry);
        leaf.switch_to_block(entry);
        let params = leaf.block_params(entry).to_vec();
        let mut fixed = params[2 + N..].iter();
        let bound = Bound {
            ptr: params[0],
            rows: params[1],
            fixed: self
                .fixed
                .iter()
                .map(|v| v.map(|_| *fixed.next().unwrap()))
                .collect(),
        };
        emit(&mut leaf, bound, params[2..2 + N].try_into().unwrap());
        leaf.seal_all_blocks();
        leaf.finalize();
        module
            .define_function(function, &mut ctx)
            .map_err(backend)?;
        let func = module.declare_func_in_func(function, b.func);
        let call = b.ins().call(func, &args);
        Ok(b.inst_results(call).try_into().unwrap())
    }
}
