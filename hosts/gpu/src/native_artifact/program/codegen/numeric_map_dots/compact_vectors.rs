//! Ordered vector dots over current views of a private compact phase.
use super::super::numeric_phase_reductions::{fold_count, source_geometry};
use super::{
    Context, Dot, Expr,
    paired_terms::{self, Direction},
    require,
};
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::program::{
    codegen::numeric_product_epilogues::finite,
    compact::PrivatePhase,
    prepare::{
        numeric_phase::{Fold, post_write::PostWrite},
        readonly_numeric::{Operation, Proof},
    },
};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, Variable};
use mech_engine::native_artifact::{NativeProgramArtifactPlan, NativeScalarOp};
use std::{cell::RefCell, collections::BTreeMap};

pub(in crate::native_artifact::program::codegen) struct OpposingDot {
    dot: Dot,
    geometry: Vec<[u64; 3]>,
    directions: [Direction; 2],
}

/// The range 1..cutoff addresses the same nonempty prefix in both views,
/// in opposite directions. The caller has admitted both full spans and
/// keeps their geometry stable through the reflected phase.
#[derive(serde::Serialize)]
pub(in crate::native_artifact) struct ReflectedPrefix {
    site: u32,
    cutoff: u32,
    forward: usize,
    capture: usize,
    capture_shape: [u64; 3],
    maximum: u64,
    capture_first: bool,
}

/// Ordered work from the most recent update of the same private bank.
pub(in crate::native_artifact::program::codegen) struct ReflectedDotCarry {
    cutoff: Option<Variable>,
    count: Variable,
    sum: Variable,
}

pub(in crate::native_artifact::program::codegen) struct ReflectedDotUpdate<'a> {
    pub carry: &'a ReflectedDotCarry,
    pub capture: Value,
    pub capture_first: bool,
}

impl ReflectedDotCarry {
    pub fn new(b: &mut FunctionBuilder<'_>, carries_prefix: bool) -> Self {
        let cutoff = (!carries_prefix).then(|| b.declare_var(types::I64));
        let count = b.declare_var(types::I64);
        let sum = b.declare_var(types::F64);
        let empty = b.ins().iconst(types::I64, 0);
        let zero = b.ins().f64const(0.0);
        if let Some(cutoff) = cutoff {
            b.def_var(cutoff, empty);
        }
        b.def_var(count, empty);
        b.def_var(sum, zero);
        Self { cutoff, count, sum }
    }

    pub fn record(&self, b: &mut FunctionBuilder<'_>, update: Value, count: Value, sum: Value) {
        if let Some(cutoff) = self.cutoff {
            let next = b.ins().iadd_imm(update, 1);
            b.def_var(cutoff, next);
        }
        b.def_var(self.count, count);
        b.def_var(self.sum, sum);
    }

    fn seed(&self, b: &mut FunctionBuilder<'_>, cutoff: Value) -> (Value, Value) {
        let count = b.use_var(self.count);
        let sum = b.use_var(self.sum);
        let Some(previous) = self.cutoff else {
            return (count, sum);
        };
        let expected = b.use_var(previous);
        let matches = b.ins().icmp(IntCC::Equal, cutoff, expected);
        let empty = b.ins().iconst(types::I64, 0);
        let zero = b.ins().f64const(0.0);
        let count = b.ins().select(matches, count, empty);
        let sum = b.ins().select(matches, sum, zero);
        (count, sum)
    }
}

impl ReflectedPrefix {
    pub fn derive(
        plan: &NativeProgramArtifactPlan,
        proof: &Proof,
        post: &PostWrite,
    ) -> Option<Self> {
        proof.actions.iter().find_map(|(site, action)| {
            let Operation::Reduce { fold } = action else {
                return None;
            };
            if *site != fold.source.entry as usize || !fold.source.is_unit_prefix(plan) {
                return None;
            }
            let dot = OpposingDot::derive(plan, proof, fold)?;
            let capture_first = matches!(dot.directions[0], Direction::Reverse);
            let forward = &dot.dot.operands[usize::from(capture_first)];
            let capture = &dot.dot.operands[usize::from(!capture_first)];
            let [forward_index] = forward.indices.as_slice() else {
                return None;
            };
            let [capture_index] = capture.indices.as_slice() else {
                return None;
            };
            if forward_index.expr != Expr::Coordinate(0) {
                return None;
            }
            let Expr::Binary {
                op: NativeScalarOp::U64Sub,
                left,
                right,
            } = &capture_index.expr
            else {
                return None;
            };
            if left.expr != Expr::Capture(fold.source.last) || right.expr != Expr::Coordinate(0) {
                return None;
            }
            let forward_shape = dot.geometry[forward.matrix];
            let capture_shape = dot.geometry[capture.matrix];
            let forward = fold.arrays[forward.matrix];
            let capture = fold.arrays[capture.matrix];
            if forward != post.array
                || forward_shape != [post.elements, post.extents[0], post.extents[1]]
                || !proof.arrays[capture].immutable_capture()
            {
                return None;
            }
            let maximum = fold
                .source
                .maximum
                .min(forward_shape[0])
                .min(capture_shape[0]);
            (maximum != 0).then_some(Self {
                site: fold.source.entry,
                cutoff: fold.source.last,
                forward,
                capture,
                capture_shape,
                maximum,
                capture_first,
            })
        })
    }

