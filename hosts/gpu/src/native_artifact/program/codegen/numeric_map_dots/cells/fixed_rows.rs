//! Straight-line rows for exact, short rectangular map windows.
use super::*;
use crate::native_artifact::program::codegen::numeric_phase_reductions::AdmittedView;
use cranelift_codegen::ir::BlockArg;
use std::collections::BTreeSet;

// Limit expanded source nodes, stores and result checking across all rows
// emitted once per map. The outer loop still traverses the selected height.
pub(super) const NODE_BUDGET: u64 = 256;
const MAX_PAIRED_OFFSET: i32 = 63 * 16;

type Selector<'a> = &'a [(u32, u64)];

pub(super) fn span(
    index: &Index,
    axis: usize,
    [start, count]: [u64; 2],
    extent: u64,
    binding: Selector<'_>,
) -> Option<[u64; 2]> {
    if index.dependencies[1 - axis] {
        return None;
    }
    let position = |at| {
        let mut coords = [0; 2];
        coords[axis] = start.checked_add(at)?;
        let ordinal = fixed_line::index_value(index, coords, binding)?.checked_sub(1)?;
        (ordinal < extent).then_some(ordinal)
    };
    let first = position(0)?;
    let step = if count > 1 {
        position(1)?.checked_sub(first)?
    } else {
        0
    };
    if step > 1 {
        return None;
    }
    // Index is affine on this axis. Every subexpression is checked at
    // both endpoints, so no interior product/sum can wrap or leave the view.
    if position(count.checked_sub(1)?)? != first.checked_add(step.checked_mul(count - 1)?)? {
        return None;
    }
    Some([first, step])
}

struct Read {
    matrix: usize,
    row: [i64; 2],
    column: [i32; 2],
}

impl Read {
    fn derive(
        operand: &Operand,
        start: [u64; 2],
        count: [u64; 2],
        geometries: &[[u64; 3]],
        binding: Selector<'_>,
    ) -> Option<Self> {
        let [row, column] = operand.indices.as_slice() else {
            return None;
        };
        let &[_, rows, columns] = geometries.get(operand.matrix)?;
        let [y, dy] = span(row, 1, [start[1], count[1]], rows, binding)?;
        let [x, dx] = span(column, 0, [start[0], count[0]], columns, binding)?;
        let pitch = columns.checked_mul(8)?;
        let row = [
            i64::try_from(y.checked_mul(pitch)?).ok()?,
            i64::try_from(dy * pitch).ok()?,
        ];
        let column = [i32::try_from(x.checked_mul(8)?).ok()?, (dx * 8) as i32];
        i32::try_from((x + dx * (count[0] - 1)).checked_mul(8)?).ok()?;
        Some(Self {
            matrix: operand.matrix,
            row,
            column,
        })
    }
}

pub(super) struct Window<'a> {
    start: [u64; 2],
    count: [u64; 2],
    path: &'a CellPath,
    reads: Vec<Read>,
    repeat: [u64; 2],
    stream_pairs: Option<u64>,
    packed_pairs: Option<u64>,
    peel: bool,
}

