//! Fuse a zero-filled expansion with the only consumer of its full row.
//! A period of two in each axis gives eight output phases. Each read
//! either names one cell of the compact input or has the exact bits of +0.
use super::*;
use mech_engine::native_artifact::{
    NativeAggregateWord as Word, NativeScalarAggregateAction as Aggregate,
};

// Cross private product construction only when each field can be traced to
// its original scalar word. Field order comes from the checked layout.
// A tag check, conversion, owner or projection of an unknown pack stops us.
fn scalar_fields(
    input: &indexed::Input<'_>,
    mut at: u32,
    sites: &mut BTreeSet<usize>,
) -> Option<(u32, BTreeMap<u32, u32>)> {
    let mut packs = BTreeMap::new();
    let mut forwarded = BTreeMap::new();
    let scalar = |id: u32| {
        matches!(
            input.layout.ty(id).kind,
            LayoutKind::Scalar {
                float: true,
                bytes: 8,
                ..
            }
        )
    };
    while let Recipe::Aggregate(action) = &input.actions[at as usize] {
        if !sites.insert(at as usize) {
            return None;
        }
        match action {
            Aggregate::Pack { output, words } => {
                let ty = input.layout.ty(output.get());
                let LayoutKind::Product(fields) = &ty.kind else {
                    return None;
                };
                if !ty.owners.is_empty() || fields.len() != words.len() {
                    return None;
                }
                let mut sources = vec![];
                for (i, (word, field)) in words.iter().zip(fields).enumerate() {
                    let Word::Scalar(source) = word else {
                        return None;
                    };
                    if field.offset != i
                        || !scalar(source.get())
                        || &field.ty != input.layout.ty(source.get())
                    {
                        return None;
                    }
                    sources.push(source.get());
                }
                if packs.insert(output.get(), sources).is_some() {
                    return None;
                }
            }
            Aggregate::Project {
                source,
                offset,
                guards,
                output,
            } if guards.is_empty() && scalar(output.get()) => {
                let id = *packs.get(&source.get())?.get(*offset)?;
                if forwarded.insert(output.get(), id).is_some() {
                    return None;
                }
            }
            _ => return None,
        }
        at = jump(input.plan, at)?;
    }
    Some((at, forwarded))
}

pub(in crate::native_artifact::program::compact) struct Expanded {
    grid: Fusion,
    transfer: Transfer,
    source: Source,
    collection: u32,
    phase: [i8; 3],
    exponent: i64,
    stream: Option<stream::Stream>,
}

