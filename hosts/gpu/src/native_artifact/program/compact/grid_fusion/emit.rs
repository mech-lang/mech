//! Unroll two adjacent planes with a shared table of SSA values. A shifted
//! producer is identified by its original definition and all three offsets.
//! The folded coordinate is periodic on each axis, including at both seams.
use super::*;
use crate::native_artifact::abi::STATUS_ARITHMETIC;
use crate::native_artifact::compiler::f64_arithmetic;
use crate::native_artifact::program::codegen::bands;

enum PlaneOutput<'a> {
    Pair {
        data: Value,
        y: Value,
        destinations: Option<[Value; 2]>,
    },
    Single {
        data: Value,
        bank: Option<&'a bands::Band<'a, [usize]>>,
    },
}

// Select one complete FP64 word from each pair. The byte shuffle
// preserves signed zeros and subnormals, including at a periodic seam.
fn gather(b: &mut FunctionBuilder<'_>, left: Value, right: Value, indices: [u8; 2]) -> Value {
    use cranelift_codegen::ir::{ConstantData, Endianness};
    let flags = MemFlags::new().with_endianness(Endianness::Little);
    let a = b.ins().bitcast(types::I8X16, flags, left);
    let d = b.ins().bitcast(types::I8X16, flags, right);
    let lanes: [u8; 16] = std::array::from_fn(|byte| 8 * indices[byte / 8] + (byte % 8) as u8);
    let mask = b
        .func
        .dfg
        .immediates
        .push(ConstantData::from(lanes.as_slice()));
    let mixed = b.ins().shuffle(a, d, mask);
    b.ins().bitcast(types::F64X2, flags, mixed)
}

#[path = "leaf.rs"]
mod leaf;
#[path = "phases.rs"]
mod phases;
#[path = "strips.rs"]
mod strips;
#[path = "team.rs"]
mod team;
#[path = "tiles.rs"]
mod tiles;
pub(super) use tiles::emit as emit_stream;

pub(super) fn shared_planes(graph: &Graph, root: usize) -> Vec<usize> {
    let mut all = BTreeSet::new();
    if visit(graph, (root, [0; 3]), &mut all) {
        strips::select(graph, root, &all)
    } else {
        vec![]
    }
}

// Tuning limit for the vector register file. Wider neighborhoods keep
// their ordinary loads. Eligibility never depends on a particular shape.
const MAX_CARRIED_PAIRS: usize = 12;

type Offset = [i8; 3];
type Key = (usize, Offset);

pub(super) fn visit(g: &Graph, key: Key, set: &mut BTreeSet<Key>) -> bool {
    if !set.insert(key) {
        return true;
    }
    if set.len() > 256 {
        return false;
    }
    let (i, mut d) = key;
    match g.nodes[i] {
        Node::Shift(src, k, delta) => {
            d[k] += delta;
            (-1..=1).contains(&d[k]) && visit(g, (src, d), set)
        }
        Node::Binary(_, a, b) => visit(g, (a, d), set) && visit(g, (b, d), set),
        Node::Check(src) => visit(g, (src, d), set),
        _ => true,
    }
}
pub(super) fn bounded(g: &Graph, root: usize) -> bool {
    let mut set = BTreeSet::new();
    // Every intermediate (including every finite guard) must still be
    // evaluated on the whole grid. Shifting is a bijection on this domain.
    visit(g, (root, [0; 3]), &mut set)
        && set.iter().map(|&(i, _)| i).collect::<BTreeSet<_>>().len() == g.nodes.len()
}

fn wrap(b: &mut FunctionBuilder<'_>, x: Value, delta: i8, n: Value) -> Value {
    if delta == 0 {
        return x;
    }
    let y = b.ins().iadd_imm(x, i64::from(delta));
    let over = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, y, n);
    let corrected = if delta < 0 {
        b.ins().iadd(y, n)
    } else {
        b.ins().isub(y, n)
    };
    b.ins().select(over, corrected, y)
}

#[derive(Clone, Copy, PartialEq)]
enum Access {
    Interior,
    Rolling,
    Seam,
    Single,
    EveryOther(i8),
}

use super::checks::Peak;

