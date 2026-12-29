use super::*;
use cranelift_codegen::ir::MemFlags;

// The shared pairs at x-1 and x+1 already contain x and x+1 in
// their inner lanes. A byte extract preserves every bit of both words,
// including NaN payloads and the sign of zero.
fn center_pair(b: &mut FunctionBuilder<'_>, left: Value, right: Value) -> Value {
    use cranelift_codegen::ir::{ConstantData, Endianness};
    let flags = MemFlags::new().with_endianness(Endianness::Little);
    let a = b.ins().bitcast(types::I8X16, flags, left);
    let d = b.ins().bitcast(types::I8X16, flags, right);
    let lanes: [u8; 16] = std::array::from_fn(|lane| lane as u8 + 8);
    let mask = b
        .func
        .dfg
        .immediates
        .push(ConstantData::from(lanes.as_slice()));
    let mixed = b.ins().shuffle(a, d, mask);
    b.ins().bitcast(types::F64X2, flags, mixed)
}

// Previous, current and next coordinate in one periodic dimension.
fn neighbors(b: &mut FunctionBuilder<'_>, at: Value, step: Value, end: Value) -> [Value; 3] {
    let first = b.ins().icmp_imm(IntCC::Equal, at, 0);
    let before = b.ins().select(first, end, at);
    let before = b.ins().isub(before, step);
    let next = b.ins().iadd(at, step);
    let wraps = b.ins().icmp(IntCC::Equal, next, end);
    let zero = b.ins().iconst(types::I64, 0);
    let after = b.ins().select(wraps, zero, next);
    [before, at, after]
}

impl PeriodicShape {
    // The caller checks the same shape before considering an in-place
    // destination. The outlined leaf also admits fresh private results.
    pub(in crate::native_artifact::program) fn matches(
        self,
        b: &mut FunctionBuilder<'_>,
        captures: &BTreeMap<u32, Value>,
        first: Value,
        count: Value,
    ) -> Value {
        let n = captures[&self.side];
        let plane = b.ins().imul(n, n);
        let size = if self.dimensions == 3 {
            b.ins().imul(plane, n)
        } else {
            plane
        };
        let mut valid = b.ins().icmp(IntCC::Equal, count, size);
        let odd = b.ins().band_imm(n, 1);
        for (kind, v, k) in [
            (IntCC::Equal, first, 0),
            (IntCC::UnsignedGreaterThanOrEqual, n, i64::from(MIN)),
            (IntCC::UnsignedLessThanOrEqual, n, MAX),
            (IntCC::Equal, odd, 0),
        ] {
            let check = b.ins().icmp_imm(kind, v, k);
            valid = b.ins().band(valid, check);
        }
        valid
    }
}