    pub fn capture_span(&self, root: usize) -> Option<[u64; 3]> {
        (root == self.capture).then_some(self.capture_shape)
    }

    pub fn continuation_span(&self) -> (usize, u32, usize, u64, u64) {
        (
            self.site as usize,
            self.cutoff,
            self.capture,
            self.capture_shape[0],
            self.maximum,
        )
    }

    pub fn require_cutoff(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        maximum: u64,
        miss: Block,
    ) -> Value {
        let cutoff = words.read(b, self.cutoff as usize);
        let ordinal = b.ins().iadd_imm(cutoff, -2);
        let in_span = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, ordinal, maximum as i64);
        require(b, in_span, miss);
        ordinal
    }

    /// The update and dot use the same cutoff and exclusive bank. The full
    /// capture span also covers the forwarded terms of cutoff + 1.
    pub fn can_forward(&self, post: &PostWrite, map_cutoff: u32) -> bool {
        self.cutoff == map_cutoff && self.forward == post.array && self.maximum >= post.elements
    }

    pub(in crate::native_artifact::program::codegen) fn update<'a>(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        carry: &'a ReflectedDotCarry,
    ) -> ReflectedDotUpdate<'a> {
        let capture = words.read(b, shadow + proof.view(self.capture));
        ReflectedDotUpdate {
            carry,
            capture,
            capture_first: self.capture_first,
        }
    }

    fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        admitted_ordinal: Option<Value>,
        carried: Option<&ReflectedDotCarry>,
        miss: Block,
    ) -> Value {
        let cutoff = words.read(b, self.cutoff as usize);
        // Excludes cutoff <= 1 and proves both one-based endpoints. The
        // reverse stream starts at index cutoff - 1, or byte (cutoff - 2)*8.
        let ordinal =
            admitted_ordinal.unwrap_or_else(|| self.require_cutoff(b, words, self.maximum, miss));
        let count = b.ins().iadd_imm(ordinal, 1);
        let forward = words.read(b, shadow + proof.view(self.forward));
        let capture = words.read(b, shadow + proof.view(self.capture));
        let (forward, ordinal, count, seed) = if let Some(carry) = carried {
            let (skip, sum) = carry.seed(b, cutoff);
            let advance = b.ins().imul_imm(skip, 8);
            let forward = b.ins().iadd(forward, advance);
            let backward = b.ins().isub(ordinal, skip);
            let remaining = b.ins().isub(count, skip);
            (forward, backward, remaining, Some(sum))
        } else {
            (forward, ordinal, count, None)
        };
        let offset = b.ins().imul_imm(ordinal, 8);
        let backward = b.ins().iadd(capture, offset);
        let mut streams = [
            (forward, Direction::Forward),
            (backward, Direction::Reverse),
        ];
        if self.capture_first {
            streams.swap(0, 1);
        }
        if let Some(seed) = seed {
            paired_terms::emit_ordered_from(b, streams, count, seed)
        } else {
            paired_terms::emit_ordered(b, streams, count)
        }
    }
}