struct Row<'a> {
    nodes: &'a [Node],
    checks: &'a BTreeSet<usize>,
    values: BTreeMap<Key, Value>,
    loaded: &'a BTreeMap<usize, Value>,
    rows: &'a BTreeMap<[i8; 2], Value>,
    x: Value,
    x_bytes: BTreeMap<i8, Value>,
    n: Value,
    access: Access,
    repeated: Option<(usize, [Value; 2])>,
    peak: Option<Peak>,
    ops: usize,
}
impl Row<'_> {
    fn eval(&mut self, b: &mut FunctionBuilder<'_>, i: usize, mut d: Offset) -> Value {
        let key = (i, d);
        if let Some(v) = self.values.get(&key) {
            return *v;
        }
        let value = match self.nodes[i] {
            Node::Constant(_) | Node::Weight(..) => {
                let v = self.loaded[&i];
                if self.access == Access::Single {
                    b.ins().extractlane(v, 0)
                } else {
                    v
                }
            }
            Node::Grid(_) => {
                // Form the center on first use. Preloading every right pair
                // at row entry keeps all those vectors live together.
                if self.access == Access::Rolling
                    && d[0] == 0
                    && let Some(&left) = self.values.get(&(i, [-1, d[1], d[2]]))
                {
                    let right = self.eval(b, i, [1, d[1], d[2]]);
                    let center = gather(b, left, right, [1, 2]);
                    self.values.insert(key, center);
                    return center;
                }
                let row = self.rows[&[d[1], d[2]]];
                let base = match self.repeated {
                    Some((peer, addresses)) if i == peer => addresses[d[2] as usize],
                    _ => b.ins().iadd(self.loaded[&i], row),
                };
                if self.access == Access::Single {
                    let bytes = *self.x_bytes.entry(d[0]).or_insert_with(|| {
                        let index = wrap(b, self.x, d[0], self.n);
                        let bytes = b.ins().ishl_imm(index, 3);
                        b.func.preserve_value_placement(bytes);
                        bytes
                    });
                    let ptr = b.ins().iadd(base, bytes);
                    b.ins().load(types::F64, MemFlags::new(), ptr, 0)
                } else if let Access::EveryOther(phase) = self.access {
                    // The outputs belong to x+phase and x+phase+2.
                    // Round both reads down to an even coordinate, wrap
                    // the pair as a whole and take the same lane of each.
                    let delta = phase + d[0];
                    let start = 2 * delta.div_euclid(2);
                    let lane = delta.rem_euclid(2) as u8;
                    let [left, right] = [start, start + 2].map(|dx| {
                        let bytes = *self.x_bytes.entry(dx).or_insert_with(|| {
                            // EveryOther runs only after a power-of-two check.
                            // x is a multiple of four at most n-4, so both
                            // in-group pairs fit without masking.
                            let at = b.ins().iadd_imm(self.x, i64::from(dx));
                            let offset = if dx == 0 || dx == 2 {
                                at
                            } else {
                                let mask = b.ins().iadd_imm(self.n, -1);
                                b.ins().band(at, mask)
                            };
                            let value = b.ins().ishl_imm(offset, 3);
                            b.func.preserve_value_placement(value);
                            value
                        });
                        let ptr = b.ins().iadd(base, bytes);
                        b.ins().load(types::F64X2, MemFlags::new(), ptr, 0)
                    });
                    gather(b, left, right, [lane, lane + 2])
                } else if d[0] == 0 || matches!(self.access, Access::Interior | Access::Rolling) {
                    // Put the fixed displacement on the row, keeping
                    // one shared column address across all neighbors.
                    let row = b.ins().iadd_imm(base, i64::from(d[0]) * 8);
                    let offset = b.ins().ishl_imm(self.x, 3);
                    let ptr = b.ins().iadd(row, offset);
                    b.ins().load(types::F64X2, MemFlags::new(), ptr, 0)
                } else {
                    // The first and last pairs can straddle a row boundary.
                    let [l, r] = [d[0], d[0] + 1].map(|dx| {
                        let index = wrap(b, self.x, dx, self.n);
                        let bytes = b.ins().ishl_imm(index, 3);
                        let ptr = b.ins().iadd(base, bytes);
                        b.ins().load(types::F64, MemFlags::new(), ptr, 0)
                    });
                    let left = b.ins().splat(types::F64X2, l);
                    b.ins().insertlane(left, r, 1)
                }
            }
            Node::Shift(src, axis, delta) => {
                d[axis] += delta;
                self.eval(b, src, d)
            }
            Node::Binary(op, l, r) => {
                let left = self.eval(b, l, d);
                let right = self.eval(b, r, d);
                self.ops += 1;
                let value = f64_arithmetic(b, op, left, right);
                // Consume each pair where it is formed. Sinking all arithmetic
                // past the loads keeps every neighborhood live at once.
                b.func.preserve_value_placement(value);
                value
            }
            Node::Check(x) if !self.checks.contains(&i) => self.eval(b, x, d),
            Node::Check(x) => {
                let value = self.eval(b, x, d);
                self.peak.expect("checked private result").include(b, value);
                value
            }
        };
        self.values.insert(key, value);
        value
    }
}