impl Periodic {
    // A borrowed destination cannot be discarded after the first store.
    // Repair nonfinite pairs from the original reads before either store,
    // so payload selection follows scalar evaluation without a full replay.
    fn repair(
        &self,
        runs: &RangeRuns<'_>,
        b: &mut FunctionBuilder<'_>,
        v: Value,
        fixed: &BTreeMap<u32, Value>,
        mut read: impl FnMut(&mut FunctionBuilder<'_>, u32, u8) -> Value,
        peer: Option<(Value, Op, bool)>,
        i: Value,
    ) -> Value {
        let slow = b.create_block();
        b.set_cold_block(slow);
        let done = b.create_block();
        let pair = b.append_block_param(done, types::F64X2);
        crate::native_artifact::program::codegen::numeric_product_epilogues::finite(
            b, v, true, slow,
        );
        b.ins().jump(done, &[v.into()]);
        b.switch_to_block(slow);
        let [x, y] = [0, 1].map(|lane| {
            let captures = fixed
                .iter()
                .map(|(&id, &v)| (id, b.ins().extractlane(v, lane)))
                .collect();
            let value = runs.evaluate(
                b,
                captures,
                &self.floats,
                |_, _, _| {},
                |b, site| read(b, site, lane),
            );
            let offset = b.ins().iadd_imm(i, i64::from(lane) * 8);
            packed::combine_cell(b, peer, offset, 1, false, value)
        });
        let v = b.ins().splat(types::F64X2, x);
        let v = b.ins().insertlane(v, y, 1);
        b.ins().jump(done, &[v.into()]);
        b.switch_to_block(done);
        pair
    }

    pub(in crate::native_artifact::program::codegen::numeric_map_dots::cells::runs) fn emit(
        &self,
        runs: &RangeRuns<'_>,
        b: &mut FunctionBuilder<'_>,
        first: Value,
        count: Value,
        output: Value,
        matrices: &[[Value; 4]],
        captures: &BTreeMap<u32, Value>,
        combine: Option<(Value, Op, bool)>,
        reusable: bool,
        directory: Option<(usize, Value)>,
        window: Option<[Value; 4]>,
        fallback: Block,
        miss: Block,
    ) -> Option<(usize, usize)> {
        let valid = self.shape.matches(b, captures, first, count);
        require(b, valid, fallback);
        let n = captures[&self.shape.side];
        let plane = b.ins().imul(n, n);
        let size = count;
        let mut fixed = BTreeMap::new();
        let mut constants = BTreeMap::new();
        let mut taps = BTreeMap::new();
        for read in &runs.region.reads {
            let Some(tap) = self.taps.get(&read.site) else {
                continue;
            };
            let [base, len, ..] = matrices[read.matrix];
            match *tap {
                Tap::Fixed(k) => {
                    let valid =
                        b.ins()
                            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, len, i64::from(k));
                    require(b, valid, miss);
                    let x = b.ins().load(types::F64, MemFlags::new(), base, (k - 1) * 8);
                    constants.insert(read.site, b.ins().splat(types::F64X2, x));
                }
                Tap::Offset([x, y, z]) => {
                    let valid = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, len, size);
                    require(b, valid, miss);
                    taps.insert(read.site, ((read.matrix, y, z), x));
                }
            }
        }
        for (&id, &word) in captures {
            if runs.plan.values()[id as usize].scalar_kind() == Some(Kind::F64) {
                let x = b.ins().bitcast(types::F64, MemFlags::new(), word);
                fixed.insert(id, b.ins().splat(types::F64X2, x));
            }
        }
        let flags = MemFlags::new();
        let plan = self.reuse(runs);
        let repeated = directory.map(|(index, table)| {
            (
                index,
                repeated::Repeated::prepare(b, table, matrices[index][0], size),
            )
        });
        let masks = ResultMasks::new(b);
        let bytes = b.ins().ishl_imm(n, 3);
        let stop = b.ins().iadd_imm(bytes, -16);
        b.func.preserve_value_placement(stop);
        let reuse_center = cfg!(all(target_arch = "aarch64", target_endian = "little"));
        let row = |b: &mut FunctionBuilder<'_>,
                   y: Value,
                   z: Value,
                   band: Option<bands::Band<'_, reuse::Reuse>>,
                   reusable: bool| {
            let zero = b.ins().iconst(types::I64, 0);
            let row = b.ins().iadd(y, z);
            let ys = neighbors(b, y, n, plane);
            let zs = neighbors(b, z, plane, size);
            let row_bytes = b.ins().ishl_imm(row, 3);
            let result = b.ins().iadd(output, row_bytes);
            let peer = combine.map(|(base, op, left)| (b.ins().iadd(base, row_bytes), op, left));

            let mut bases = BTreeMap::new();
            for &(key @ (matrix, dy, dz), _) in taps.values() {
                bases.entry(key).or_insert_with(|| {
                    let offset = b.ins().iadd(ys[(dy + 1) as usize], zs[(dz + 1) as usize]);
                    let position = b.ins().ishl_imm(offset, 3);
                    let position = match &repeated {
                        Some((index, dir)) if *index == matrix => dir.offset(b, position, bytes),
                        _ => position,
                    };
                    b.ins().iadd(matrices[matrix][0], position)
                });
            }
            let list = band
                .as_ref()
                .filter(|cache| cache.steady)
                .map_or(&self.floats, |cache| &cache.plan.steady);
            let inner = b.create_block();
            let i = b.append_block_param(inner, types::I64);
            let end = b.create_block();
            let mut seeds = vec![zero.into()];
            let mut carry = BTreeMap::new();
            let mut wrap = BTreeMap::new();
            for (&key, &base) in &bases {
                if !taps
                    .iter()
                    .any(|(&site, &(k, d))| list.contains(&site) && k == key && d != 0)
                {
                    continue;
                }
                let last = b.ins().iadd(base, bytes);
                let last = b.ins().load(types::F64, flags, last, -8);
                let first = b.ins().load(types::F64, flags, base, 0);
                let x = b.ins().splat(types::F64X2, last);
                let pair = b.ins().insertlane(x, first, 1);
                wrap.insert(key, pair);
                if taps
                    .iter()
                    .any(|(&site, &(k, d))| list.contains(&site) && k == key && d < 0)
                {
                    seeds.push(pair.into());
                    carry.insert(key, b.append_block_param(inner, types::F64X2));
                }
            }

            let cell = |b: &mut FunctionBuilder<'_>, i: Value, left: &BTreeMap<_, Value>, tail| {
                let mut reads = BTreeMap::new();
                let right = b.ins().iadd_imm(i, 8);
                b.func.preserve_value_placement(right);
                let mut next = BTreeMap::new();
                let mut initial = fixed.clone();
                // Read every delayed operand before overwriting the oldest bank.
                if let Some(cache) = &band
                    && cache.steady
                {
                    for (&key, &(i_cache, z)) in &cache.plan.fetch {
                        let ptr = b.ins().iadd(cache.slots[i_cache][z], i);
                        let v = b.ins().load(types::F64X2, flags, ptr, 0);
                        initial.insert(key, v);
                    }
                }
                let value = runs.evaluate(
                    b,
                    initial,
                    list,
                    |b, id, v| {
                        if let Some(cache) = &band
                            && let Some(&k) = cache.plan.save.get(&id)
                        {
                            let ptr = b.ins().iadd(cache.slots[k][0], i);
                            b.ins().store(flags, v, ptr, 0);
                        }
                    },
                    |b, site| {
                        let v = if let Some(&(key, dx)) = taps.get(&site) {
                            let mut ahead = |b: &mut FunctionBuilder<'_>| {
                                if tail {
                                    return wrap[&key];
                                }
                                *next.entry(key).or_insert_with(|| {
                                    let addr = b.ins().iadd(bases[&key], right);
                                    b.ins().load(types::F64X2, flags, addr, 0)
                                })
                            };
                            match dx {
                                -1 => left[&key],
                                1 => ahead(b),
                                0 if reuse_center && left.contains_key(&key) => {
                                    let right = ahead(b);
                                    center_pair(b, left[&key], right)
                                }
                                _ => {
                                    let addr = b.ins().iadd(bases[&key], i);
                                    b.ins().load(types::F64X2, flags, addr, 0)
                                }
                            }
                        } else {
                            constants[&site]
                        };
                        if reusable {
                            reads.insert(site, v);
                        }
                        v
                    },
                );
                let v = packed::combine_cell(b, peer, i, 1, true, value);
                let v = if reusable {
                    self.repair(
                        runs,
                        b,
                        v,
                        &fixed,
                        |b, site, lane| {
                            // Reuse eliminates some input reads. For an exceptional pair,
                            // reload their original words before either destination store.
                            if let Some(&v) = reads.get(&site).or_else(|| constants.get(&site)) {
                                return b.ins().extractlane(v, lane);
                            }
                            let &(key, dx) = &taps[&site];
                            let shift = (dx as i64 + i64::from(lane)) * 8;
                            let base = bases[&key];
                            let offset = b.ins().iadd_imm(i, shift);
                            let addr = b.ins().iadd(base, offset);
                            let bound = b.ins().iadd(base, bytes);
                            let addr = if shift < 0 {
                                let front = b.ins().icmp_imm(IntCC::Equal, i, 0);
                                let last = b.ins().iadd_imm(bound, -8);
                                b.ins().select(front, last, addr)
                            } else if shift == 16 && tail {
                                base
                            } else {
                                addr
                            };
                            b.ins().load(types::F64, flags, addr, 0)
                        },
                        peer,
                        i,
                    )
                } else {
                    masks.push(b, v, true);
                    v
                };
                let addr = b.ins().iadd(result, i);
                b.ins().store(flags, v, addr, 0);
                if !tail {
                    for &key in carry.keys() {
                        next.entry(key).or_insert_with(|| {
                            let addr = b.ins().iadd(bases[&key], right);
                            b.ins().load(types::F64X2, flags, addr, 0)
                        });
                    }
                }
                next
            };
            b.ins().jump(inner, &seeds);
            b.switch_to_block(inner);
            let next = cell(b, i, &carry, false);
            let j = b.ins().iadd_imm(i, 16);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, j, stop);
            let mut args = vec![j.into()];
            for key in carry.keys() {
                args.push(next[key].into());
            }
            b.ins().brif(more, inner, &args, end, &[]);
            b.switch_to_block(end);
            cell(b, stop, &next, true);
        };
        bands::emit(
            b,
            plan.as_ref().map(|p| (p, p.save.len())),
            n,
            plane,
            size,
            window,
            |b, y, z, band| row(b, y, z, band, reusable),
        );
        if !reusable {
            if window.is_some() {
                // A different window may already have consumed its peer.
                // Replay just this private window before its inputs change.
                let retry = b.create_block();
                b.set_cold_block(retry);
                let done = b.create_block();
                masks.validate(b, retry);
                b.ins().jump(done, &[]);
                b.switch_to_block(retry);
                bands::emit(b, None, n, plane, size, window, |b, y, z, band| {
                    row(b, y, z, band, true)
                });
                b.ins().jump(done, &[]);
                b.switch_to_block(done);
            } else {
                masks.validate(b, miss);
            }
        }
        plan.map(|p| (p.save.len(), p.saved_ops))
    }
}
