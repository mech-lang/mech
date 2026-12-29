//! Combine two expansions of adjacent dimensions and their sole pointwise
//! consumer. The first map doubles the row count, the second doubles the
//! plane count. Each phase is proved independently by the range emitter.
//! Only the intermediate length and the second map may use the first result.
use super::*;
use crate::native_artifact::program::compact::collections::Collections;
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeCollectionSource as Input,
    NativeControlLoop as Loop, NativeProgramArtifactPlan as Plan, NativeScalarKind as Kind,
};

pub(in crate::native_artifact::program::compact) struct ExpansionChain<'a> {
    regions: [&'a Region; 2],
    span: u32,
    width: u32,
    expanded_rows: u32,
    planes: u32,
    tail: Tail,
}

impl<'a> ExpansionChain<'a> {
    pub(in crate::native_artifact::program::compact) fn headers(&self) -> [u32; 2] {
        self.regions.map(|r| r.header)
    }

    pub(in crate::native_artifact::program::compact) fn derive(
        prepared: &'a PreparedNativeProgram,
        collections: &'a Collections,
        first: &'a Region,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        reuses: &[Option<MatrixReuse>],
        available: impl Fn(usize) -> bool + Copy,
        resume: impl Fn(usize) -> Option<Block> + Copy,
    ) -> Option<Self> {
        let plan = prepared.plan();
        // Coefficients have to be available before the skipped setup.
        // Only inline literal FP constants in the combined path.
        let axes = |r: &Region| {
            if r.captures.iter().any(|&id| {
                plan.values()[id as usize].scalar_kind() == Some(Kind::F64)
                    && !plan.constants().iter().any(|c| c.value().get() == id)
            }) {
                return None;
            }
            RangeRuns::derive(plan, r)?.expansion_axes()
        };
        let (false, width, span) = axes(first)? else {
            return None;
        };
        let facts = plan.facts();
        let entry = first.header as usize;
        let jump = |site: u32| {
            if plan.activation_boundary() == Some(site) || !available(site as usize) {
                return None;
            }
            let Term::Scalar(Branch::Jump(next)) = plan.blocks()[site as usize].terminator() else {
                return None;
            };
            Some(next)
        };
        let finish = |r: &Region| {
            let c = &plan.collections()[r.collection as usize];
            if c.kind() != ComprehensionKind::Matrix
                || !r.range
                || !r
                    .sites
                    .iter()
                    .all(|&s| plan.activation_boundary() != Some(s) && available(s as usize))
                || jump(r.exit)? != c.finish()
                || !matches!(
                    plan.blocks()[r.exit as usize].action(),
                    Action::Scalar(Scalar::None)
                )
            {
                return None;
            }
            jump(c.finish())
        };
        let mul = |site: u32| {
            let Action::Scalar(Scalar::Primitive {
                op: NativeScalarOp::U64Mul,
                operands,
                output,
            }) = plan.blocks()[site as usize].action()
            else {
                return None;
            };
            Some(([operands[0], operands[1]], *output))
        };
        // Require precisely 0..(length(intermediate) * 2). No other
        // reader may observe the eliminated length or the end bound.
        let following = |begin: u32| {
            let prior = plan.collections()[first.collection as usize].output();
            let Action::CollectionBegin { collection } = *plan.blocks()[begin as usize].action()
            else {
                return None;
            };
            let mut site = jump(begin)?;
            if matches!(
                plan.blocks()[site as usize].action(),
                Action::Scalar(Scalar::None)
            ) {
                site = jump(site)?;
            }
            let length = site;
            let Recipe::Length { source, output } = &actions[site as usize] else {
                return None;
            };
            if *source != prior {
                return None;
            }
            let site = jump(site)?;
            let ([len, two], size) = mul(site)?;
            if len != *output
                || facts.read_roles(len).ok()? != [Read::Action(site)]
                || !plan.constants().iter().any(|c| {
                    c.value() == two && matches!(c.constant().data(), mech_core::ValueData::U64(2))
                })
            {
                return None;
            }
            let site = jump(site)?;
            let Action::PrepareU64Range { iteration } = *plan.blocks()[site as usize].action()
            else {
                return None;
            };
            let Loop::Collection(generator) = &plan.iterations()[iteration as usize] else {
                return None;
            };
            let Input::U64Range(range) = generator.source() else {
                return None;
            };
            let [lo, hi] = *range.operands();
            if range.template().primitive() != Primitive::RangeExclusive
                || hi != size
                || !plan.constants().iter().any(|c| {
                    c.value() == lo && matches!(c.constant().data(), mech_core::ValueData::U64(0))
                })
                || facts.read_roles(size).ok()? != [Read::Action(site)]
            {
                return None;
            }
            let init = jump(site)?;
            if !matches!(
                *plan.blocks()[init as usize].action(),
                Action::Initialize { iteration: id } if id == iteration
            ) {
                return None;
            }
            let header = jump(init)?;
            let r = collections.linear_region(prepared, header as usize, iteration)?;
            if r.collection != collection
                || r.iteration != iteration
                || r.header != header
                || r.matrices.len() != 1
                || r.matrices[0].value != prior.get()
                || !facts.read_roles(prior).ok()?.iter().all(|role| {
                    matches!(role, Read::Action(s) if *s == length || r.reads.iter().any(|read| read.site == *s))
                })
            {
                return None;
            }
            Some(r)
        };
        // The next stride is width * expanded_rows, its period is
        // planes * stride. The dynamic checks below connect these products
        // to the first map's actual period and input extent.
        let site = finish(first)?;
        let ([a, d], plane) = mul(site)?;
        let expanded_rows = if a.get() == width {
            d
        } else if d.get() == width {
            a
        } else {
            return None;
        };
        let product = jump(site)?;
        let ([planes, step], volume) = mul(product)?;
        let second = following(jump(product)?)?;
        if step != plane || axes(second)? != (false, plane.get(), volume.get()) {
            return None;
        }
        for (v, outside) in [(plane, Some(product)), (volume, None)] {
            if facts.read_roles(v).ok()?.iter().any(
                |role| !matches!(role, Read::Action(s) if Some(*s) == outside || second.sites.contains(s)),
            ) {
                return None;
            }
        }
        for v in [planes, expanded_rows] {
            if facts.definition_sites(v.get()).ok()?.iter().any(|def| {
                def.site()
                    .is_some_and(|s| facts.strictly_dominates(s, first.header).ok() != Some(true))
            }) {
                return None;
            }
        }
        // Keep the producer's inputs live until the private result is
        // complete. Rebuild the retirement list over the entire bypass.
        let consumer = finish(second)?;
        let exit = jump(consumer)? as usize;
        let mut tail = Tail::derive(
            prepared, second, actions, layout, owners, reuses, available, resume,
        )?;
        if tail.reuse.is_some()
            || !owners.live_at_entry(entry, layout.slot(tail.peer.get()) + ARRAY_OWNER)
            || owners.live_at_entry(entry, tail.output + ARRAY_OWNER)
            || [first, second]
                .iter()
                .any(|r| owners.live_at_entry(exit, layout.slot(r.output) + ARRAY_OWNER))
        {
            return None;
        }
        tail.retire = owners.retire_bypass(entry, exit, &[tail.output + ARRAY_OWNER]);
        Some(Self {
            regions: [first, second],
            span,
            width,
            expanded_rows: expanded_rows.get(),
            planes: planes.get(),
            tail,
        })
    }