pub(super) fn start(b: &mut FunctionBuilder<'_>) -> (Block, Value) {
    let zero = b.ins().iconst(types::I64, 0);
    from(b, zero)
}
fn from(b: &mut FunctionBuilder<'_>, zero: Value) -> (Block, Value) {
    let body = b.create_block();
    b.append_block_param(body, types::I64);
    b.ins().jump(body, &[zero.into()]);
    b.switch_to_block(body);
    (body, b.block_params(body)[0])
}
pub(super) fn end(b: &mut FunctionBuilder<'_>, body: Block, i: Value, step: i64, n: Value) {
    let done = b.create_block();
    let next = b.ins().iadd_imm(i, step);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, n);
    b.ins().brif(more, body, &[next.into()], done, &[]);
    b.switch_to_block(done);
}

fn row_offsets(
    b: &mut FunctionBuilder<'_>,
    n: Value,
    plane: Value,
    y: Value,
    z: Value,
    last: i8,
) -> BTreeMap<[i8; 2], Value> {
    let mut offsets = BTreeMap::new();
    for dz in -1..=last {
        let v = wrap(b, z, dz, n);
        let high = b.ins().imul(v, plane);
        for dy in -1..=1 {
            let v = wrap(b, y, dy, n);
            let low = b.ins().imul(v, n);
            let index = b.ins().iadd(low, high);
            offsets.insert([dy, dz], b.ins().ishl_imm(index, 3));
        }
    }
    offsets
}