impl<'a> Window<'a> {
    pub(super) fn derive(
        start: [u64; 2],
        count: [u64; 2],
        path: &'a CellPath,
        repeat: [u64; 2],
        geometries: &[[u64; 3]],
        binding: Selector<'_>,
        budget: &mut u64,
    ) -> Option<Self> {
        let [width, height] = count;
        if (width < 2 || height < 2) && repeat[1] == 1 {
            return None;
        }
        // Compare a fully expanded row with one counted tile. Keep the
        // generated expression budget independent of the logical width.
        // Repeated planes always use a bounded tile. A divisor leaves only
        // the original odd scalar cell, with no extra remainder loop.
        let unit = path.values.len() as u64 + 4;
        let expansion = width.div_ceil(2).checked_mul(unit)?;
        let stream_pairs = if repeat[1] > 1 || expansion > *budget {
            let registers = if cfg!(target_arch = "aarch64") { 32 } else { 16 };
            let inputs = path.reads.len() as u64;
            let pairs = width / 2;
            let group = (1..=4).rev().find(|&n| {
                pairs >= n && pairs % n == 0 && (n + width % 2) * unit <= *budget
                    && inputs + 3 * n <= registers
            }).unwrap_or(1);
            Some(group)
        } else { None };
        let cost = stream_pairs.map_or(expansion, |n| (n + width % 2) * unit);
        let envelope = height.checked_add((repeat[1] - 1).checked_mul(repeat[0])?)?;
        if cost > *budget {
            return None;
        }
        let reads = path
            .reads
            .iter()
            .map(|operand| Read::derive(operand, start, [width, envelope], geometries, binding))
            .collect::<Option<Vec<_>>>()?;
        // Long disjoint rows can use the same packed emitter as a vector.
        // Count the actual live input packs, allowing the right neighbor
        // of one pair to supply the left neighbor of the next. Reserve a
        // result pack per pair and three registers for scalar coefficients.
        // A pair instruction needs an additional base addition. Require
        // two pairs per stream base to amortize it, with enough space
        // in the volatile AArch64 vector registers.
        let packed_pairs = (cfg!(all(target_arch = "aarch64", target_endian = "little"))
            && expansion > *budget && width.checked_mul(8)? <= i32::MAX as u64)
            .then_some(4u64).filter(|&n| {
                let pairs = width / 2;
                let inputs = || reads.iter().flat_map(|r| {
                    (0..n).map(move |i| (r.matrix, r.row, r.column[0] + 2 * i as i32 * r.column[1]))
                }).collect::<BTreeSet<_>>();
                pairs >= n && (n + pairs % n + width % 2) * unit <= *budget
                    && inputs().len() as u64 + n + 3 <= 32 - 8
            });
        // Count how many contiguous streams begin a half pack from their
        // row origin. A leading scalar can align most of them with the
        // destination. The loads themselves retain unaligned semantics.
        let shifted = |r: &Read| r.row[1] % 16 == 0 && r.column[1] == 8 && r.column[0] % 16 == 8;
        let remaining = width - 1;
        // Only peel to *remove* a remainder tile. Introducing a second
        // packed block for the tail increases work on short rows.
        let peeled_cost = (1 + packed_pairs.unwrap_or(0) + remaining % 2) * unit;
        let peel = packed_pairs.is_some_and(|n| {
            start[0] % 2 == 0 && width / 2 % n != 0 && (remaining / 2) % n == 0
                && remaining / 2 >= n && peeled_cost <= *budget
                && reads.iter().filter(|r| shifted(r)).count() * 2 > reads.len()
        });
        // A wide expression may have too many live values for the level-wise
        // packed emitter. Adjacent output packs can still share one or more
        // of the same source addresses. Evaluate them in order, keeping only
        // overlapping loads live across stores. Charge the partial tile too.
        let overlaps = reads.iter().any(|a| {
            a.column[1] == 8 && reads.iter().any(|b| {
                a.matrix == b.matrix && a.row == b.row && b.column[1] == 8
                    && a.column[0].checked_add(16) == Some(b.column[0])
            })
        });
        let stream_pairs = if overlaps && packed_pairs.is_none() && stream_pairs.is_some() {
            let pairs = width / 2;
            let registers = if cfg!(target_arch = "aarch64") { 32 } else { 16 };
            (2..=4).filter(|&n| {
                n <= pairs && (n + pairs % n + width % 2) * unit <= *budget
                    && reads.len() as u64 + 3 * n <= registers
            }).min_by_key(|&n| (pairs.div_ceil(n), n + pairs % n)).or(stream_pairs)
        } else {
            stream_pairs
        };
        let cost = stream_pairs.map_or(cost, |n| (n + (width / 2) % n + width % 2) * unit);
        let normal_cost = packed_pairs.map_or(cost, |n| cost.max((n + (width / 2) % n + width % 2) * unit));
        *budget -= if peel { normal_cost.max(peeled_cost) } else { normal_cost };
        Some(Self {
            start,
            count,
            path,
            reads,
            repeat,
            stream_pairs,
            packed_pairs,
            peel,
        })
    }

