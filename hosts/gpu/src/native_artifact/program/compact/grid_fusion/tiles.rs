//! Two planes move through each stage per tick. At tick t the expansion
//! fills t-2,t-1, the next stage writes t-3,t-2, and the final stage
//! commits t-4,t-3. Four slots for each producer keep both neighbours
//! of both consumers live. Extra rows and planes wrap in the input only.
use super::*;

struct Tile {
    n: Value,
    output: Value,
    scratch: Value,
    y0: Value,
    t: Value,
    pitch: Value,
    width: i64,
    mask: Value,
}

impl Tile {
    fn expand(
        &self,
        b: &mut FunctionBuilder<'_>,
        f: &Fusion,
        loaded: &BTreeMap<usize, Value>,
        phase: Offset,
    ) {
        let h = b.ins().ushr_imm(self.n, 1);
        let small_plane = b.ins().imul(h, h);
        let start_y = b.ins().ushr_imm(self.y0, 1);
        let start_y = b.ins().iadd_imm(start_y, -1);
        let mask = b.ins().iadd_imm(h, -1);
        let z = b.ins().iadd_imm(self.t, -2);
        let z = b.ins().band(z, self.mask);
        let z = b.ins().ushr_imm(z, 1);
        let pair = b.ins().band_imm(z, 1);
        let count = b.ins().iconst(types::I64, (self.width + 4) / 2);
        let (rows, i) = start(b);
        let y = b.ins().iadd(start_y, i);
        let y = b.ins().band(y, mask);
        f.expand_pair(
            b,
            loaded,
            self.n,
            phase,
            self.scratch,
            h,
            small_plane,
            y,
            z,
            self.pitch,
            i,
            pair,
        );
        end(b, rows, i, 1, count);
    }

    fn rows(
        &self,
        b: &mut FunctionBuilder<'_>,
        f: &Fusion,
        external: &BTreeMap<usize, Value>,
        k: i64,
        prev: u32,
        expanded: u32,
    ) {
        let graph = f.cut.as_ref().map_or(&f.graph, |c| &c.graph);
        let mut all = BTreeSet::new();
        assert!(visit(graph, (f.root, [0; 3]), &mut all));
        let shared = strips::select(graph, f.root, &all);
        let hot = strips::taps(graph, f.root, &shared).expect("selected cut");
        let n = self.n;
        let stride = b.ins().ishl_imm(self.pitch, 3);
        let bytes = b.ins().ishl_imm(n, 3);
        let count = b.ins().iconst(types::I64, self.width + 4 - 2 * k);
        let two = b.ins().iconst(types::I64, 2);
        let (planes, lane) = start(b);
        let z = b.ins().iadd(self.t, lane);
        let z = b.ins().iadd_imm(z, -2 - k);
        let pos = b.ins().band_imm(z, 3);
        let slot = b.ins().imul(pos, stride);
        let mut offsets = BTreeMap::new();
        for dz in -1i8..=1 {
            let near = b.ins().iadd_imm(z, i64::from(dz));
            let near = b.ins().band_imm(near, 3);
            let delta = b.ins().isub(near, pos);
            let base = b.ins().imul(delta, stride);
            for dy in -1i8..=1 {
                let row = b.ins().imul_imm(bytes, i64::from(dy));
                offsets.insert([dy, dz], b.ins().iadd(base, row));
            }
        }
        let global = b.ins().band(z, self.mask);
        let global = b.ins().imul(global, n);
        let (rows, i) = start(b);
        let row = b.ins().iadd_imm(i, k);
        let y = b.ins().iadd(self.y0, row);
        let y = b.ins().iadd_imm(y, -2);
        let y = b.ins().band(y, self.mask);
        let ordinal = b.ins().iadd(global, y);
        let offset = b.ins().imul(ordinal, bytes);
        let local = b.ins().imul(row, bytes);
        let local = b.ins().iadd(self.scratch, local);
        let a = b.ins().iadd(local, slot);
        let span = b.ins().imul_imm(stride, 4);
        let c = b.ins().iadd(a, span);
        let prev_row = if k == 1 { a } else { c };
        let dst = if k == 1 {
            c
        } else {
            b.ins().iadd(self.output, offset)
        };
        let mut loaded = external.clone();
        for (j, &node) in f.graph.nodes.iter().enumerate() {
            if let Node::Grid(id) = node {
                let base = if id == prev {
                    prev_row
                } else if id == expanded {
                    a
                } else {
                    b.ins().iadd(external[&j], offset)
                };
                loaded.insert(j, base);
            }
        }
        // Each expression owns two banks, indexed by plane parity. A
        // band starts with two complete seed planes before any bank read.
        let parity = b.ins().band_imm(z, 1);
        let even = b.ins().icmp_imm(IntCC::Equal, parity, 0);
        let mut buffers = vec![];
        for j in 0..shared.len() {
            let base = b.ins().imul_imm(stride, 8 + (k - 1) * 4 + 2 * j as i64);
            let first = b.ins().iadd(local, base);
            let second = b.ins().iadd(first, stride);
            buffers.push([
                b.ins().select(even, first, second),
                b.ins().select(even, second, first),
            ]);
        }
        let advance = b.create_block();
        let warm = b.create_block();
        let ready = b.create_block();
        let seeded = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, self.t, 2 * (k + 1));
        b.ins().brif(seeded, ready, &[], warm, &[]);
        for (block, steady, live) in [(warm, false, &all), (ready, true, &hot)] {
            b.switch_to_block(block);
            let band = bands::Band {
                plan: shared.as_slice(),
                slots: buffers.clone(),
                steady,
            };
            let reads = live
                .iter()
                .copied()
                .filter(|&(j, _)| matches!(f.graph.nodes[j], Node::Grid(_)))
                .collect::<BTreeSet<_>>();
            let split = reads.iter().any(|&(_, [x, _, _])| x != 0);
            let last = b.ins().iadd_imm(n, -2);
            f.emit_rows(
                graph,
                b,
                &loaded,
                &BTreeSet::new(),
                n,
                &offsets,
                None,
                &reads,
                split,
                last,
                PlaneOutput::Single {
                    data: dst,
                    bank: Some(&band),
                },
                None,
            );
            b.ins().jump(advance, &[]);
        }
        b.switch_to_block(advance);
        end(b, rows, i, 1, count);
        end(b, planes, lane, 1, two);
    }
}