impl OpposingDot {
    pub(in crate::native_artifact::program::codegen) fn derive(
        plan: &NativeProgramArtifactPlan,
        proof: &Proof,
        fold: &Fold,
    ) -> Option<Self> {
        let region = &fold.source.region;
        if fold.source.maximum < 2 || fold.arrays.len() != region.matrices.len() {
            return None;
        }
        let dot = Dot::derive(plan, region, None)?;
        let geometry = fold
            .arrays
            .iter()
            .zip(&region.matrices)
            .enumerate()
            .map(|(at, (&root, child))| {
                if child.width != 8 || !dot.operands.iter().any(|operand| operand.matrix == at) {
                    return None;
                }
                source_geometry(plan, proof.arrays.get(root)?, child)
            })
            .collect::<Option<Vec<_>>>()?;
        let [a, c] = &dot.operands;
        let directions = [
            Direction::unit(a, *geometry.get(a.matrix)?)?,
            Direction::unit(c, *geometry.get(c.matrix)?)?,
        ];
        if !matches!(
            directions,
            [Direction::Reverse, Direction::Forward] | [Direction::Forward, Direction::Reverse]
        ) {
            return None;
        }
        Some(Self {
            dot,
            geometry,
            directions,
        })
    }

    pub(in crate::native_artifact::program::codegen) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        plan: &NativeProgramArtifactPlan,
        proof: &Proof,
        fold: &Fold,
        private: &PrivatePhase,
        admitted_ordinal: Option<Value>,
        carried: Option<&ReflectedDotCarry>,
        miss: Block,
    ) -> Result<(), NativeCompileError> {
        let source = &fold.source;
        let scalar = source
            .region
            .reduction
            .as_ref()
            .ok_or_else(|| backend("paired phase fold lost its result"))?
            .scalar;
        if let Some(prefix) = private
            .reflected
            .as_ref()
            .and_then(|map| map.prefix.as_ref())
            .filter(|prefix| private.shadow.is_none() && prefix.site == source.entry)
        {
            let value = prefix.emit(b, words, shadow, proof, admitted_ordinal, carried, miss);
            finite(b, value, false, miss);
            let bits = b.ins().bitcast(types::I64, MemFlags::new(), value);
            words.write(b, scalar as usize, bits);
            return Ok(());
        }
        let start = words.read(b, source.first as usize);
        let last = words.read(b, source.last as usize);
        let count = fold_count(b, source, start, last, miss);
        let mut views = Vec::<(Value, Value)>::new();
        for (&root, &shape) in fold.arrays.iter().zip(&self.geometry) {
            let [cells, rows, columns] = shape;
            let home = shadow + proof.view(root);
            let pointer = words.read(b, home);
            // Reflected writes update the exact bank admitted by the caller.
            // Other operands retain their own current descriptor checks.
            let reflected = private.shadow.is_none()
                && private.reflected.as_ref().is_some_and(|map| {
                    map.post.array == root
                        && map.post.elements == cells
                        && map.post.extents == [rows, columns]
                });
            if !reflected && !private.admits_row_fold_span(proof, root, shape) {
                for (lane, expected) in [(1, cells), (2, rows), (3, columns)] {
                    let actual = words.read(b, home + lane);
                    let exact = b.ins().icmp_imm(IntCC::Equal, actual, expected as i64);
                    require(b, exact, miss);
                }
                let live = b.ins().icmp_imm(IntCC::NotEqual, pointer, 0);
                require(b, live, miss);
                let bytes = b.ins().iconst(types::I64, (cells * 8) as i64);
                let (_, overflow) = b.ins().uadd_overflow(pointer, bytes);
                let spans = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                require(b, spans, miss);
            }
            let cells = b.ins().iconst(types::I64, cells as i64);
            views.push((pointer, cells));
        }
        let captures = source
            .region
            .captures
            .iter()
            .map(|&id| (id, words.read(b, id as usize)))
            .collect::<BTreeMap<_, _>>();
        let arithmetic = b.create_block();
        b.append_block_param(arithmetic, types::I64);
        b.set_cold_block(arithmetic);
        let context = Context {
            plan,
            captures: &captures,
            slow: miss,
            arithmetic,
            maximum: None,
            loops: RefCell::default(),
        };
        let [a, c] = &self.dot.operands;
        let (ap, an) = views[a.matrix];
        let (cp, cn) = views[c.matrix];
        let left = paired_terms::first_pointer(b, &context, a, ap, an, start, count)?;
        let right = paired_terms::first_pointer(b, &context, c, cp, cn, start, count)?;
        let [left_step, right_step] = self.directions;
        let value = paired_terms::emit_ordered(b, [(left, left_step), (right, right_step)], count);
        finite(b, value, false, miss);
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), value);
        let success = b.create_block();
        b.ins().jump(success, &[]);
        b.switch_to_block(arithmetic);
        b.ins().jump(miss, &[]);
        b.switch_to_block(success);
        words.write(b, scalar as usize, bits);
        Ok(())
    }
}