    /// A one-row shift in an immutable stream lets the next iteration
    /// consume the same packed words. Limit the carried row so the numerical
    /// body still has registers for its other streams and result packs.
    fn adjacent_rows(&self, target: usize) -> Option<[usize; 2]> {
        if self.count[0].div_ceil(2) > 16 || self.count[1] < 4 {
            return None;
        }
        self.reads.iter().enumerate().find_map(|(earlier, read)| {
            if read.matrix == target || read.column[1] != 8 || read.row[1] == 0 {
                return None;
            }
            // Prefer an earlier row whose address induction disappears
            // together with its reads. Other shifted streams may share the
            // later row without lengthening the carry.
            if self.reads.iter().enumerate().any(|(index, other)| {
                index != earlier && other.matrix == read.matrix && other.row == read.row
            }) {
                return None;
            }
            let [first, step] = read.row;
            let next_row = [first.checked_add(step)?, step];
            let later = self.reads.iter().position(|next| {
                next.matrix == read.matrix && next.row == next_row && next.column == read.column
            })?;
            Some([earlier, later])
        })
    }

    pub(super) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        context: &Context<'_>,
        masks: Option<ResultMasks>,
        views: &[AdmittedView],
        columns: u64,
        destination: Value,
        target: usize,
    ) -> Result<(), NativeCompileError> {
        if self.stream_pairs.is_some() {
            return self.stream(
                b, context.captures, masks, |i| views[i].words().0, columns, destination, target, None,
            );
        }
        let rows = b.create_block();
        let finished = b.create_block();
        let remaining = b.append_block_param(rows, types::I64);
        let pitch = columns as i64 * 8;
        let first_row = (self.start[1] as i64 - 1) * pitch;
        let first_col = (self.start[0] as i64 - 1) * 8;
        let width = self.count[0];
        let supports_pairs = cfg!(target_arch = "aarch64") && masks.is_none();
        let adjacent = if supports_pairs { self.adjacent_rows(target) } else { None };
        // Carry packs directly between two rows when the extent proves that
        // every group is complete. The next group needs just one backedge.
        let row_group = if adjacent.is_some() && self.count[1] >= 8 && self.count[1] % 2 == 0 {
            2
        } else {
            1
        };
        let pair_immediate = |offset| offset & !15;
        let shifted_origins = |prefix: i32| {
            self.reads.iter().filter_map(|read| {
                let [offset, step] = read.column;
                let offset = offset + prefix * step;
                (step == 8 && offset % 16 != 0 && pair_immediate(offset) <= MAX_PAIRED_OFFSET)
                    .then_some((read.matrix, read.row, offset % 16))
            }).collect::<BTreeSet<_>>().len()
        };
        // For an odd-width finite window, a leading scalar reaches the same
        // cells as a trailing scalar. Prefer it when the packed middle starts
        // on the destination's pair boundary and needs fewer shifted origins.
        let prefix = u64::from(
            supports_pairs && width >= 5 && width % 2 == 1
                && pitch % 16 == 0 && first_col % 16 == 8
                && shifted_origins(1) < shifted_origins(0),
        );
        let positions = || (0..prefix).chain((prefix..width).step_by(2));
        let packed_at = |at| at >= prefix && at + 1 < width;
        let count = b.ins().iconst(types::I64, (self.count[1] / row_group) as i64);
        let output_start = b.ins().iadd_imm(destination, first_row + first_col + 8 * prefix as i64);
        let output = b.append_block_param(rows, types::I64);
        let mut initial = vec![count.into(), output_start.into()];
        let mut advances = vec![(output, pitch)];

        // A row base is an induction value. Keep its fixed displacement out
        // of every cell address and share it among identical input streams.
        let mut origins = BTreeMap::new();
        let mut bases = self
            .reads
            .iter()
            .map(|read| {
                *origins.entry((read.matrix, read.row)).or_insert_with(|| {
                    let [first, step] = read.row;
                    let source = views[read.matrix].words().0;
                    let origin = b.ins().iadd_imm(source, first);
                    if step == 0 {
                        origin
                    } else {
                        let current = b.append_block_param(rows, types::I64);
                        initial.push(origin.into());
                        advances.push((current, step));
                        current
                    }
                })
            })
            .collect::<Vec<_>>();
        let mut carried = Vec::new();
        if let Some([earlier, later]) = adjacent {
            let read = &self.reads[earlier];
            let source = views[read.matrix].words().0;
            let base = b.ins().iadd_imm(source, read.row[0]);
            for at in positions() {
                let packed = packed_at(at);
                let kind = if packed { types::F64X2 } else { types::F64 };
                let offset = read.column[0] + 8 * at as i32;
                let value = b.ins().load(kind, MemFlags::new(), base, offset);
                let prior = b.append_block_param(rows, kind);
                initial.push(value.into());
                carried.push(([earlier, later], offset, packed, prior));
            }
        }
        b.ins().jump(rows, &initial);
        b.switch_to_block(rows);

        // The destination can alias only a same-cell input. In a proved
        // finite row, both packs can read before either pack is stored.
        // An adjusted origin occupies an additional integer register.
        // Bound that live state before selecting the wider memory schedule.
        let rebase = supports_pairs && shifted_origins(prefix as i32) <= 2;
        let pair_displacement = |offset| {
            let displacement = pair_immediate(offset);
            (displacement <= MAX_PAIRED_OFFSET && (rebase || displacement == offset))
                .then_some(displacement)
        };
        let paired = supports_pairs
            && self.reads.iter().filter_map(|read| {
                let [offset, step] = read.column;
                let offset = offset + prefix as i32 * step;
                (step == 8 && pair_displacement(offset).is_some())
                    .then_some((read.matrix, read.row))
            }).collect::<BTreeSet<_>>().len() >= 2;
        let source_slots = bases.iter().map(|base| {
            advances.iter().position(|(address, _)| address == base)
        }).collect::<Vec<_>>();
        let mut addresses = advances.iter().map(|&(address, _)| address).collect::<Vec<_>>();
        let mut previous = carried.iter().map(|&(_, _, _, value)| value).collect::<Vec<_>>();
        for pass in 0..row_group {
            let output = addresses[0];
            let mut loaded = carried.iter().zip(&previous).map(|(&([earlier, _], offset, packed, _), &value)| {
                ((bases[earlier], offset, packed), value)
            }).collect::<BTreeMap<_, _>>();
            let mut pending = None;
            for at in positions() {
                let vector = packed_at(at);
                // Balance the longer pack lifetimes against the load and store
                // savings from grouping at least two independent input streams.
                let together = paired && vector && (at - prefix) % 4 == 0 && at + 3 < width;
                let value = evaluate(b, context.captures, self.path, vector, |b, index| {
                    let read = &self.reads[index];
                    let [first, step] = read.column;
                    let offset = first + step * at as i32;
                    let packed = vector && step == 8;
                    let base = bases[index];
                    let key = (base, offset, packed);
                    let value = if let Some(&cached) = loaded.get(&key) {
                        cached
                    } else {
                        let flags = MemFlags::new();
                        let pair = pair_displacement(offset).filter(|_| together && packed)
                            .map(|displacement| ((base, offset + 16, packed), displacement));
                        let value = if let Some((next, displacement)) =
                            pair.filter(|(key, _)| !loaded.contains_key(key))
                        {
                            // Share the adjusted base across the stream's pairs.
                            let origin = if offset == displacement {
                                base
                            } else {
                                b.ins().iadd_imm(base, i64::from(offset - displacement))
                            };
                            let (first, second) = b.ins().load_f64x2_pair(
                                types::F64X2, flags, origin, displacement,
                            );
                            loaded.insert(next, second);
                            first
                        } else {
                            let kind = if packed { types::F64X2 } else { types::F64 };
                            b.ins().load(kind, flags, base, offset)
                        };
                        loaded.insert(key, value);
                        value
                    };
                    if vector && !packed {
                        b.ins().splat(types::F64X2, value)
                    } else {
                        value
                    }
                })?;
                if let Some(masks) = masks {
                    masks.push(b, value, vector);
                }
                let offset = 8 * (at as i32 - prefix as i32);
                if let Some(first) = pending.take() {
                    b.ins().store_f64x2_pair(MemFlags::new(), first, value, output, offset - 16);
                } else if together {
                    pending = Some(value);
                } else {
                    b.ins().store(MemFlags::new(), value, output, offset);
                }
            }
            for (&([_, later], offset, packed, _), value) in carried.iter().zip(&mut previous) {
                *value = loaded[&(bases[later], offset, packed)];
            }
            if pass + 1 < row_group {
                for (address, &(_, step)) in addresses.iter_mut().zip(&advances) {
                    *address = b.ins().iadd_imm(*address, step);
                    // Later packs share this row base. Folding its adjustment
                    // into each load can exceed the signed offset encoding.
                    b.func.preserve_value_placement(*address);
                }
                for (base, slot) in bases.iter_mut().zip(&source_slots) {
                    if let Some(slot) = slot {
                        *base = addresses[*slot];
                    }
                }
            }
        }

        let remaining = b.ins().iadd_imm(remaining, -1);
        let mut next = vec![remaining.into()];
        next.extend(addresses.into_iter().zip(advances).map(|(address, (_, step))| {
            BlockArg::from(b.ins().iadd_imm(address, step))
        }));
        next.extend(previous.into_iter().map(BlockArg::from));
        b.ins().brif(remaining, rows, &next, finished, &[]);
        b.switch_to_block(finished);
        Ok(())
    }

    /// Emit one loop body for the Cartesian product of plane, row, and
    /// column intervals. Every read is affine and was checked over the
    /// enclosing rectangular hull, including the skipped rows. No folded
    /// address is reused across a plane boundary.
    fn stream(
        &self,
        b: &mut FunctionBuilder<'_>,
        captures: &BTreeMap<u32, Value>,
        masks: Option<ResultMasks>,
        source: impl Fn(usize) -> Value,
        columns: u64,
        destination: Value,
        target: usize,
        band: Option<Value>,
    ) -> Result<(), NativeCompileError> {
        let [width, height] = self.count;
        let packed = self.packed_pairs.filter(|_| self.reads.iter().all(|r| r.matrix != target));
        let prefix = self.peel && columns % 2 == 0 && packed.is_some();
        let [pitch, repeats] = self.repeat;
        let stride = columns * 8;
        let begin = (self.start[1] - 1) * stride + (self.start[0] - 1) * 8;
        let output = b.ins().iadd_imm(destination, begin as i64);
        let bases = self
            .reads
            .iter()
            .map(|read| {
                let source = source(read.matrix);
                let column = if packed.is_some() { 0 } else { i64::from(read.column[0]) };
                b.ins().iadd_imm(source, read.row[0] + column)
            })
            .collect::<Vec<_>>();
        let planes = band.is_none().then(|| b.create_block());
        let rows = b.create_block();
        let done = planes.map(|_| b.create_block());
        let next_plane = b.create_block();
        let base = planes.map(|p| b.append_block_param(p, types::I64));
        let line = b.append_block_param(rows, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        let (base, height) = match (planes, base, band) {
            (Some(planes), Some(base), None) => {
                b.ins().jump(planes, &[zero.into()]);
                b.switch_to_block(planes);
                (base, height)
            }
            (_, _, Some(index)) if repeats > 1 => (b.ins().imul_imm(index, pitch as i64), height),
            (_, _, Some(index)) => (index, 1),
            _ => unreachable!("missing row origin"),
        };
        let end = b.ins().iadd_imm(base, height as i64);
        b.ins().jump(rows, &[base.into()]);
        b.switch_to_block(rows);
        let line_bytes = b.ins().imul_imm(line, stride as i64);
        let out = b.ins().iadd(output, line_bytes);
        let mut row_bases = BTreeMap::new();
        let origin = self
            .reads
            .iter()
            .zip(bases)
            .map(|(r, ptr)| {
                let mut advance = || if r.row[1] == 0 {
                    ptr
                } else {
                    let offset = if r.row[1] == stride as i64 {
                        line_bytes
                    } else {
                        b.ins().imul_imm(line, r.row[1])
                    };
                    b.ins().iadd(ptr, offset)
                };
                if packed.is_some() {
                    *row_bases.entry((r.matrix, r.row)).or_insert_with(advance)
                } else {
                    advance()
                }
            })
            .collect::<Vec<_>>();
        let out = if prefix {
            let value = evaluate(b, captures, self.path, false, |b, i| {
                let offset = self.reads[i].column[0];
                b.ins().load(types::F64, MemFlags::new(), origin[i], offset)
            })?;
            if let Some(mask) = masks { mask.push(b, value, false); }
            b.ins().store(MemFlags::new(), value, out, 0);
            b.ins().iadd_imm(out, 8)
        } else { out };
        if let Some(group) = packed {
            let columns = self.reads.iter().map(|r| {
                let [start, step] = r.column;
                [start + i32::from(prefix) * step, step]
            });
            fixed_line::Window::stream_row(
                b, captures, masks, self.path, &origin, columns,
                out, width - u64::from(prefix), group,
            )?;
        } else {
            self.stream_columns(b, captures, masks, &origin, out, zero, target)?;
        }
        let next = b.ins().iadd_imm(line, 1);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, end);
        b.ins().brif(more, rows, &[next.into()], next_plane, &[]);
        b.switch_to_block(next_plane);
        let (Some(planes), Some(done)) = (planes, done) else { return Ok(()) };
        let next = b.ins().iadd_imm(base, pitch as i64);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, (repeats * pitch) as i64);
        b.ins().brif(more, planes, &[next.into()], done, &[]);
        b.switch_to_block(done);
        Ok(())
    }

    fn stream_columns(
        &self,
        b: &mut FunctionBuilder<'_>,
        captures: &BTreeMap<u32, Value>,
        masks: Option<ResultMasks>,
        origin: &[Value],
        out: Value,
        zero: Value,
        target: usize,
    ) -> Result<(), NativeCompileError> {
        let width = self.count[0];
        let emit = |b: &mut FunctionBuilder<'_>,
                    base: Value,
                    count: u64,
                    vector: bool|
         -> Result<(), NativeCompileError> {
            let mut loaded = BTreeMap::new();
            for pair in 0..count {
                let displacement = pair as i64 * 16;
                let at = b.ins().iadd_imm(base, displacement);
                let result = evaluate(b, captures, self.path, vector, |b, index| {
                    let read = &self.reads[index];
                    let contiguous = read.column[1] == 8;
                    let offset = i64::from(read.column[0]) + if contiguous { displacement } else { 0 };
                    // The destination can be an input. Never retain a read of
                    // it across a store, even when its coordinate is invariant.
                    let epoch = if read.matrix == target { pair } else { 0 };
                    let key = (read.matrix, read.row, offset, contiguous, epoch);
                    *loaded.entry(key).or_insert_with(|| {
                        let addr = if contiguous {
                            b.ins().iadd(origin[index], at)
                        } else {
                            origin[index]
                        };
                        let kind = if vector && contiguous {
                            types::F64X2
                        } else {
                            types::F64
                        };
                        let v = b.ins().load(kind, MemFlags::new(), addr, 0);
                        if vector && !contiguous {
                            b.ins().splat(types::F64X2, v)
                        } else {
                            v
                        }
                    })
                })?;
                if let Some(masks) = masks {
                    masks.push(b, result, vector);
                }
                let dest = b.ins().iadd(out, at);
                b.ins().store(MemFlags::new(), result, dest, 0);
            }
            Ok(())
        };
        let pairs = width / 2;
        if pairs > 0 {
            let cols = b.create_block();
            let tail = b.create_block();
            let at = b.append_block_param(cols, types::I64);
            b.ins().jump(cols, &[zero.into()]);
            b.switch_to_block(cols);
            let group = self.stream_pairs.unwrap();
            let full = pairs - pairs % group;
            emit(b, at, group, true)?;
            let next = b.ins().iadd_imm(at, (group * 16) as i64);
            let more = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, next, (full * 16) as i64);
            b.ins().brif(more, cols, &[next.into()], tail, &[]);
            b.switch_to_block(tail);
            if full < pairs {
                let first = b.ins().iconst(types::I64, (full * 16) as i64);
                emit(b, first, pairs - full, true)?;
            }
        }
        if width % 2 != 0 {
            let last = b.ins().iconst(types::I64, (pairs * 16) as i64);
            emit(b, last, 1, false)?;
        }
        Ok(())
    }
}