impl Expanded {
    pub(in crate::native_artifact::program::compact) fn derive(
        prepared: &PreparedNativeProgram,
        collections: &Collections,
        input: &indexed::Input<'_>,
        iteration: u32,
        available: impl Fn(usize) -> bool + Copy,
        resume: impl Fn(usize) -> Option<Block> + Copy,
    ) -> Option<Self> {
        let plan = input.plan;
        let mut sites = BTreeSet::new();
        let (transfer, source, side, phase) = Transfer::expansion(input, iteration, &mut sites)?;
        let Loop::Collection(c) = &plan.iterations()[iteration as usize] else {
            return None;
        };
        let collection = c.collection();
        let def = &plan.collections()[collection as usize];
        let expanded = def.output().get();
        let entry = c.header() as usize;
        if !matches!(
            plan.blocks()[c.exit() as usize].action(),
            Action::Scalar(Scalar::None)
        ) || jump(plan, c.exit())? != def.finish()
        {
            return None;
        }
        let (begin, forwarded) = scalar_fields(input, jump(plan, def.finish())?, &mut sites)?;
        let &Action::CollectionBegin {
            collection: consumer,
        } = plan.blocks()[begin as usize].action()
        else {
            return None;
        };
        for site in [c.header(), c.latch(), c.exit(), def.finish(), begin] {
            if !sites.insert(site as usize) {
                return None;
            }
        }
        let mut powers = BTreeMap::from([(side, Index::Power(1))]);
        let mut literals = BTreeMap::new();
        for lit in plan.constants() {
            if let mech_core::ValueData::U64(x) = lit.constant().data() {
                literals.insert(lit.value().get(), *x);
                if *x == 1 {
                    powers.insert(lit.value().get(), Index::Power(0));
                }
            }
        }
        let next = cube_range(plan, jump(plan, begin)?, &mut powers, &literals, &mut sites)?;
        let Loop::Collection(r) = &plan.iterations()[next as usize] else {
            return None;
        };
        let first = collections.linear_region(prepared, r.header() as usize, next)?;
        if first.collection != consumer
            || first.header != r.header()
            || first.iteration != next
            || sites
                .iter()
                .any(|&at| !available(at) || plan.activation_boundary() == Some(at as u32))
        {
            return None;
        }
        let metal = prepared
            .compiler_inputs()
            .var("MECH_COMPACT_METAL_GRIDS")
            .as_deref()
            == Ok("transfers");
        let mut grid = Fusion::derive(
            prepared,
            collections,
            first,
            input.actions,
            input.layout,
            input.owners,
            input.flow,
            input.initial,
            metal,
            available,
            resume,
        )?;
        // Only an immutable expanded input and scalar captures may enter
        // this traversal. The prefix must define none of those captures,
        // and none of its local values may be observed after the traversal.
        let defs = sites
            .iter()
            .flat_map(|&at| input.flow.defs[at].iter().copied())
            .collect::<BTreeSet<_>>();
        for node in &mut grid.graph.nodes {
            if let Node::Constant(id) = node
                && let Some(&source) = forwarded.get(id)
            {
                if defs.contains(&source)
                    || !plan.facts().definition_sites(source).ok()?.iter().all(|d| {
                        d.site().is_none_or(|site| {
                            plan.facts()
                                .strictly_dominates(site, c.header())
                                .unwrap_or(false)
                        })
                    })
                {
                    return None;
                }
                *id = source;
            }
        }
        let output = grid.output + ARRAY_OWNER;
        if grid.side != side
            || grid.compression.is_some()
            || !sites.is_disjoint(&grid.graph.sites)
            || sites.contains(&grid.resume_site)
            || defs.contains(&side)
            || input.owners.live_at_entry(entry, output)
            || grid.graph.nodes.iter().any(|node| match *node {
                Node::Grid(id) => id != expanded,
                Node::Constant(id) => defs.contains(&id),
                Node::Weight(id, _) => {
                    defs.contains(&id)
                        || !input
                            .owners
                            .live_at_entry(entry, input.layout.slot(id) + ARRAY_OWNER)
                }
                _ => false,
            })
            || input.flow.outputs.iter().any(|id| defs.contains(id))
            || input.flow.uses.iter().enumerate().any(|(i, uses)| {
                !sites.contains(&i)
                    && !grid.graph.sites.contains(&i)
                    && uses.iter().any(|id| defs.contains(id))
            })
        {
            return None;
        }
        let exponent = reuse::limit(&grid.graph.nodes)?;
        grid.retire = input
            .owners
            .retire_bypass(entry, grid.resume_site, &[output]);
        grid.ignore_fill_sign =
            sign::unobserved(plan, input.actions, input.layout, input.flow, grid.result);
        let stream = if metal {
            None
        } else {
            stream::Stream::derive(
                prepared,
                collections,
                input,
                &grid,
                source,
                entry,
                &sites,
                available,
                resume,
            )
        };
        Some(Self {
            stream,
            grid,
            transfer,
            source,
            collection,
            phase,
            exponent,
        })
    }

    pub(in crate::native_artifact::program::compact) fn ignores_fill_sign(&self) -> bool {
        self.grid.ignore_fill_sign
    }

