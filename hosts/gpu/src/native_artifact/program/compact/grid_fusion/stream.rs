//! Stream the output of a periodic expansion through two further maps.
//! The only shifted reads in each map must name its immediate producer.
//! External rows are read pointwise. The expanded result may also be
//! read pointwise in the last map. Everything else stays private.
use super::*;
use crate::native_artifact::{
    codegen::common::{
        aggregates::{self, CheckedGuards},
        word_access::{LocalWord, WordAccess},
    },
    compiler::primitive,
};
use mech_engine::native_artifact::NativeScalarAggregateAction as Aggregate;

// Powers of two divide every admitted side. Four additional rows hold
// a radius-one halo for each of the two consuming maps.
pub(super) const WIDTH: i64 = 64;
pub(super) const PLANES: i64 = 16;
// Offset successive scratch planes by 64 bytes. On power-of-two
// grids this separates corresponding rows that otherwise compete
// for the same cache sets. Padding is charged and never read.
pub(super) const PADDING: i64 = 8;

enum Step {
    Aggregate(Aggregate),
    Binary(Op, [usize; 2], usize),
}

struct Scalars<'a> {
    source: &'a Words,
    local: BTreeMap<usize, Value>,
}
impl WordAccess for Scalars<'_> {
    fn read(
        &mut self,
        b: &mut FunctionBuilder<'_>,
        word: LocalWord,
    ) -> Result<Value, NativeCompileError> {
        Ok(self.get(b, word.0))
    }
    fn write(
        &mut self,
        _: &mut FunctionBuilder<'_>,
        word: LocalWord,
        v: Value,
    ) -> Result<(), NativeCompileError> {
        self.local.insert(word.0, v);
        Ok(())
    }
}
impl Scalars<'_> {
    fn get(&self, b: &mut FunctionBuilder<'_>, slot: usize) -> Value {
        self.local
            .get(&slot)
            .copied()
            .unwrap_or_else(|| self.source.read(b, slot))
    }
}

pub(super) struct Stream {
    stages: [Fusion; 2],
    setup: Vec<Step>,
    target: reuse::Reuse,
    limit: i64,
    growth: [(i64, i64); 2],
    retire: Vec<usize>,
}