// Cross-map reuse on two private, alternating write domains. For each
// physical row x, the consumer must wait for the last producer that both
//   (a) defines a value it reads, or
//   (b) still needs the old value it will overwrite.
// Omitted cells retain the old boundary. A positive lookahead into a
// periodic gap is harmless and rounding it up to a full band is conservative.
use crate::native_artifact::program::prepare::numeric_maps::dots::FixedCellWindows;

pub(in crate::native_artifact::program::codegen) struct BandSchedule {
    grids: [FixedCellWindows; 2],
    geometries: [Vec<[u64; 3]>; 2],
    bands: u64,
    delay: u64,
}

impl BandSchedule {
    pub(in crate::native_artifact::program::codegen) fn derive(
        grids: [FixedCellWindows; 2],
        geometries: [Vec<[u64; 3]>; 2],
    ) -> Option<Self> {
        let rows = |i: usize| {
            let mut windows = rectangular_windows(&grids[i], &geometries[i])?;
            (windows.len() == 1).then(|| windows.pop().unwrap())
        };
        let first = rows(0)?;
        let second = rows(1)?;
        if grids[0].columns != grids[1].columns || first.start != second.start
            || first.count != second.count || first.repeat != second.repeat
        {
            return None;
        }
        let stride = grids[0].columns.checked_mul(8)?;
        let initial = (first.start[1] - 1).checked_mul(stride)?;
        let [pitch, repeats] = first.repeat;
        let (band_pitch, bands) = if repeats > 1 {
            if pitch < first.count[1] { return None; }
            (pitch, repeats)
        } else {
            (1, first.count[1])
        };
        let mut lag = 0;
        for (index, row) in [first, second].iter().enumerate() {
            // Preserve the register schedule for short, expanded windows.
            // Arithmetic captures would require retaining their old SSA
            // values until the delayed consumer reaches the second site.
            row.stream_pairs?;
            if row.path.values.iter().any(|v| matches!(v, CellValue::Capture(_))) {
                return None;
            }
            for read in &row.reads {
                if u64::try_from(read.row[1]).ok()? != stride {
                    return None;
                }
                let base = u64::try_from(read.row[0]).ok()?;
                let distance = if index == 0 {
                    initial.saturating_sub(base)
                } else {
                    base.saturating_sub(initial)
                };
                lag = lag.max(distance);
            }
        }
        let delay = lag.div_ceil(band_pitch.checked_mul(stride)?);
        // Avoid a longer fill/drain than the overlapped part of the loop.
        if delay >= bands.checked_sub(delay)? { return None; }
        i64::try_from(bands.checked_add(delay)?).ok()?;
        Some(Self { grids, geometries, bands, delay })
    }

