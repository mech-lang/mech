//! Emit the inner loop only after checking a complete index run.
use super::*;
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::MemFlags;

impl RangeRuns<'_> {
    // A common invariant row plus two different unit-stride coordinates
    // often denotes overlapping left and right windows. Use this only as a
    // scheduling hint: the emitted code checks the exact address difference
    // before carrying a pair to the next iteration.
    fn neighbors(&self, floats: &[u32]) -> Vec<(u32, u32)> {
        let mut sums = BTreeMap::new();
        for &site in &self.region.steps {
            if let Action::Scalar(Scalar::Primitive {
                op: Op::U64Add,
                operands,
                output,
            }) = self.plan.blocks()[site as usize].action()
            {
                sums.insert(output.get(), [operands[0].get(), operands[1].get()]);
            }
        }
        let mut rows = BTreeMap::<_, Vec<(u32, u32)>>::new();
        for read in &self.region.reads {
            let index = read.indices[0];
            if self.stride[&index] != 1 || !floats.contains(&read.site) {
                continue;
            }
            let Some(&[a, d]) = sums.get(&index) else {
                continue;
            };
            let (base, column) = if self.stride[&a] == 0 { (a, d) } else { (d, a) };
            let row = sums.get(&base).copied().unwrap_or([base, base]);
            rows.entry((read.matrix, row))
                .or_default()
                .push((column, read.site));
        }
        let mut pairs = BTreeMap::<_, Vec<_>>::new();
        for row in rows.values() {
            for (i, &(x, left)) in row.iter().enumerate() {
                for &(y, right) in &row[i + 1..] {
                    if x != y {
                        pairs.entry((x, y)).or_default().push((left, right));
                    }
                }
            }
        }
        pairs
            .into_values()
            .max_by_key(Vec::len)
            .filter(|p| p.len() >= 2)
            .unwrap_or_default()
            .into_iter()
            .take(10)
            .collect()
    }

    fn overlap_sites(&self, floats: &[u32]) -> Option<[u32; 3]> {
        if !cfg!(all(target_arch = "aarch64", target_endian = "little"))
            || self.stride[&self.region.element] != 1
        {
            return None;
        }
        let mut reads = self
            .region
            .reads
            .iter()
            .filter(|r| floats.contains(&r.site));
        let middle = reads.next()?;
        let left = reads.next()?;
        let right = reads.next()?;
        if reads.next().is_some()
            || [middle, left, right]
                .iter()
                .any(|r| r.matrix != middle.matrix || self.stride[&r.indices[0]] != 2)
        {
            return None;
        }
        Some([middle.site, left.site, right.site])
    }

    pub(in crate::native_artifact::program) fn has_overlapping_reads(&self) -> bool {
        self.nodes.iter().any(|node| {
            matches!(
                self.plan.blocks()[node.site as usize].action(),
                Action::CollectionPush { .. }
            ) && self.overlap_sites(&node.floats).is_some()
        })
    }

    // Adjacent stride-two streams can use the same input words. The
    // read order is a scheduling hint only. The addresses are checked
    // after the ordinary range proof for this particular path and run.
    fn overlapping(
        &self,
        b: &mut FunctionBuilder<'_>,
        floats: &[u32],
        streams: &BTreeMap<u32, Variable>,
        captures: &BTreeMap<u32, Value>,
        masks: ResultMasks,
        output: Value,
        n: Value,
        combine: Option<(Value, Op, bool)>,
        scalar: Block,
        done: Block,
    ) {
        use crate::native_artifact::program::codegen::numeric_transpose::interleave;
        let Some([mid, low, high]) = self.overlap_sites(floats) else {
            return;
        };
        let base = b.use_var(streams[&low]);
        let mut ok = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, n, 4);
        for (site, offset) in [(mid, 8), (high, 16)] {
            let addr = b.use_var(streams[&site]);
            let expected = b.ins().iadd_imm(base, offset);
            let matches = b.ins().icmp(IntCC::Equal, addr, expected);
            ok = b.ins().band(ok, matches);
        }
        let end = b.ins().band_imm(n, -4);
        let bulk = b.create_block();
        let at = b.append_block_param(bulk, types::I64);
        let ordinary = b.create_block();
        let seed = b.create_block();
        b.ins().brif(ok, seed, &[], ordinary, &[]);
        b.switch_to_block(seed);
        let flags = MemFlags::new();
        let mut fixed = BTreeMap::new();
        for (&id, &word) in captures {
            if self.plan.values()[id as usize].scalar_kind() == Some(Kind::F64) {
                let x = b.ins().bitcast(types::F64, flags, word);
                fixed.insert(id, b.ins().splat(types::F64X2, x));
            }
        }
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(bulk, &[zero.into()]);
        b.switch_to_block(bulk);
        // For four outputs, the low stream needs words 0,2,4,6 and the
        // high stream needs 2,4,6,8. The last load ends at word 8, which
        // the high stream has proved in bounds. No padding is required.
        let offset = b.ins().ishl_imm(at, 4);
        let src = b.ins().iadd(base, offset);
        let (a, d) = b.ins().load_f64x2_pair(types::F64X2, flags, src, 0);
        let (e, f) = b.ins().load_f64x2_pair(types::F64X2, flags, src, 32);
        let last = b.ins().load(types::F64X2, flags, src, 56);
        let [x0, x1] = interleave(b, a, d);
        let [x4, x5] = interleave(b, e, f);
        let x2 = interleave(b, d, e)[0];
        let x6 = interleave(b, x4, last)[1];
        let bytes = b.ins().ishl_imm(at, 3);
        let second = b.ins().iadd_imm(bytes, 16);
        let [first, next] = [(bytes, x0, x1, x2), (second, x4, x5, x6)].map(|(offset, l, m, h)| {
            let value = self.evaluate(
                b,
                fixed.clone(),
                floats,
                |_, _, _| {},
                |_, site| {
                    if site == low {
                        l
                    } else if site == mid {
                        m
                    } else {
                        h
                    }
                },
            );
            let v = combine_cell(b, combine, offset, 1, true, value);
            masks.push(b, v, true);
            v
        });
        let dest = b.ins().iadd(output, bytes);
        b.ins().store_f64x2_pair(flags, first, next, dest, 0);
        let next = b.ins().iadd_imm(at, 4);
        let again = b.ins().icmp(IntCC::UnsignedLessThan, next, end);
        let rest = b.create_block();
        b.ins().brif(again, bulk, &[next.into()], rest, &[]);
        b.switch_to_block(rest);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, n);
        b.ins().brif(more, scalar, &[next.into()], done, &[]);
        b.switch_to_block(ordinary);
    }

    pub(super) fn inner(
        &self,
        b: &mut FunctionBuilder<'_>,
        floats: &[u32],
        streams: &BTreeMap<u32, Variable>,
        captures: &BTreeMap<u32, Value>,
        masks: ResultMasks,
        output: Value,
        n: Value,
        combine: Option<(Value, Op, bool)>,
    ) -> Result<(), NativeCompileError> {
        let step = self.stride[&self.region.element];
        let windows = self.neighbors(floats);
        let invariant: BTreeMap<_, _> = self
            .region
            .reads
            .iter()
            .filter(|read| self.stride[&read.indices[0]] == 0 && floats.contains(&read.site))
            .map(|read| {
                let base = b.use_var(streams[&read.site]);
                (
                    read.site,
                    b.ins().load(types::F64, MemFlags::new(), base, 0),
                )
            })
            .collect();
        let emit = |b: &mut FunctionBuilder<'_>, i: Value, vector: bool, carried: &[Value]| {
            let mut loaded = BTreeMap::new();
            let mut values = BTreeMap::new();
            let word = |b: &mut FunctionBuilder<'_>, id| {
                let scalar = b.ins().bitcast(types::F64, MemFlags::new(), captures[&id]);
                if vector {
                    b.ins().splat(types::F64X2, scalar)
                } else {
                    scalar
                }
            };
            let bytes = b.ins().ishl_imm(i, 3);
            for &site in floats {
                match self.plan.blocks()[site as usize].action() {
                    Action::LibraryCall { output, .. } => {
                        let r = self
                            .region
                            .reads
                            .iter()
                            .find(|r| r.site == site)
                            .expect("closed read");
                        let stride = self.stride[&r.indices[0]];
                        let base = b.use_var(streams[&site]);
                        let offset = b.ins().imul_imm(bytes, i64::from(stride));
                        let address = b.ins().iadd(base, offset);
                        let value = if let Some(&v) = invariant.get(&site) {
                            if vector {
                                b.ins().splat(types::F64X2, v)
                            } else {
                                v
                            }
                        } else if vector
                            && let Some(index) = windows.iter().position(|&(left, _)| left == site)
                        {
                            carried[index]
                        } else if !vector {
                            b.ins().load(types::F64, MemFlags::new(), address, 0)
                        } else if stride == 2 {
                            // Both selected cells and the intervening word
                            // are within this checked contiguous input.
                            let first = b.ins().load(types::F64X2, MemFlags::new(), address, 0);
                            let second = b.ins().load(types::F64, MemFlags::new(), address, 16);
                            b.ins().insertlane(first, second, 1)
                        } else if stride == 1 {
                            b.ins().load(types::F64X2, MemFlags::new(), address, 0)
                        } else {
                            let first = b.ins().load(types::F64, MemFlags::new(), address, 0);
                            let pair = b.ins().splat(types::F64X2, first);
                            if stride == 0 {
                                pair
                            } else {
                                let second = b.ins().load(types::F64, MemFlags::new(), address, 16);
                                b.ins().insertlane(pair, second, 1)
                            }
                        };
                        loaded.insert(site, value);
                        values.insert(output.get(), value);
                    }
                    Action::Scalar(Scalar::Copy { source, output }) => {
                        let value = values
                            .get(&source.get())
                            .copied()
                            .unwrap_or_else(|| word(b, source.get()));
                        values.insert(output.get(), value);
                    }
                    Action::Scalar(Scalar::Primitive {
                        op,
                        operands,
                        output,
                    }) => {
                        let [a, d] = [0, 1].map(|index: usize| {
                            let id = operands[index].get();
                            values.get(&id).copied().unwrap_or_else(|| word(b, id))
                        });
                        let value = f64_arithmetic(b, *op, a, d);
                        if vector && matches!(op, Op::F64Mul | Op::F64Add) {
                            b.func.preserve_value_placement(value);
                        }
                        values.insert(output.get(), value);
                    }
                    _ => unreachable!(),
                }
            }
            let id = self.region.result;
            let value = values.get(&id).copied().unwrap_or_else(|| word(b, id));
            let offset = b.ins().imul_imm(bytes, i64::from(step));
            let value = combine_cell(b, combine, offset, step, vector, value);
            masks.push(b, value, vector);
            let address = b.ins().iadd(output, offset);
            if vector && step == 2 {
                for lane in [0, 1] {
                    let v = b.ins().extractlane(value, lane);
                    b.ins()
                        .store(MemFlags::new(), v, address, i32::from(lane) * 16);
                }
            } else {
                b.ins().store(MemFlags::new(), value, address, 0);
            }
            loaded
        };
        let seed = b.create_block();
        let packed = b.create_block();
        let i = b.append_block_param(packed, types::I64);
        let carried: Vec<_> = windows
            .iter()
            .map(|_| b.append_block_param(packed, types::F64X2))
            .collect();
        let scalar = b.create_block();
        let j = b.append_block_param(scalar, types::I64);
        let done = b.create_block();
        let zero = b.ins().iconst(types::I64, 0);
        self.overlapping(
            b, floats, streams, captures, masks, output, n, combine, scalar, done,
        );
        let group = if windows.is_empty() { 2 } else { 4 };
        let pairs = b.ins().band_imm(n, -group);
        let mut active = b.ins().icmp_imm(IntCC::NotEqual, pairs, 0);
        for &(left, right) in &windows {
            let first = b.use_var(streams[&left]);
            let second = b.use_var(streams[&right]);
            let next = b.ins().iadd_imm(first, 16);
            let adjacent = b.ins().icmp(IntCC::Equal, next, second);
            active = b.ins().band(active, adjacent);
        }
        b.ins().brif(active, seed, &[], scalar, &[zero.into()]);
        b.switch_to_block(seed);
        let mut initial = vec![zero.into()];
        for &(left, _) in &windows {
            let base = b.use_var(streams[&left]);
            let value = b.ins().load(types::F64X2, MemFlags::new(), base, 0);
            initial.push(value.into());
        }
        b.ins().jump(packed, &initial);
        b.switch_to_block(packed);
        let mut loaded = emit(b, i, true, &carried);
        if group == 4 {
            let carry = windows
                .iter()
                .map(|&(_, right)| loaded[&right])
                .collect::<Vec<_>>();
            let second = b.ins().iadd_imm(i, 2);
            loaded = emit(b, second, true, &carry);
        }
        let next = b.ins().iadd_imm(i, group);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, pairs);
        let mut args = vec![next.into()];
        for &(_, right) in &windows {
            args.push(loaded[&right].into());
        }
        let tail = b.create_block();
        b.ins().brif(more, packed, &args, tail, &[]);
        b.switch_to_block(tail);
        let odd = b.ins().icmp(IntCC::UnsignedLessThan, next, n);
        b.ins().brif(odd, scalar, &[next.into()], done, &[]);
        b.switch_to_block(scalar);
        emit(b, j, false, &[]);
        let next = b.ins().iadd_imm(j, 1);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, n);
        b.ins().brif(more, scalar, &[next.into()], done, &[]);
        b.switch_to_block(done);
        Ok(())
    }
}

// Only add, subtract and multiply are admitted. A nonfinite input cannot
// disappear in any of those operations, so the final mask covers both maps.
pub(super) fn combine_cell(
    b: &mut FunctionBuilder<'_>,
    combine: Option<(Value, Op, bool)>,
    offset: Value,
    step: u8,
    vector: bool,
    x: Value,
) -> Value {
    let Some((base, op, map_first)) = combine else {
        return x;
    };
    let addr = b.ins().iadd(base, offset);
    let flags = MemFlags::new();
    let y = if !vector {
        b.ins().load(types::F64, flags, addr, 0)
    } else if step == 1 {
        b.ins().load(types::F64X2, flags, addr, 0)
    } else {
        let a = b.ins().load(types::F64, flags, addr, 0);
        let c = b.ins().load(types::F64, flags, addr, 16);
        let pair = b.ins().splat(types::F64X2, a);
        b.ins().insertlane(pair, c, 1)
    };
    if map_first {
        f64_arithmetic(b, op, x, y)
    } else {
        f64_arithmetic(b, op, y, x)
    }
}