    pub(in crate::native_artifact::program::compact) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        plan: &Plan,
        layout: &Layout,
        words: &Words,
        arrays: &Arrays,
        first: Value,
        count: Value,
        [base, len, rows, cols]: [Value; 4],
        element: &Type,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let decline = b.create_block();
        b.append_block_param(decline, types::I64);
        b.set_cold_block(decline);
        let failed = b.create_block();
        b.set_cold_block(failed);
        let straight = b.create_block();
        let input = &self.regions[0].matrices[0];
        use crate::native_artifact::program::codegen::numeric_map;
        numeric_map::guard_matrix_view(
            b,
            plan.values()[input.value as usize].definition().body(),
            input.width,
            [base, len, rows, cols],
            straight,
        );
        let span = words.read(b, layout.slot(self.span));
        let width = words.read(b, layout.slot(self.width));
        let expanded = words.read(b, layout.slot(self.expanded_rows));
        let planes = words.read(b, layout.slot(self.planes));
        // Three bounded factors leave space for both doublings and byte
        // offsets in a signed address. Each input row contains whole pairs.
        for (v, min) in [(width, 2), (expanded, 2), (planes, 1)] {
            let nonempty = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, v, min);
            guard(b, nonempty, decline, INVALID);
            let fits = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, v, 1 << 18);
            guard(b, fits, decline, INVALID);
        }
        for (v, k) in [(first, 0), (rows, 1)] {
            let same = b.ins().icmp_imm(IntCC::Equal, v, k);
            guard(b, same, decline, INVALID);
        }
        let dims = b.ins().bor(width, expanded);
        let odd = b.ins().band_imm(dims, 1);
        let even = b.ins().icmp_imm(IntCC::Equal, odd, 0);
        guard(b, even, decline, INVALID);
        let stride = b.ins().imul(width, expanded);
        let half = b.ins().ushr_imm(stride, 1);
        let size = b.ins().imul(half, planes);
        let pairs = b.ins().imul_imm(size, 2);
        for (v, w) in [(span, half), (len, size), (count, pairs)] {
            let same = b.ins().icmp(IntCC::Equal, v, w);
            guard(b, same, decline, INVALID);
        }
        let intermediate = &self.regions[1].matrices[0];
        let schema = plan.values()[intermediate.value as usize]
            .definition()
            .body();
        if let Some([_, rows, cols]) = numeric_map::fixed_geometry(schema) {
            let one = b.ins().iconst(types::I64, 1);
            for (v, k) in [(one, rows), (count, cols)] {
                let matches = b.ins().icmp_imm(IntCC::Equal, v, k as i64);
                guard(b, matches, decline, INVALID);
            }
        }
        let cells = b.ins().imul_imm(size, 4);
        let (peer, mut result) = self.tail.bind(
            b,
            words,
            layout,
            arrays,
            element,
            &[],
            &BTreeMap::new(),
            first,
            cells,
            decline,
        )?;
        let runs = self
            .regions
            .map(|r| RangeRuns::derive(plan, r).expect("proved expansion"));
        RangeRuns::expand_pair(b, runs, width, half, len, base, result[0], peer, failed);
        result[1] = cells;
        result[4] = cells;
        self.tail.publish(b, words, arrays, &result, error);
        // An exceptional final word needs source-order NaN selection.
        // Discard only this unpublished output and retry the ordinary maps.
        b.switch_to_block(failed);
        arrays.free_private(b, result[5], error);
        let invalid = b.ins().iconst(types::I64, INVALID as i64);
        b.ins().jump(decline, &[invalid.into()]);
        b.switch_to_block(decline);
        b.ins().jump(straight, &[]);
        b.switch_to_block(straight);
        Ok(())
    }
}