// Find another complete range, crossing only private, pure scalar
// computations. Its range and the producer must use the same side.
fn following(
    prepared: &PreparedNativeProgram,
    collections: &Collections,
    input: &indexed::Input<'_>,
    prev: &Fusion,
    setup: &mut Vec<(usize, Step)>,
    sites: &mut BTreeSet<usize>,
    available: impl Fn(usize) -> bool + Copy,
    resume: impl Fn(usize) -> Option<Block> + Copy,
) -> Option<Fusion> {
    let plan = input.plan;
    let mut at = prev.resume_site;
    let collection = loop {
        if setup.len() >= 64 || !sites.insert(at) || input.flow.skip_action[at] {
            return None;
        }
        match (&input.actions[at], plan.blocks()[at].action()) {
            (_, Action::CollectionBegin { collection }) => break *collection,
            (Recipe::Aggregate(a), _) => {
                let output = match a {
                    Aggregate::Pack { output, .. }
                    | Aggregate::Project { output, .. }
                    | Aggregate::Copy { output, .. } => output,
                    _ => return None,
                };
                if !input.layout.ty(output.get()).owners.is_empty()
                    || input.flow.uses[at]
                        .iter()
                        .any(|&id| !input.layout.ty(id).owners.is_empty())
                {
                    return None;
                }
                setup.push((at, Step::Aggregate(a.clone())));
            }
            (
                Recipe::None,
                Action::Scalar(Scalar::Primitive {
                    op: op @ (Op::F64Add | Op::F64Sub | Op::F64Mul | Op::F64Div),
                    operands,
                    output,
                }),
            ) => {
                let [x, y] = operands.as_ref() else {
                    return None;
                };
                let pair = [x, y].map(|v| input.layout.slot(v.get()));
                setup.push((at, Step::Binary(*op, pair, input.layout.slot(output.get()))));
            }
            (Recipe::None, Action::Scalar(Scalar::None)) => {}
            _ => return None,
        }
        at = jump(plan, at as u32)? as usize;
    };
    let mut powers = BTreeMap::from([(prev.side, Index::Power(1))]);
    let mut literals = BTreeMap::new();
    for lit in plan.constants() {
        if let mech_core::ValueData::U64(x) = lit.constant().data() {
            literals.insert(lit.value().get(), *x);
            if *x == 1 {
                powers.insert(lit.value().get(), Index::Power(0));
            }
        }
    }
    let iteration = cube_range(plan, jump(plan, at as u32)?, &mut powers, &literals, sites)?;
    let Loop::Collection(c) = &plan.iterations()[iteration as usize] else {
        return None;
    };
    let first = collections.linear_region(prepared, c.header() as usize, iteration)?;
    if first.collection != collection || first.header != c.header() || first.iteration != iteration
    {
        return None;
    }
    let f = Fusion::derive(
        prepared,
        collections,
        first,
        input.actions,
        input.layout,
        input.owners,
        input.flow,
        input.initial,
        false,
        available,
        resume,
    )?;
    if f.side != prev.side
        || f.compression.is_some()
        || !sites.is_disjoint(&f.graph.sites)
        || !f
            .graph
            .nodes
            .iter()
            .any(|node| matches!(node,Node::Grid(id) if *id==prev.result))
        || f.graph
            .nodes
            .iter()
            .any(|node| matches!(node, Node::Weight(..)))
    {
        return None;
    }
    let mut taps = BTreeSet::new();
    if !emit::visit(&f.graph, (f.root, [0; 3]), &mut taps)
        || taps.iter().any(|&(i, d)| {
            d != [0; 3] && matches!(f.graph.nodes[i],Node::Grid(id) if id!=prev.result)
        })
    {
        return None;
    }
    sites.extend(&f.graph.sites);
    Some(f)
}