    pub(in crate::native_artifact::program::compact) fn emit<M: cranelift_module::Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        arrays: &Arrays,
        collections: &Collections,
        layout: &Layout,
        iteration: u32,
        error: Block,
    ) -> Result<Option<serde_json::Value>, NativeCompileError> {
        let Some((index, count, Some(start))) = collections.scan_cursor(b, iteration, true) else {
            return Ok(None);
        };
        let miss = b.create_block();
        b.append_block_param(miss, types::I64);
        let view = collections.view(b, self.collection);
        let ordered = collections.read_source_order(module, b, arrays)?;
        for v in [index, start, view[1], view[2], view[5], ordered] {
            let ok = b.ins().icmp_imm(IntCC::Equal, v, 0);
            guard(b, ok, miss, INVALID);
        }
        let n = words.read(b, layout.slot(self.grid.side));
        let min = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, n, 4);
        let max = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            n,
            if self.grid.metal { 1024 } else { 1 << 18 },
        );
        let fits = b.ins().band(min, max);
        guard(b, fits, miss, INVALID);
        let plane = b.ins().imul(n, n);
        let cube = b.ins().imul(plane, n);
        let exact = b.ins().icmp(IntCC::Equal, count, cube);
        guard(b, exact, miss, INVALID);
        self.transfer
            .require_phase(module, b, words, layout, n, plane, self.phase, miss)?;
        let one = b.ins().iconst(types::I64, 1);
        for op in &self.grid.graph.shapes {
            op.check_shape(b, [one, count], miss);
        }
        let cells = b.ins().ushr_imm(count, 3);
        let data = crate::native_artifact::program::compact::numeric_matrices::checked_row(
            b,
            words,
            layout,
            self.source,
            cells,
            miss,
        )?;
        let (loaded, _) = self
            .grid
            .load_inputs(b, words, layout, count, Some(data), miss);
        // Fold only products of +0 and nonnegative finite scalars.
        // Even -0 must decline this sign proof.
        for (&i, &value) in &loaded {
            if matches!(
                self.grid.graph.nodes[i],
                Node::Constant(_) | Node::Weight(..)
            ) {
                let scalar = b.ins().extractlane(value, 0);
                let bits = b.ins().bitcast(types::I64, MemFlags::new(), scalar);
                let positive = b.ins().icmp_imm(IntCC::SignedGreaterThanOrEqual, bits, 0);
                guard(b, positive, miss, INVALID);
            }
        }
        // The coarse side is even. Checking every compact cell and
        // every scalar also bounds the zero-filled grid and its uses.
        let bound = reuse::check_bounds(
            b,
            &self.grid.graph.nodes,
            &loaded,
            cells,
            self.exponent,
            None, // The compact data replaces the logical expanded input.
            miss,
        );
        let stream = if let Some(chain) = &self.stream {
            Some(chain.emit(
                module,
                b,
                words,
                layout,
                arrays,
                &self.grid,
                &loaded,
                self.phase,
                data,
                cells,
                bound,
                n,
                count,
                self.source,
                error,
            )?)
        } else {
            None
        };
        let dst = arrays.allocate(
            b,
            count,
            layout.ty(self.source.get()).element()?,
            false,
            miss,
        )?;
        if self.grid.metal {
            // The full coarse view was bounded before allocating a private output.
            self.grid.offload(
                module,
                b,
                &self.grid.graph,
                &loaded,
                n,
                dst[0],
                metal::Domain::Expand(self.phase),
                error,
                error,
            )?;
        } else {
            self.grid
                .emit_expanded(b, &loaded, n, plane, self.phase, dst[0]);
        }
        let output = [dst[0], count, dst[2], one, count, dst[5]];
        arrays.retain(b, output[ARRAY_OWNER]);
        arrays::write(words, b, self.grid.output, &output);
        self.grid.certify(b, words, bound);
        arrays.retire(b, words, &self.grid.retire, error);
        b.ins().jump(self.grid.after, &[]);
        b.switch_to_block(miss);
        Ok(stream)
    }
}
