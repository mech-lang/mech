//! A committed residual can carry a finite suffix bound through its own source latch.
//! Only an identity descriptor pack and a read-only path to the next projection qualify.
use super::super::recipes::Recipe;
use super::*;
use mech_engine::native_artifact::{
    NativeAggregateWord as Word, NativeCollectionPrimitive as Primitive, NativeCollectionSource,
    NativeControlLoop, NativeMatchAction as Scalar, NativeScalarAggregateAction as Aggregate,
};

/// Collect the entire incoming slice, including side paths and collection backedges.
/// Each path must originate at the same header. Never follow a predecessor across it.
fn incoming(
    parents: &[Vec<usize>],
    start: usize,
    header: usize,
    entry: usize,
) -> Option<BTreeSet<usize>> {
    let mut seen = BTreeSet::new();
    let mut work = vec![start];
    while let Some(site) = work.pop() {
        if !seen.insert(site) || site == header {
            continue;
        }
        if site == entry || parents[site].is_empty() {
            return None;
        }
        work.extend(parents[site].iter().copied());
    }
    seen.contains(&header).then_some(seen)
}

fn descriptor_survives(
    actions: &[Recipe],
    flow: &Flow,
    post: &[usize],
    next: u32,
    field: usize,
    result: u32,
) -> bool {
    (0..6).all(|lane| {
        let mut current = (next, field + lane);
        for &site in post.iter().rev() {
            if !flow.defs[site].contains(&current.0) {
                continue;
            }
            match &actions[site] {
                Recipe::Aggregate(Aggregate::Copy { source, .. }) => current.0 = source.get(),
                Recipe::Aggregate(Aggregate::Pack { words, .. }) => {
                    let Some(Word::Field(source, word)) = words.get(current.1) else {
                        return false;
                    };
                    current = (source.get(), *word);
                }
                _ => return false,
            }
        }
        current == (result, lane)
    })
}