impl Stream {
    pub(super) fn derive(
        prepared: &PreparedNativeProgram,
        collections: &Collections,
        input: &indexed::Input<'_>,
        first: &Fusion,
        source: Source,
        entry: usize,
        prefix: &BTreeSet<usize>,
        available: impl Fn(usize) -> bool + Copy,
        resume: impl Fn(usize) -> Option<Block> + Copy,
    ) -> Option<Self> {
        // All captured grids are compared with the destination before
        // writing. Array-indexed coefficients do not participate here.
        if first
            .graph
            .nodes
            .iter()
            .any(|v| matches!(v, Node::Weight(..)))
        {
            return None;
        }
        let mut sites = prefix.clone();
        sites.extend(&first.graph.sites);
        let mut setup = Vec::new();
        let mid = following(
            prepared,
            collections,
            input,
            first,
            &mut setup,
            &mut sites,
            available,
            resume,
        )?;
        let between = setup.len();
        let last = following(
            prepared,
            collections,
            input,
            &mid,
            &mut setup,
            &mut sites,
            available,
            resume,
        )?;
        let layout = input.layout;
        let flow = input.flow;
        let owners = input.owners;
        let output = last.output + ARRAY_OWNER;
        let defs = sites
            .iter()
            .flat_map(|&i| flow.defs[i].iter().copied())
            .collect::<BTreeSet<_>>();
        let private = |id: &u32| *id != last.result && defs.contains(id);
        if sites.contains(&last.resume_site)
            || owners.live_at_entry(entry, output)
            || defs.contains(&source.get())
            || defs.contains(&first.side)
            || sites.iter().any(|&i| {
                flow.skip_action[i]
                    || !available(i)
                    || input.plan.activation_boundary() == Some(i as u32)
            })
            || flow.outputs.iter().any(private)
            || flow
                .uses
                .iter()
                .enumerate()
                .any(|(i, uses)| !sites.contains(&i) && uses.iter().any(private))
        {
            return None;
        }
        // The overlay is evaluated before either map. Private inputs must
        // come from a preceding overlay step, never a skipped range, an
        // earlier row, or a value redefined by the second scalar prefix.
        let mut ready = BTreeSet::new();
        for (stage, steps) in [(&mid, &setup[..between]), (&last, &setup[between..])] {
            for &(site, _) in steps {
                if flow.uses[site]
                    .iter()
                    .any(|id| defs.contains(id) && !ready.contains(id))
                {
                    return None;
                }
                for &id in &flow.defs[site] {
                    if !ready.insert(id) {
                        return None;
                    }
                }
            }
            for node in &stage.graph.nodes {
                if let Node::Constant(id) = node
                    && defs.contains(id)
                    && !ready.contains(id)
                {
                    return None;
                }
            }
        }
        let setup = setup.into_iter().map(|(_, step)| step).collect();
        // Keep the leaf ABI small. External grids need their original
        // owners at the earlier entry point.
        for f in [first, &mid, &last] {
            if f.graph
                .nodes
                .iter()
                .filter(|n| matches!(n, Node::Grid(_) | Node::Constant(_)))
                .count()
                > 14
            {
                return None;
            }
        }
        for f in [&mid, &last] {
            for &node in &f.graph.nodes {
                if let Node::Grid(id) = node {
                    if id == first.result || (id == mid.result && f.result == last.result) {
                        continue;
                    }
                    if defs.contains(&id)
                        || !owners.live_at_entry(entry, layout.slot(id) + ARRAY_OWNER)
                    {
                        return None;
                    }
                }
            }
        }
        let retire = owners.retire_bypass(entry, last.resume_site, &[output]);
        let target = reuse::Reuse::derive(&last.graph, last.root, |id| {
            let slot = layout.slot(id) + ARRAY_OWNER;
            !defs.contains(&id)
                && id != source.get()
                && retire.contains(&slot)
                && !mid
                    .graph
                    .nodes
                    .iter()
                    .any(|v| matches!(v,Node::Grid(k) if *k==id))
                && owners.can_finish_consumed_source(entry, slot)
        })?;
        if target.window {
            return None;
        }
        let limit = reuse::limit(&mid.graph.nodes)?;
        let growth = [
            reuse::growth(&first.graph.nodes, first.root)?,
            reuse::growth(&mid.graph.nodes, mid.root)?,
        ];
        Some(Self {
            stages: [mid, last],
            setup,
            target,
            limit,
            growth,
            retire,
        })
    }

