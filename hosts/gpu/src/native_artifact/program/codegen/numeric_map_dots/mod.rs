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
struct DirectPair<'a> {
    matrices: [usize; 2],
    lines: [streams::DirectLine<'a>; 2],
}

impl<'a> DirectPair<'a> {
    fn derive(dot: &'a Dot) -> Option<Self> {
        use streams::DirectLine;
        let ([Some(left @ DirectLine::Row(_)), Some(right @ DirectLine::Column(_))]
        | [Some(left @ DirectLine::Column(_)), Some(right @ DirectLine::Row(_))]) =
            dot.operands.each_ref().map(DirectLine::derive)
        else {
            return None;
        };
        Some(Self {
            matrices: dot.operands.each_ref().map(|operand| operand.matrix),
            lines: [left, right],
        })
    }

    fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        context: &Context<'_>,
        [left, right]: [[Value; 4]; 2],
        start: Value,
        count: Value,
    ) -> Result<(Value, Option<super::numeric_transaction::LoopBound>), NativeCompileError> {
        let left = self.lines[0].prepare(b, context, left, start, count)?;
        let right = self.lines[1].prepare(b, context, right, start, count)?;
        let maximum = context.maximum;
        Ok(if cfg!(target_arch = "aarch64") && maximum.is_none_or(|maximum| maximum >= 4) {
            numeric_dot_core::emit_grouped_dot(b, [left, right], count, maximum)
        } else {
            numeric_dot_core::emit_carried_dot(b, [left, right], count, maximum)
        })
    }
}

/// Produce the scalar directly when the enclosing private phase owns the
/// admitted matrix spans. A miss replays that phase from its original inputs.
pub(super) fn emit_private_mixed_fold(
    b: &mut FunctionBuilder<'_>,
    words: &crate::native_artifact::codegen::common::ssa_words::Words,
    shadow: usize,
    plan: &Plan,
    proof: &crate::native_artifact::program::prepare::readonly_numeric::Proof,
    fold: &crate::native_artifact::program::prepare::numeric_phase::Fold,
    banks: &super::numeric_phase_reductions::BankViews,
    miss: Block,
) -> Result<Option<(usize, Value)>, NativeCompileError> {
    use super::numeric_phase_reductions::{child_views, fold_count};

    let source = &fold.source;
    let Some(dot) = Dot::derive(plan, &source.region, None) else {
        return Ok(None);
    };
    let Some(pair) = DirectPair::derive(&dot) else {
        return Ok(None);
    };
    let (_, admitted) = child_views(
        b, words, shadow, plan, proof, &fold.arrays, &source.region.matrices, None, Some(banks),
    )?;
    let [Some(left), Some(right)] = pair.matrices.map(|index| {
        admitted.iter().find(|view| view.index == index).copied()
    }) else {
        return Ok(None);
    };
    let first = words.read(b, source.first as usize);
    let last = words.read(b, source.last as usize);
    let count = fold_count(b, source, first, last, miss);
    let captures = source.region.captures.iter().map(|&value| {
        (value, words.read(b, value as usize))
    }).collect();
    let arithmetic = b.create_block();
    b.append_block_param(arithmetic, types::I64);
    let done = b.create_block();
    let context = Context {
        plan, captures: &captures, slow: miss, arithmetic, maximum: None,
        loops: std::cell::RefCell::new(Vec::new()),
    };
    let views = [left, right].map(|view| {
        let (pointer, cells, rows, columns) = view.words();
        [pointer, cells, rows, columns]
    });
    let (value, _) = pair.emit(b, &context, views, first, count)?;
    super::numeric_product_epilogues::finite(b, value, false, miss);
    b.ins().jump(done, &[]);
    b.switch_to_block(arithmetic);
    b.ins().jump(miss, &[]);
    b.switch_to_block(done);
    let output = source.region.reduction.as_ref()
        .ok_or_else(|| backend("phase fold lost extraction"))?.scalar as usize;
    Ok(Some((output, b.ins().bitcast(types::I64, MemFlags::new(), value))))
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
            let view = |(pointer, cells, rows, columns)| [pointer, cells, rows, columns];
            if let Some(pair) = DirectPair::derive(&dot) {
                let views = pair.matrices.map(|index| view(matrices[index]));
                let (sum, audited) = pair.emit(b, &context, views, start, count)?;
                context.loops.borrow_mut().extend(audited);
                sum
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