pub(in super::super) fn emit<M: cranelift_module::Module>(
    module: &mut M,
    parent: &mut FunctionBuilder<'_>,
    stages: [&Fusion; 3],
    values: [&BTreeMap<usize, Value>; 3],
    phase: Offset,
    n: Value,
    output: Value,
    scratch: Value,
    width: i64,
    heap: Value,
    capacity: Value,
) -> Result<Vec<serde_json::Value>, NativeCompileError> {
    let workers = stages[0].workers;
    if workers == 1 {
        return bands_loop(
            module, parent, stages, values, phase, n, output, scratch, width, None,
        );
    }
    let units = parent.ins().ushr_imm(n, width.trailing_zeros() as i64);
    let mut args = vec![n, output, scratch, capacity];
    for map in values {
        args.extend(map.values().copied());
    }
    let mut sizes = vec![];
    let outer = team::join(
        module,
        parent,
        heap,
        workers,
        units,
        &args,
        |module, b, params, r| {
            let mut captured = params[4..].iter().copied();
            let inputs: [BTreeMap<_, _>; 3] =
                values.map(|map| map.keys().copied().zip(captured.by_ref()).collect());
            let offset = b.ins().imul(params[3], r.lane);
            let bytes = b.ins().ishl_imm(offset, 3);
            let scratch = b.ins().iadd(params[2], bytes);
            sizes = bands_loop(
                module,
                b,
                stages,
                inputs.each_ref(),
                phase,
                params[0],
                params[1],
                scratch,
                width,
                Some(r),
            )?;
            Ok(None)
        },
    )?;
    sizes.push(
        serde_json::json!({"band_loop":true,"code_bytes":outer.code,"stack_bytes":outer.stack}),
    );
    Ok(sizes)
}

fn bands_loop<M: cranelift_module::Module>(
    module: &mut M,
    parent: &mut FunctionBuilder<'_>,
    stages: [&Fusion; 3],
    values: [&BTreeMap<usize, Value>; 3],
    phase: Offset,
    n: Value,
    output: Value,
    scratch: Value,
    width: i64,
    range: Option<team::Range>,
) -> Result<Vec<serde_json::Value>, NativeCompileError> {
    let mut sizes = vec![];
    let stop = parent.ins().iadd_imm(n, 4);
    let ((bands, y0), until) = if let Some(r) = range {
        let lo = parent.ins().imul_imm(r.begin, width);
        let hi = parent.ins().imul_imm(r.end, width);
        (from(parent, lo), hi)
    } else {
        (start(parent), n)
    };
    let (ticks, t) = start(parent);
    for (k, (&f, &inputs)) in stages.iter().zip(&values).enumerate() {
        let next = parent.create_block();
        let run = parent.create_block();
        let ok = parent
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, t, 2 * k as i64);
        parent.ins().brif(ok, run, &[], next, &[]);
        parent.switch_to_block(run);
        let leaf = leaf::outline(
            module,
            parent,
            &f.graph,
            inputs,
            vec![n, output, scratch, y0, t],
            None,
            false,
            None,
            |b, params, loaded, _| {
                let n = params[0];
                let live = b.ins().imul_imm(n, width + 4);
                let tile = Tile {
                    n,
                    output: params[1],
                    scratch: params[2],
                    y0: params[3],
                    t: params[4],
                    pitch: b.ins().iadd_imm(live, stream::PADDING),
                    width,
                    mask: b.ins().iadd_imm(n, -1),
                };
                if k == 0 {
                    tile.expand(b, f, loaded, phase);
                } else {
                    tile.rows(
                        b,
                        f,
                        loaded,
                        k as i64,
                        stages[k - 1].result,
                        stages[0].result,
                    );
                }
                None
            },
        )?;
        sizes.push(serde_json::json!({"code_bytes":leaf.code,"stack_bytes":leaf.stack,"zero_terms":k>0 && f.cut.is_some()}));
        parent.ins().jump(next, &[]);
        parent.switch_to_block(next);
    }
    end(parent, ticks, t, 2, stop);
    end(parent, bands, y0, width, until);
    Ok(sizes)
}