    pub(super) fn emit<M: cranelift_module::Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        first: &Fusion,
        expanded: &BTreeMap<usize, Value>,
        phase: [i8; 3],
        data: Value,
        cells: Value,
        bound: Value,
        n: Value,
        count: Value,
        source: Source,
        error: Block,
    ) -> Result<serde_json::Value, NativeCompileError> {
        let miss = b.create_block();
        b.append_block_param(miss, types::I64);
        b.set_cold_block(miss);
        // require_phase already proved that n is a power of two. Thus
        // n >= WIDTH gives whole bands, with fewer scratch cells than
        // a single full result even at the smallest permitted side.
        const _: () = assert!(
            WIDTH >= 4
                && (WIDTH & (WIDTH - 1)) == 0
                && PLANES * ((WIDTH + 4) * WIDTH + PADDING) < WIDTH * WIDTH * WIDTH
        );
        let large = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, n, WIDTH);
        guard(b, large, miss, INVALID);
        let mut tmp = Scalars {
            source: words,
            local: BTreeMap::new(),
        };
        for step in &self.setup {
            match step {
                Step::Aggregate(action) => {
                    aggregates::emit(b, &mut tmp, layout, action, miss, &mut CheckedGuards)?
                }
                Step::Binary(op, slots, dst) => {
                    let inputs = slots.map(|k| tmp.get(b, k));
                    let v = primitive(b, *op, &inputs, miss);
                    tmp.local.insert(*dst, v);
                }
            }
        }
        let [mid, last] = &self.stages;
        let mut views = BTreeMap::new();
        let one = b.ins().iconst(types::I64, 1);
        let mut load = |b: &mut FunctionBuilder<'_>, f: &Fusion| {
            for op in &f.graph.shapes {
                op.check_shape(b, [one, count], miss);
            }
            let mut args = BTreeMap::new();
            for (i, &node) in f.graph.nodes.iter().enumerate() {
                let value = match node {
                    Node::Constant(id) => {
                        let raw = tmp.get(b, layout.slot(id));
                        let v = b.ins().bitcast(types::F64, MemFlags::new(), raw);
                        b.ins().splat(types::F64X2, v)
                    }
                    Node::Grid(id) if id != first.result && id != mid.result => {
                        let base = layout.slot(id);
                        let lanes = std::array::from_fn(|j| words.read(b, base + j));
                        let view = View::from_lanes(b, lanes, miss);
                        let row = b.ins().icmp(IntCC::Equal, view.rows, one);
                        let full = b.ins().icmp(IntCC::Equal, view.columns, count);
                        let ok = b.ins().band(row, full);
                        guard(b, ok, miss, INVALID);
                        let data = view.data;
                        views.insert(id, view);
                        data
                    }
                    _ => continue,
                };
                args.insert(i, value);
            }
            args
        };
        let middle = load(b, mid);
        let end = load(b, last);
        for (f, loaded) in [(mid, &middle), (last, &end)] {
            if let Some(cut) = &f.cut {
                cut.guard(b, loaded, miss);
            }
        }
        let clean = views[&self.target.id].disjoint_span(b, data, cells);
        guard(b, clean, miss, INVALID);
        // Bound every original intermediate before elision or mutation.
        // If a later map needs more headroom, replay the existing path.
        let grow = |b: &mut FunctionBuilder<'_>, power, (a, d): (i64, i64)| {
            let scaled = b.ins().imul_imm(power, a);
            b.ins().iadd_imm(scaled, d)
        };
        let exponent = grow(b, bound, self.growth[0]);
        let ok = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, exponent, self.limit);
        guard(b, ok, miss, INVALID);
        let ext = reuse::check_bounds(
            b,
            &mid.graph.nodes,
            &middle,
            count,
            self.limit,
            Some((words, layout)),
            miss,
        );
        let first_mix = b.ins().umax(exponent, ext);
        let result = grow(b, first_mix, self.growth[1]);
        let needed = b.ins().umax(result, exponent);
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, needed, self.target.exponent);
        guard(b, fits, miss, INVALID);
        let (view, external) = self.target.admit(
            module,
            b,
            arrays,
            words,
            layout,
            &last.graph.nodes,
            &end,
            &views,
            count,
            miss,
        )?;
        let power = b.ins().umax(needed, external);
        let capacity = b.ins().imul_imm(n, PLANES * (WIDTH + 4));
        let capacity = b.ins().iadd_imm(capacity, PADDING * PLANES);
        let total = if first.workers > 1 {
            let bands = b.ins().ushr_imm(n, WIDTH.trailing_zeros() as i64);
            let limit = b.ins().iconst(types::I64, i64::from(first.workers));
            let lanes = b.ins().umin(bands, limit);
            b.ins().imul(capacity, lanes)
        } else {
            capacity
        };
        let scratch = arrays.allocate(b, total, layout.ty(source.get()).element()?, false, miss)?;
        let stages = emit::emit_stream(
            module,
            b,
            [first, mid, last],
            [expanded, &middle, &end],
            phase,
            n,
            view[0],
            scratch[0],
            WIDTH,
            arrays.heap,
            capacity,
        )?;
        arrays.free_private(b, scratch[ARRAY_OWNER], error);
        arrays.retain(b, view[ARRAY_OWNER]);
        arrays::write(words, b, last.output, &view);
        last.certify(b, words, power);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(last.after, &[]);
        b.switch_to_block(miss);
        Ok(
            serde_json::json!({"worker_limit":first.workers,"band_rows":WIDTH,"halo_rows":4,"scratch_planes":PLANES,"padding_words":PADDING,"stages":stages}),
        )
    }
}