impl Fusion {
    // The load is pointwise at every occurrence. The directory may only
    // substitute a whole contiguous row within one bit-identical block.
    fn center(&self, id: u32) -> Option<usize> {
        let i = self
            .graph
            .nodes
            .iter()
            .position(|n| matches!(n, Node::Grid(v) if *v == id))?;
        if self.metal || self.compression.is_some() || self.reuse.is_some_and(|r| r.id == id) {
            return None;
        }
        let mut taps = BTreeSet::new();
        if !visit(&self.graph, (self.root, [0; 3]), &mut taps)
            || taps.iter().any(|&(j, d)| i == j && d != [0; 3])
        {
            return None;
        }
        Some(i)
    }
    pub(in crate::native_artifact::program::compact) fn immutable_peer(
        &self,
        flow: &Flow,
    ) -> Option<u32> {
        let id = flow.inputs.iter().copied().find(|&id| {
            self.center(id).is_some() && !flow.defs.iter().any(|defs| defs.contains(&id))
        })?;
        flow.can_revisit(self.resume_site).then_some(id)
    }
    pub(super) fn load_inputs(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        count: Value,
        compact: Option<Value>,
        decline: Block,
    ) -> (BTreeMap<usize, Value>, BTreeMap<u32, View>) {
        let one = b.ins().iconst(types::I64, 1);
        let mut loaded = BTreeMap::new();
        let mut views = BTreeMap::new();
        for (i, node) in self.graph.nodes.iter().enumerate() {
            let lanes = |b: &mut FunctionBuilder<'_>, id| {
                let base = layout.slot(id);
                let lanes = std::array::from_fn(|j| words.read(b, base + j));
                View::from_lanes(b, lanes, decline)
            };
            let value = match *node {
                Node::Grid(id) => {
                    if let Some(data) = compact {
                        loaded.insert(i, data);
                        continue;
                    }
                    let v = lanes(b, id);
                    let row = b.ins().icmp(IntCC::Equal, v.rows, one);
                    let full = b.ins().icmp(IntCC::Equal, v.columns, count);
                    let ok = b.ins().band(row, full);
                    guard(b, ok, decline, INVALID);
                    let data = v.data;
                    views.insert(id, v);
                    data
                }
                Node::Weight(id, k) => {
                    let v = lanes(b, id);
                    let fits = b
                        .ins()
                        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, v.len, k as i64);
                    let row = b.ins().icmp(IntCC::Equal, v.rows, one);
                    let ok = b.ins().band(row, fits);
                    guard(b, ok, decline, INVALID);
                    let x = b
                        .ins()
                        .load(types::F64, MemFlags::new(), v.data, ((k - 1) * 8) as i32);
                    views.insert(id, v);
                    b.ins().splat(types::F64X2, x)
                }
                Node::Constant(id) => {
                    let v = words.read(b, layout.slot(id));
                    let x = b.ins().bitcast(types::F64, MemFlags::new(), v);
                    b.ins().splat(types::F64X2, x)
                }
                _ => continue,
            };
            loaded.insert(i, value);
        }
        (loaded, views)
    }

    pub(in crate::native_artifact::program::compact) fn emit<M: cranelift_module::Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        layout: &Layout,
        words: &Words,
        arrays: &Arrays,
        first: Value,
        count: Value,
        result: Option<&[Value]>,
        directory: Option<(u32, cranelift_codegen::ir::StackSlot)>,
        error: Block,
    ) -> Result<serde_json::Value, NativeCompileError> {
        // Try exclusive reuse before the caller allocates a full private
        // destination. Every miss still has the pristine source available.
        if result.is_none() && self.reuse.is_none() && self.compression.is_none() {
            return Ok(serde_json::Value::Null);
        }
        let decline = b.create_block();
        b.append_block_param(decline, types::I64);
        b.set_cold_block(decline);
        let n = words.read(b, layout.slot(self.side));
        let one = b.ins().iconst(types::I64, 1);
        let odd = b.ins().band_imm(n, 1);
        for (cc, v, k) in [
            (IntCC::Equal, first, 0),
            (IntCC::Equal, odd, 0),
            (IntCC::UnsignedGreaterThanOrEqual, n, 4),
            (
                IntCC::UnsignedLessThanOrEqual,
                n,
                if self.metal { 1024 } else { 1 << 18 },
            ),
        ] {
            let valid = b.ins().icmp_imm(cc, v, k);
            guard(b, valid, decline, INVALID);
        }
        let plane = b.ins().imul(n, n);
        let cube = b.ins().imul(plane, n);
        let exact = b.ins().icmp(IntCC::Equal, cube, count);
        guard(b, exact, decline, INVALID);
        for op in &self.graph.shapes {
            op.check_shape(b, [one, count], decline);
        }
        let (loaded, views) = self.load_inputs(b, words, layout, count, None, decline);
        if result.is_none()
            && let Some(c) = &self.compression
        {
            // Require complete periods and a power-of-two side so each
            // coordinate is a disjoint slice of the linear position.
            let digit = b.ins().iadd_imm(n, -1);
            let rest = b.ins().band(n, digit);
            let power = b.ins().icmp_imm(IntCC::Equal, rest, 0);
            guard(b, power, decline, INVALID);
            let phase = c.transfer.phase();
            let (positions, len) = if let Some(phase) = phase {
                c.transfer
                    .require_phase(module, b, words, layout, n, plane, phase, decline)?;
                (None, b.ins().ushr_imm(count, 3))
            } else {
                let positions = c
                    .transfer
                    .positions(module, b, words, layout, count, decline)?;
                (Some(positions), positions.len)
            };
            reuse::check_bounds(
                b,
                &self.graph.nodes,
                &loaded,
                count,
                c.exponent,
                Some((words, layout)),
                decline,
            );
            let dst = arrays.allocate(b, len, layout.ty(c.result).element()?, false, decline)?;
            // A full even/odd selection has a tight inner loop. Move
            // its proven inputs out of the large source frame once.
            let leaf = if self.metal {
                self.offload(
                    module,
                    b,
                    &self.graph,
                    &loaded,
                    n,
                    dst[0],
                    metal::Domain::Select(phase.expect("proved phase")),
                    error,
                    error,
                )?;
                serde_json::json!({"selected":{"metal":true}})
            } else if phase.is_some() && loaded.len() <= 14 {
                let team =
                    (self.workers > 1).then(|| (arrays.heap, self.workers, b.ins().ushr_imm(n, 1)));
                let code = leaf::outline(
                    module,
                    b,
                    &self.graph,
                    &loaded,
                    vec![n, dst[0]],
                    None,
                    false,
                    team,
                    |b, params, values, range| {
                        let side = params[0];
                        let plane = b.ins().imul(side, side);
                        self.emit_selected(b, values, side, plane, phase, None, params[1], range);
                        None
                    },
                )?;
                serde_json::json!({"selected":{"code_bytes":code.code,"stack_bytes":code.stack}})
            } else {
                self.emit_selected(b, &loaded, n, plane, phase, positions, dst[0], None);
                serde_json::Value::Null
            };
            let output = [dst[0], len, dst[2], one, len, dst[5]];
            arrays.retain(b, output[ARRAY_OWNER]);
            arrays::write(words, b, layout.slot(c.result), &output);
            arrays.retire(b, words, &c.retire, error);
            b.ins().jump(c.after, &[]);
            b.switch_to_block(decline);
            return Ok(leaf);
        }
        let pruning = self.cut.as_ref().filter(|_| {
            result.is_none() || (self.checks.len() == 1 && self.checks.contains(&self.root))
        });
        let graph = if let Some(cut) = pruning {
            cut.guard(b, &loaded, decline);
            if result.is_some() {
                cut.preflight(b, &loaded, &self.graph.nodes, count, words, layout, decline);
            }
            &cut.graph
        } else {
            &self.graph
        };
        let mut window = None;
        let target;
        let mut certified = None;
        let no_checks = BTreeSet::new();
        let (result, checks) = match result {
            Some(fresh) => (fresh, &self.checks),
            None => {
                let reuse = self.reuse.expect("prevalidated last-use candidate");
                let (view, bound) = reuse.admit(
                    module,
                    b,
                    arrays,
                    words,
                    layout,
                    &self.graph.nodes,
                    &loaded,
                    &views,
                    count,
                    decline,
                )?;
                target = view;
                certified = Some(bound);
                if reuse.window {
                    window = Some(reuse::Window::new(
                        b, arrays, layout, reuse.id, target[0], plane, decline,
                    )?);
                }
                (target.as_slice(), &no_checks)
            }
        };
        let peer = directory.and_then(|(id, slot)| self.center(id).map(|index| (index, slot)));
        let mut leaf = None;
        let measured;
        let saved = if self.metal {
            let domain = if certified.is_some() {
                metal::Domain::Update(self.reuse.unwrap().id)
            } else if self.transfers {
                metal::Domain::Planes
            } else {
                metal::Domain::Full
            };
            measured = self.offload(
                module,
                b,
                graph,
                &loaded,
                n,
                result[0],
                domain,
                if certified.is_some() { error } else { decline },
                error,
            )?;
            0
        } else if window.is_none()
            && let Some((saved, code, stack, exponent)) = self.strips(
                graph,
                module,
                b,
                &loaded,
                checks,
                n,
                result[0],
                peer,
                arrays.heap,
            )?
        {
            measured = exponent;
            leaf = Some(serde_json::json!({"code_bytes":code,"stack_bytes":stack}));
            saved
        } else {
            let repeated = peer.map(|(i, slot)| {
                let directory = b.ins().stack_addr(types::I64, slot, 0);
                let table = crate::native_artifact::program::codegen::Repeated::prepare(
                    b, directory, loaded[&i], count,
                );
                (i, table)
            });
            let peak = Peak::start(b, checks);
            let (planes, z) = start(b);
            let destinations = window.as_ref().map(|w| w.destinations(b, z));
            let (rows, y) = start(b);
            let offsets = row_offsets(b, n, plane, y, z, 2);
            let rows_for_peer = repeated.as_ref().map(|(i, table)| {
                let bytes = b.ins().ishl_imm(n, 3);
                let addresses = [0, 1].map(|dz| {
                    let offset = table.offset(b, offsets[&[0, dz]], bytes);
                    b.ins().iadd(loaded[i], offset)
                });
                (*i, addresses)
            });
            // On an even row only pairs 0 and n-2 can straddle a seam.
            // Split them off so both lanes of an interior neighbor can
            // use one contiguous vector load. Plane writes remain private
            // until all reads of that plane have completed.
            let split = self
                .graph
                .nodes
                .iter()
                .any(|v| matches!(v, Node::Shift(_, 0, -1 | 1)));
            let last = b.ins().iadd_imm(n, -2);
            let mut taps = BTreeSet::new();
            visit(graph, (self.root, [0; 3]), &mut taps);
            let reads = taps
                .into_iter()
                .filter(|&(i, _)| matches!(self.graph.nodes[i], Node::Grid(_)))
                .flat_map(|(i, [x, y, z])| [(i, [x, y, z]), (i, [x, y, z + 1])])
                .collect::<BTreeSet<_>>();
            let saved = self.emit_rows(
                graph,
                b,
                &loaded,
                checks,
                n,
                &offsets,
                rows_for_peer,
                &reads,
                split,
                last,
                PlaneOutput::Pair {
                    data: result[0],
                    y,
                    destinations,
                },
                peak,
            );
            end(b, rows, y, 1, n);
            if let Some(w) = &window {
                w.advance(b, z);
            }
            end(b, planes, z, 2, n);
            measured = peak.map(|p| p.finish(b));
            if let Some(w) = window {
                w.finish(b, arrays, n, error);
            }
            saved
        };
        if let Some(e) = measured {
            // Replay the source to recover the exact failure site. Only
            // a private result can reach this path with outstanding checks.
            let ok = b.ins().icmp_imm(IntCC::NotEqual, e, 0);
            guard(b, ok, decline, STATUS_ARITHMETIC);
        }
        let output = [result[0], count, result[2], one, count, result[5]];
        arrays.retain(b, output[ARRAY_OWNER]);
        arrays::write(words, b, self.output, &output);
        if let Some(e) = measured
            && self.checks.contains(&self.root)
            && let Some(bound) = words.view_bound(self.output)
        {
            b.def_var(bound, e);
        } else if let Some(bound) = certified {
            self.certify(b, words, bound);
        }
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(self.after, &[]);
        b.switch_to_block(decline);
        let bounded_inputs = self.graph.nodes.iter().filter(|node| {
            matches!(node, Node::Grid(id) if words.view_bound(layout.slot(*id)).is_some())
        }).count();
        Ok(
            serde_json::json!({"metal":self.metal,"worker_limit":self.workers,"maps":self.graph.maps,"nodes":self.graph.nodes.len(),
            "strips":leaf,"zero_terms":pruning.is_some(),
            "measured_bound_output": measured.is_some() && self.checks.contains(&self.root)
                && words.view_bound(self.output).is_some(),
            "tracked_bound_inputs":bounded_inputs,
            "tracked_bound_output": self.reuse.is_some() && words.view_bound(self.output).is_some()
                && reuse::growth(&self.graph.nodes, self.root).is_some(),
            "checked_nodes":self.graph.nodes.iter().filter(|node|matches!(node,Node::Check(_))).count(),
            "compression_bound": self.compression.as_ref().map(|c|c.exponent),
            "repeated_input":directory.filter(|_|peer.is_some()).map(|(id,_)|id),
            "compression_phase":self.compression.as_ref().and_then(|c|c.transfer.phase()),
            "reuse": self.reuse.filter(|_|self.compression.is_none()).map(|r| serde_json::json!({"planes": if r.window {4} else {0}, "exponent": r.exponent})),
            "required_checks":self.checks.len(), "saved_vector_ops":saved}),
        )
    }

    fn emit_rows(
        &self,
        graph: &Graph,
        b: &mut FunctionBuilder<'_>,
        loaded: &BTreeMap<usize, Value>,
        checks: &BTreeSet<usize>,
        n: Value,
        offsets: &BTreeMap<[i8; 2], Value>,
        rows_for_peer: Option<(usize, [Value; 2])>,
        reads: &BTreeSet<Key>,
        split: bool,
        last: Value,
        output: PlaneOutput<'_>,
        peak: Option<Peak>,
    ) -> usize {
        // In a step of two columns, the right pair becomes exactly
        // the next left pair. If both are already available their
        // inner lanes give the center without another memory read.
        let overlap = reads
            .iter()
            .filter_map(|&(i, [x, y, z])| {
                (x == -1 && reads.contains(&(i, [1, y, z]))).then_some((i, y, z))
            })
            .collect::<Vec<_>>();
        let carry = overlap.len() <= MAX_CARRIED_PAIRS;
        let mut saved = 0;
        // This bank belongs to only this row in the band. Two complete
        // seed planes precede a steady read. Never replace a cached pair
        // until both of its old values have been loaded.
        let band = match output {
            PlaneOutput::Pair { .. } => None,
            PlaneOutput::Single { bank, .. } => bank,
        };

        // A bank may only be used one plane before and after its
        // definition. Do not load an unused center on every iteration.
        let mut live = BTreeSet::new();
        if band.is_some_and(|s| s.steady) {
            assert!(visit(graph, (self.root, [0; 3]), &mut live));
        }
        for edge in [false, true] {
            if edge && !split {
                break;
            }
            let pairs = b.create_block();
            let done = b.create_block();
            let x = b.append_block_param(pairs, types::I64);
            let first = b
                .ins()
                .iconst(types::I64, if split && !edge { 2 } else { 0 });
            let bound = if split { last } else { n };
            let nonempty = b.ins().icmp(IntCC::UnsignedLessThan, first, bound);
            let mut initial = vec![first.into()];
            let mut values = BTreeMap::new();
            if !edge && carry {
                for &(i, y, z) in &overlap {
                    let base = b.ins().iadd(loaded[&i], offsets[&[y, z]]);
                    let seed = b.ins().load(types::F64X2, MemFlags::new(), base, 8);
                    initial.push(seed.into());
                    let value = b.append_block_param(pairs, types::F64X2);
                    values.insert((i, [-1, y, z]), value);
                }
            }
            b.ins().brif(nonempty, pairs, &initial, done, &[]);
            b.switch_to_block(pairs);
            let delta = b.ins().ishl_imm(x, 3);
            if let Some(band) = band.filter(|band| band.steady) {
                for (&node, [a, c]) in band.plan.iter().zip(&band.slots) {
                    for (dz, base) in [(-1, *a), (0, *c)] {
                        if !live.contains(&(node, [0, 0, dz])) {
                            continue;
                        }
                        let p = b.ins().iadd(base, delta);
                        let v = b.ins().load(types::F64X2, MemFlags::new(), p, 0);
                        values.insert((node, [0, 0, dz]), v);
                    }
                }
            }
            let mut row = Row {
                nodes: &graph.nodes,
                checks,
                values,
                loaded,
                rows: offsets,
                x,
                x_bytes: BTreeMap::new(),
                n,
                repeated: rows_for_peer,
                access: if edge {
                    Access::Seam
                } else if split && carry {
                    Access::Rolling
                } else {
                    Access::Interior
                },
                peak,
                ops: 0,
            };
            let a = row.eval(b, self.root, [0, 0, 0]);
            let per_plane = row.ops;
            let other = match output {
                PlaneOutput::Pair { .. } => Some(row.eval(b, self.root, [0, 0, 1])),
                PlaneOutput::Single { .. } => {
                    if let Some(band) = &band {
                        for (&node, [base, _]) in band.plan.iter().zip(&band.slots) {
                            let p = b.ins().iadd(*base, delta);
                            let v = row.eval(b, node, [0, 0, 1]);
                            b.ins().store(MemFlags::new(), v, p, 0);
                        }
                    }
                    None
                }
            };
            let bytes = delta;
            if let PlaneOutput::Pair {
                data,
                y,
                destinations,
            } = output
            {
                let c = other.expect("paired output");
                if let Some(targets) = destinations {
                    let start = b.ins().imul(y, n);
                    let start = b.ins().ishl_imm(start, 3);
                    let address = b.ins().iadd(start, bytes);
                    for (dst, v) in targets.into_iter().zip([a, c]) {
                        let ptr = b.ins().iadd(dst, address);
                        b.ins().store(MemFlags::new(), v, ptr, 0);
                    }
                } else {
                    let dest = b.ins().iadd(data, bytes);
                    for (i, v) in [(0, a), (1, c)] {
                        let ptr = b.ins().iadd(dest, offsets[&[0, i]]);
                        b.ins().store(MemFlags::new(), v, ptr, 0);
                    }
                }
                saved = 2 * per_plane - row.ops;
            } else if let PlaneOutput::Single { data, .. } = output {
                let dst = b.ins().iadd(data, offsets[&[0, 0]]);
                let p = b.ins().iadd(dst, delta);
                b.ins().store(MemFlags::new(), a, p, 0);
            }
            if edge {
                let left = b.ins().icmp_imm(IntCC::Equal, x, 0);
                b.ins().brif(left, pairs, &[last.into()], done, &[]);
            } else {
                let next = b.ins().iadd_imm(x, 2);
                let more = b.ins().icmp(IntCC::UnsignedLessThan, next, bound);
                let mut args = vec![next.into()];
                if carry {
                    for &(i, y, z) in &overlap {
                        args.push(row.values[&(i, [1, y, z])].into());
                    }
                }
                b.ins().brif(more, pairs, &args, done, &[]);
            }
            b.switch_to_block(done);
        }
        saved
    }
}
