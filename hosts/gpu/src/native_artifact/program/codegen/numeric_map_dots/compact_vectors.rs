//! Ordered vector dots over current views of a private compact phase.
use super::{Context, Dot, paired_terms::{self, Direction}, require};
use super::super::numeric_phase_reductions::{fold_count, source_geometry};
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::program::{
    codegen::numeric_product_epilogues::finite,
    compact::PrivatePhase,
    prepare::{numeric_phase::Fold, readonly_numeric::Proof},
};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeProgramArtifactPlan;
use std::{cell::RefCell, collections::BTreeMap};

pub(in crate::native_artifact::program::codegen) struct OpposingDot {
    dot: Dot,
    geometry: Vec<[u64; 3]>,
    directions: [Direction; 2],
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
        let geometry = fold.arrays.iter().zip(&region.matrices).enumerate().map(|(at, (&root, child))| {
            if child.width != 8 || !dot.operands.iter().any(|operand| operand.matrix == at) {
                return None;
            }
            source_geometry(plan, proof.arrays.get(root)?, child)
        }).collect::<Option<Vec<_>>>()?;
        let [a, c] = &dot.operands;
        let directions = [
            Direction::unit(a, *geometry.get(a.matrix)?)?,
            Direction::unit(c, *geometry.get(c.matrix)?)?,
        ];
        if !matches!(directions, [Direction::Reverse, Direction::Forward] | [Direction::Forward, Direction::Reverse]) {
            return None;
        }
        Some(Self { dot, geometry, directions })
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
        miss: Block,
    ) -> Result<(), NativeCompileError> {
        let source = &fold.source;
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
                    map.post.array == root && map.post.elements == cells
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
        let captures = source.region.captures.iter()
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
        let scalar = source.region.reduction.as_ref()
            .ok_or_else(|| backend("paired phase fold lost its result"))?.scalar;
        let success = b.create_block();
        b.ins().jump(success, &[]);
        b.switch_to_block(arithmetic);
        b.ins().jump(miss, &[]);
        b.switch_to_block(success);
        words.write(b, scalar as usize, bits);
        Ok(())
    }
}