impl Transition<'_> {
    pub(in super::super) fn carried_bound(
        &self,
        prepared: &PreparedNativeProgram,
        flow: &Flow,
        actions: &[Recipe],
    ) -> bool {
        self.prove_carried_bound(prepared, flow, actions).is_some()
    }
    fn prove_carried_bound(
        &self,
        prepared: &PreparedNativeProgram,
        flow: &Flow,
        actions: &[Recipe],
    ) -> Option<()> {
        let plan = prepared.plan();
        let preceding = self.preceding.as_ref()?;
        let start = preceding.source.source.entry as usize;
        let data = self
            .outputs
            .iter()
            .find(|o| o.map.target == self.group.data)?;
        let tail = plan.iterations().iter().find_map(|i| match i {
            NativeControlLoop::Tail(t) if t.header() as usize == self.outer => Some(t),
            _ => None,
        })?;
        let header = self.outer;
        let latch = tail.latch() as usize;
        let mut parents = vec![Vec::new(); flow.successors.len()];
        for (site, successors) in flow.successors.iter().enumerate() {
            if flow.reachable[site] {
                for &to in successors {
                    parents[to].push(site);
                }
            }
        }
        if flow.successors[latch] != [header]
            || parents[header]
                .iter()
                .any(|&s| s != latch && s != tail.initialize() as usize)
            || parents[self.exit].iter().any(|s| !self.sites.contains(s))
        {
            return None;
        }

        // After successful publication the only continuation is an exact descriptor
        // pack, the latch and the header. No branch can inject a different epoch.
        let mut post = Vec::new();
        let mut site = self.exit;
        while site != latch {
            if post.contains(&site) || plan.activation_boundary() == Some(site as u32) {
                return None;
            }
            match (&actions[site], plan.blocks()[site].action()) {
                (Recipe::Aggregate(Aggregate::Pack { .. } | Aggregate::Copy { .. }), _)
                | (Recipe::None, Action::Scalar(Scalar::None | Scalar::Primitive { .. })) => {}
                _ => return None,
            }
            post.push(site);
            let [next] = flow.successors[site].as_slice() else {
                return None;
            };
            site = *next;
        }

        // The ordinary source and compact descriptor projection must name the same
        // tagged field. Reject ambiguous definitions and any prefix bypassing it.
        let prefix = incoming(&parents, start, header, flow.entry)?;
        let mut definitions = flow
            .defs
            .iter()
            .enumerate()
            .filter(|(_, defs)| defs.contains(&data.old));
        let (projection, _) = definitions.next()?;
        let Recipe::Aggregate(Aggregate::Project { source, offset, .. }) = &actions[projection]
        else {
            return None;
        };
        if definitions.next().is_some()
            || *source != tail.carrier()
            || !prefix.contains(&projection)
            || !descriptor_survives(
                actions,
                flow,
                &post,
                tail.next().get(),
                *offset,
                data.map.source.output,
            )
        {
            return None;
        }
        let mut visited = BTreeSet::new();
        let mut work = vec![start];
        while let Some(s) = work.pop() {
            if s == projection || !visited.insert(s) {
                continue;
            }
            if s == header {
                return None;
            }
            work.extend(parents[s].iter().copied());
        }
        for &site in &prefix {
            if site == start {
                continue;
            } // The approved map has a private destination.
            if plan.activation_boundary() == Some(site as u32) {
                return None;
            }
            let action = plan.blocks()[site].action();
            match (&actions[site], action) {
                (
                    Recipe::Read { .. }
                    | Recipe::Aggregate(
                        Aggregate::Project { .. }
                        | Aggregate::Observe { .. }
                        | Aggregate::Copy { .. },
                    ),
                    _,
                ) => {}
                (Recipe::None, Action::Scalar(Scalar::None | Scalar::Primitive { .. })) => {}
                (
                    Recipe::None,
                    Action::CollectionBegin { collection }
                    | Action::CollectionFinish { collection }
                    | Action::CollectionPush { collection, .. },
                ) => {
                    let collection = plan.collections().get(*collection as usize)?;
                    if !prefix.contains(&(collection.begin() as usize))
                        || !prefix.contains(&(collection.finish() as usize))
                    {
                        return None;
                    }
                    if let Action::CollectionPush { value, .. } = action
                        && plan.values()[value.get() as usize].scalar_kind()
                            != Some(NativeScalarKind::F64)
                    {
                        return None;
                    }
                }
                (
                    Recipe::None,
                    Action::CollectionElement { iteration }
                    | Action::PrepareU64Range { iteration }
                    | Action::Initialize { iteration }
                    | Action::Latch { iteration },
                ) => {
                    let NativeControlLoop::Collection(g) =
                        plan.iterations().get(*iteration as usize)?
                    else {
                        return None;
                    };
                    if !matches!(g.source(), NativeCollectionSource::U64Range(_)) {
                        return None;
                    }
                }
                (
                    Recipe::Numeric { .. },
                    Action::LibraryCall {
                        template, operands, ..
                    },
                ) if matches!(
                    template.primitive(),
                    Primitive::SumRows | Primitive::SumColumns
                ) =>
                {
                    let [input] = operands.as_ref() else {
                        return None;
                    };
                    if !plan.collections().iter().any(|c| {
                        c.output() == *input
                            && prefix.contains(&(c.begin() as usize))
                            && prefix.contains(&(c.finish() as usize))
                    }) {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        // If a source fold emits an early continuation, all physical reads are
        // from its proved scalar range and its jump stays in this checked prefix.
        for &site in &prefix {
            if let Some(region) = prepared.metadata().numeric_maps.at_header(site)
                && let Some(reduction) = &region.reduction
                && (!region
                    .sites
                    .iter()
                    .chain(&reduction.finish_path)
                    .chain(&reduction.continuation)
                    .all(|&s| prefix.contains(&(s as usize)))
                    || region
                        .sites
                        .iter()
                        .chain(&reduction.finish_path)
                        .chain(&reduction.continuation)
                        .any(|&s| s as usize == projection || s as usize == header))
            {
                return None;
            }
        }
        Some(())
    }
}

/// Two private SSA homes per invocation. Pending is written only on the
/// committed path and consumed on *each* header, even a different tagged arm.
/// A second visit to the same pointer without an intervening commit has no fact.
#[derive(Clone, Copy)]
pub(in super::super) struct Epoch {
    pending: cranelift_frontend::Variable,
    active: cranelift_frontend::Variable,
}

impl Epoch {
    pub(in super::super) fn new(b: &mut FunctionBuilder<'_>, zero: Value) -> Self {
        let pending = b.declare_var(types::I64);
        let active = b.declare_var(types::I64);
        b.def_var(pending, zero);
        b.def_var(active, zero);
        Self { pending, active }
    }
    pub(in super::super) fn header(self, b: &mut FunctionBuilder<'_>) {
        let incoming = b.use_var(self.pending);
        b.def_var(self.active, incoming);
        let none = b.ins().iconst(types::I64, 0);
        b.def_var(self.pending, none);
    }
    pub(in super::super) fn invalidate(self, b: &mut FunctionBuilder<'_>) {
        let none = b.ins().iconst(types::I64, 0);
        b.def_var(self.active, none);
    }
    pub(super) fn begin(
        self,
        b: &mut FunctionBuilder<'_>,
    ) -> (Value, cranelift_frontend::Variable) {
        let active = b.use_var(self.active);
        self.invalidate(b);
        let issued = b.declare_var(types::I64);
        let none = b.ins().iconst(types::I64, 0);
        b.def_var(issued, none);
        (active, issued)
    }
    pub(super) fn commit(self, b: &mut FunctionBuilder<'_>, issued: cranelift_frontend::Variable) {
        let next = b.use_var(issued);
        b.def_var(self.pending, next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{AbiParam, Function};
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Linkage, default_libcall_names};

    #[test]
    fn an_unrelated_outer_iteration_cannot_reissue_the_prior_backing_bound() {
        let mut module = JITModule::new(
            JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
        );
        let mut f = Function::new();
        f.signature.call_conv = module.make_signature().call_conv;
        f.signature.params.extend([AbiParam::new(types::I64); 2]);
        f.signature.returns.push(AbiParam::new(types::I64));
        let mut ctx = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut f, &mut ctx);
            let entry = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let backing = b.block_params(entry)[0];
            let unrelated = b.block_params(entry)[1];
            let zero = b.ins().iconst(types::I64, 0);
            let state = Epoch::new(&mut b, zero);
            // Both calls get the identical backing address. The carried fact
            // is a nonzero internal word from the successful prior transition.
            let bound = b.ins().load(types::I64, MemFlags::new(), backing, 0);
            let (_, issued) = state.begin(&mut b);
            b.def_var(issued, bound);
            state.commit(&mut b, issued);
            let skipped = b.create_block();
            let next = b.create_block();
            b.ins().brif(unrelated, skipped, &[], next, &[]);
            b.switch_to_block(skipped);
            state.header(&mut b);
            // A different arm returns to the same header without a commit.
            b.ins().jump(next, &[]);
            b.switch_to_block(next);
            state.header(&mut b);
            let (fact, _) = state.begin(&mut b);
            b.ins().return_(&[fact]);
            b.seal_all_blocks();
            b.finalize();
        }
        let id = module
            .declare_function("projection_epoch", Linkage::Local, &f.signature)
            .unwrap();
        let mut ctx = module.make_context();
        ctx.func = f;
        module.define_function(id, &mut ctx).unwrap();
        module.finalize_definitions().unwrap();
        // SAFETY: This matches the two I64 arguments and single I64 result;
        // the backing reference and the JIT module remain live for both calls.
        let run = unsafe {
            core::mem::transmute::<*const u8, unsafe extern "C" fn(*const u64, u64) -> u64>(
                module.get_finalized_function(id),
            )
        };
        let fixed = 71u64 << 32 | 2;
        unsafe {
            assert_eq!(run(&fixed, 0), fixed);
            assert_eq!(run(&fixed, 1), 0);
        }
    }

    #[test]
    fn every_side_path_to_a_projection_participates_in_the_effect_check() {
        // 1 is the outer header, 2 and 3 lead into its next map at 4.
        let mut parents = vec![vec![], vec![0], vec![1], vec![1], vec![2, 3]];
        let slice = incoming(&parents, 4, 1, 0).unwrap();
        assert!(slice.contains(&3)); // An unknown mutation here declines the proof.
        parents[3].push(0); // A splice entering past the outer header.
        assert!(incoming(&parents, 4, 1, 0).is_none());
    }
}