    pub(in crate::native_artifact::program::codegen) fn selectors(&self, stage: usize) -> &[(u32, u64)] {
        &self.grids[stage].bindings
    }

    pub(in crate::native_artifact::program::codegen) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        input: Value,
        temporary: Value,
        result: Value,
    ) -> Result<(), NativeCompileError> {
        let header = b.create_block();
        let index = b.append_block_param(header, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(header, &[zero.into()]);
        b.switch_to_block(header);
        for (stage, (source, target)) in [(input, temporary), (temporary, result)].into_iter().enumerate() {
            let grid = &self.grids[stage];
            let mut rows = rectangular_windows(grid, &self.geometries[stage]).expect("proved bands");
            let row = rows.pop().expect("one proved window");
            let band = if stage == 0 { index } else { b.ins().iadd_imm(index, -(self.delay as i64)) };
            // In the prologue subtraction wraps unsigned, declining the
            // consumer. Only the true edge forms a memory address.
            let entered = b.create_block();
            let next = b.create_block();
            let active = b.ins().icmp_imm(IntCC::UnsignedLessThan, band, self.bands as i64);
            b.ins().brif(active, entered, &[], next, &[]);
            b.switch_to_block(entered);
            row.stream(
                b, &BTreeMap::new(), None, |_| source, grid.columns,
                target, usize::MAX, Some(band),
            )?;
            b.ins().jump(next, &[]);
            b.switch_to_block(next);
        }
        let next = b.ins().iadd_imm(index, 1);
        let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, (self.bands + self.delay) as i64);
        let done = b.create_block();
        b.ins().brif(more, header, &[next.into()], done, &[]);
        b.switch_to_block(done);
        Ok(())
    }
}
