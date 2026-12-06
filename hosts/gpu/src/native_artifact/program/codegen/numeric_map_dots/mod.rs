//! Source-closed ordered dots over current immutable map loans. All guards
//! precede stream loads; a decline resumes the original checked source DAG.
use super::numeric_dot_core::{self, Stream};
use crate::native_artifact::program::{
    prepare::numeric_maps::{
        Region,
        dots::{Batch, Dot, Expr, Index, Operand, Predicate},
    },
    runtime::NativeNumericMapFrame as Frame,
};
use crate::native_artifact::{
    NativeCompileError,
    compiler::{backend, primitive},
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeProgramArtifactPlan as Plan;
use std::{collections::BTreeMap, mem::offset_of};
mod batch;
pub(super) mod cells;
mod compact_vectors;
pub(super) use compact_vectors::{OpposingDot, ReflectedDotCarry, ReflectedDotUpdate};
pub(in crate::native_artifact) use compact_vectors::ReflectedPrefix;
pub(super) use cells::SameCell;
pub(super) mod paired_terms;
pub(in crate::native_artifact::program) mod row_selection;
mod streams;
mod windows;

fn require(b: &mut FunctionBuilder<'_>, good: Value, slow: Block) {
    let next = b.create_block();
    b.ins().brif(good, next, &[], slow, &[]);
    b.switch_to_block(next);
}
struct Context<'a> {
    plan: &'a Plan,
    captures: &'a BTreeMap<u32, Value>,
    slow: Block,
    arithmetic: Block,
    /// Exact caller-guarded outer count, only while auditing a phase action.
    maximum: Option<u64>,
    loops: std::cell::RefCell<Vec<super::numeric_transaction::LoopBound>>,
}
impl Context<'_> {
    fn word(&self, b: &mut FunctionBuilder<'_>, id: u32) -> Result<Value, NativeCompileError> {
        if let Some(&value) = self.captures.get(&id) {
            return Ok(value);
        }
        if let Some(value) = self.plan.constants().iter().find(|c| c.value().get() == id) {
            if let mech_core::ValueData::U64(n) = value.constant().data() {
                return Ok(b.ins().iconst(types::I64, *n as i64));
            }
        }
        Err(backend("ordered source dot lost invariant word"))
    }
}
fn finish(b: &mut FunctionBuilder<'_>, frame: Value, count: Value, complete: Block) {
    b.ins().store(
        MemFlags::new(),
        count,
        frame,
        offset_of!(Frame, next) as i32,
    );
    b.ins().jump(complete, &[]);
}
/// Emits a fast branch only when the exact source closes over an admitted dot
/// or independent-output parent. The current block on return is the old DAG.
pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    region: &Region,
    plan: &Plan,
    captures: &BTreeMap<u32, Value>,
    matrices: &[(Value, Value, Value, Value)],
    start: Value,
    count: Value,
    output: Value,
    complete: Block,
) -> Result<(), NativeCompileError> {
    emit_inner(
        b, frame, region, plan, captures, matrices, start, count, output, complete, None, &[],
    )
    .map(|_| ())
}
pub(super) fn emit_recorded(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    region: &Region,
    plan: &Plan,
    captures: &BTreeMap<u32, Value>,
    matrices: &[(Value, Value, Value, Value)],
    start: Value,
    count: Value,
    output: Value,
    complete: Block,
    maximum: u64,
    admitted: &[super::numeric_phase_reductions::AdmittedView],
) -> Result<Vec<super::numeric_transaction::LoopBound>, NativeCompileError> {
    emit_inner(
        b,
        frame,
        region,
        plan,
        captures,
        matrices,
        start,
        count,
        output,
        complete,
        Some(maximum),
        admitted,
    )
}
fn emit_inner(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    region: &Region,
    plan: &Plan,
    captures: &BTreeMap<u32, Value>,
    matrices: &[(Value, Value, Value, Value)],
    start: Value,
    count: Value,
    output: Value,
    complete: Block,
    maximum: Option<u64>,
    admitted: &[super::numeric_phase_reductions::AdmittedView],
) -> Result<Vec<super::numeric_transaction::LoopBound>, NativeCompileError> {
    let dot = Dot::derive(plan, region, None);
    let batch = if dot.is_none() {
        Batch::derive(plan, region)
    } else {
        None
    };
    if dot.is_none() && batch.is_none() {
        return Ok(Vec::new());
    }
    let slow = b.create_block();
    let arithmetic = b.create_block();
    b.append_block_param(arithmetic, types::I64);
    let context = Context {
        plan,
        captures,
        slow,
        arithmetic,
        maximum,
        loops: std::cell::RefCell::new(Vec::new()),
    };
    let empty = b.ins().icmp_imm(IntCC::Equal, count, 0);
    let work = b.create_block();
    let done = b.create_block();
    b.ins().brif(empty, done, &[], work, &[]);
    b.switch_to_block(work);
    if let Some(dot) = dot {
        let unit_steps = dot.operands.each_ref().map(|operand| {
            let view = admitted.iter().find(|view| view.index == operand.matrix)?;
            paired_terms::Direction::unit(operand, view.geometry)
        });
        let result = if let (Some(maximum), [Some(left), Some(right)]) = (maximum, unit_steps)
            && maximum >= 2
        {
            let [a, c] = &dot.operands;
            let (ap, an, _, _) = matrices[a.matrix];
            let (cp, cn, _, _) = matrices[c.matrix];
            let ap = paired_terms::first_pointer(b, &context, a, ap, an, start, count)?;
            let cp = paired_terms::first_pointer(b, &context, c, cp, cn, start, count)?;
            let (value, loop_) = paired_terms::emit(b, [(ap, left), (cp, right)], count, maximum);
            context.loops.borrow_mut().push(loop_);
            value
        } else {
            use streams::DirectLine;

            let view = |(pointer, cells, rows, columns)| [pointer, cells, rows, columns];
            let lines = dot.operands.each_ref().map(DirectLine::derive);
            if let [
                Some(first_line @ DirectLine::Row(_)),
                Some(second_line @ DirectLine::Column(_)),
            ] | [
                Some(first_line @ DirectLine::Column(_)),
                Some(second_line @ DirectLine::Row(_)),
            ] = lines
            {
                let [left, right] = &dot.operands;
                let first = view(matrices[left.matrix]);
                let second = view(matrices[right.matrix]);
                let a = first_line.prepare(b, &context, first, start, count)?;
                let c = second_line.prepare(b, &context, second, start, count)?;
                if cfg!(target_arch = "aarch64") && maximum.is_none_or(|maximum| maximum >= 4) {
                    let (sum, audited) = numeric_dot_core::emit_grouped_dot(b, [a, c], count, maximum);
                    context.loops.borrow_mut().extend(audited);
                    sum
                } else {
                    let (sum, audited) = numeric_dot_core::emit_carried_dot(b, [a, c], count, maximum);
                    context.loops.borrow_mut().extend(audited);
                    sum
                }
            } else {
                let mut streams = Vec::new();
                for operand in &dot.operands {
                    let prepared = streams::prepare(
                        b, &context, operand, view(matrices[operand.matrix]), start, count, None,
                    )?;
                    streams.push(prepared.stream(b, None, false));
                }
                if let Some(maximum) = maximum {
                    let (values, loops) = numeric_dot_core::emit_recorded(
                        b, &streams[..1], streams[1], count, false, maximum,
                    );
                    context.loops.borrow_mut().extend(loops);
                    values[0]
                } else {
                    numeric_dot_core::emit(b, &streams[..1], streams[1], count, false)[0]
                }
            }
        };
        super::numeric_product_epilogues::finite(b, result, false, slow);
        let word = b.ins().bitcast(types::I64, MemFlags::new(), result);
        b.ins()
            .store(MemFlags::new(), word, frame, offset_of!(Frame, fold) as i32);
    } else if let Some(batch) = batch {
        batch::emit(b, &context, &batch, region, matrices, start, count, output)?;
    }
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
    finish(b, frame, count, complete);
    b.switch_to_block(arithmetic);
    b.ins().jump(slow, &[]);
    b.switch_to_block(slow);
    Ok(context.loops.into_inner())
}
