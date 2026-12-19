//! Unroll short vector windows and stream longer proved spans in bounded tiles.
use super::*;
use crate::native_artifact::program::{
    codegen::numeric_phase_reductions::AdmittedView, prepare::numeric_maps::dots::FixedCellWindows,
};
use NativeScalarOp::{U64Add, U64Mul, U64Sub};
use cranelift_codegen::ir::{ConstantData, Endianness};
use cranelift_frontend::Variable;
use std::collections::BTreeSet;

// Each pair emits the cell DAG, a finite mask and a store. Limit the
// estimated code size for the entire map before expanding any of it.
const NODE_BUDGET: u64 = 192;

struct Read {
    matrix: usize,
    first: i32,
    step: i32,
}

/// A private vector range stays in SSA through its producer and readers.
pub(in crate::native_artifact::program::codegen) struct RegisterBank {
    pub array: usize,
    pub admitted: Value,
    base: Value,
    first: i32,
    pairs: Vec<Variable>,
    split: bool,
}

impl RegisterBank {
    pub(in crate::native_artifact::program::codegen) fn bind(
        b: &mut FunctionBuilder<'_>,
        array: usize,
        admitted: Value,
        base: Value,
        first: i32,
        count: usize,
        split: bool,
    ) -> Self {
        Self::bind_from(b, array, admitted, [base, base], first, count, split)
    }

    pub(in crate::native_artifact::program::codegen) fn bind_from(
        b: &mut FunctionBuilder<'_>,
        array: usize,
        admitted: Value,
        [source, destination]: [Value; 2],
        first: i32,
        count: usize,
        split: bool,
    ) -> Self {
        let values = Self::load_seed_pairs(b, source, first, count);
        Self::bind_pairs(b, array, admitted, destination, first, values, split)
    }

    pub(in crate::native_artifact::program::codegen) fn load_seed_pairs(
        b: &mut FunctionBuilder<'_>,
        source: Value,
        first: i32,
        count: usize,
    ) -> Vec<Value> {
        // A phase can reach a consumer before the first replacement.
        // Begin with the actual unpublished bank contents.
        (0..count / 2).map(|pair| {
            b.ins().load(
                types::F64X2,
                MemFlags::new(),
                source,
                first + pair as i32 * 16,
            )
        }).collect()
    }

    pub(in crate::native_artifact::program::codegen) fn bind_pairs(
        b: &mut FunctionBuilder<'_>,
        array: usize,
        admitted: Value,
        destination: Value,
        first: i32,
        mut values: Vec<Value>,
        split: bool,
    ) -> Self {
        if split {
            values = transpose_pairs(b, &values, true);
        }
        let pairs = values.into_iter()
            .map(|value| {
                let slot = b.declare_var(types::F64X2);
                b.def_var(slot, value);
                slot
            })
            .collect();
        Self {
            array,
            admitted,
            base: destination,
            first,
            pairs,
            split,
        }
    }

    pub(super) fn get_pair(&self, b: &mut FunctionBuilder<'_>, pair: i32) -> Value {
        b.use_var(self.pairs[pair as usize])
    }

    pub(super) fn set_pair(&self, b: &mut FunctionBuilder<'_>, pair: i32, value: Value) {
        b.def_var(self.pairs[pair as usize], value);
    }

    /// A returned register bank materializes once at the admitted terminal.
    pub(in crate::native_artifact::program::codegen) fn publish(
        &self,
        b: &mut FunctionBuilder<'_>,
    ) {
        let selected = b.create_block();
        let done = b.create_block();
        b.ins().brif(self.admitted, selected, &[], done, &[]);
        b.switch_to_block(selected);
        let mut values = self.pairs.iter().map(|&slot| b.use_var(slot)).collect::<Vec<_>>();
        if self.split {
            values = transpose_pairs(b, &values, false);
        }
        for (pair, value) in values.into_iter().enumerate() {
            b.ins().store(MemFlags::new(), value, self.base, self.first + pair as i32 * 16);
        }
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
    }

    fn read(&self, b: &mut FunctionBuilder<'_>, offset: i32, packed: bool) -> Value {
        debug_assert!(!self.split);
        let locate = |offset: i32| {
            let relative = offset - self.first;
            if relative < 0 {
                return None;
            }
            self.pairs
                .get(relative as usize / 16)
                .map(|&slot| (slot, (relative % 16 / 8) as u8))
        };
        let left = locate(offset);
        if !packed {
            return if let Some((slot, lane)) = left {
                let values = b.use_var(slot);
                b.ins().extractlane(values, lane)
            } else {
                b.ins().load(types::F64, MemFlags::new(), self.base, offset)
            };
        }
        if let Some((slot, 0)) = left {
            return b.use_var(slot);
        }
        let right = locate(offset + 8);
        match (left, right) {
            (Some((left, 1)), Some((right, 0))) => {
                let left = b.use_var(left);
                let right = b.use_var(right);
                join_neighbors(b, left, right)
            }
            (None, Some((right, 0))) => {
                let left = b.ins().load(types::F64, MemFlags::new(), self.base, offset);
                let right = b.use_var(right);
                let right = b.ins().extractlane(right, 0);
                let joined = b.ins().scalar_to_vector(types::F64X2, left);
                b.ins().insertlane(joined, right, 1)
            }
            (Some((left, 1)), None) => {
                let left = b.use_var(left);
                let left = b.ins().extractlane(left, 1);
                let right = b
                    .ins()
                    .load(types::F64, MemFlags::new(), self.base, offset + 8);
                let joined = b.ins().scalar_to_vector(types::F64X2, left);
                b.ins().insertlane(joined, right, 1)
            }
            (None, None) => b
                .ins()
                .load(types::F64X2, MemFlags::new(), self.base, offset),
            _ => unreachable!("proved vector offsets use adjacent lanes"),
        }
    }
}

/// Convert between adjacent pairs and pairs whose lanes traverse two halves.
fn transpose_pairs(b: &mut FunctionBuilder<'_>, values: &[Value], split: bool) -> Vec<Value> {
    let half = values.len() / 2;
    let flags = MemFlags::new().with_endianness(Endianness::Little);
    let masks = [(0u8..8, 16u8..24), (8u8..16, 24u8..32)].map(|(low, high)| {
        b.func.dfg.immediates.push(ConstantData::from(low.chain(high).collect::<Vec<_>>()))
    });
    let mut transposed = values.to_vec();
    for index in 0..half {
        let halves = [index, index + half];
        let adjacent = [2 * index, 2 * index + 1];
        let (input, output) = if split { (halves, adjacent) } else { (adjacent, halves) };
        let [left, right] = input.map(|at| b.ins().bitcast(types::I8X16, flags, values[at]));
        for (at, mask) in output.into_iter().zip(masks) {
            let pair = b.ins().shuffle(left, right, mask);
            transposed[at] = b.ins().bitcast(types::F64X2, flags, pair);
        }
    }
    transposed
}

#[derive(Clone, Copy)]
pub(super) enum RegisterUse<'a> {
    Produce(&'a RegisterBank),
    Read {
        bank: &'a RegisterBank,
        matrix: usize,
    },
}

pub(super) struct Window<'a> {
    start: u64,
    count: u64,
    path: &'a CellPath,
    reads: Vec<Read>,
    group: Option<u64>,
}

pub(super) fn index_value(
    index: &Index,
    coords: [u64; 2],
    binding: &[(u32, u64)],
) -> Option<u64> {
    match &index.expr {
        Expr::Coordinate(axis) => coords.get(*axis as usize).copied(),
        Expr::Constant(value) => Some(*value),
        Expr::Capture(id) => binding.iter().find(|(bound, _)| id == bound).map(|&(_, n)| n),
        Expr::Binary { op, left, right } => {
            let left = index_value(left, coords, binding)?;
            let right = index_value(right, coords, binding)?;
            match op {
                U64Add => left.checked_add(right),
                U64Sub => left.checked_sub(right),
                U64Mul => left.checked_mul(right),
                _ => None,
            }
        }
    }
}

impl Read {
    fn derive(
        operand: &Operand,
        [start, count]: [u64; 2],
        views: &[AdmittedView],
        target: usize,
        binding: &[(u32, u64)],
    ) -> Option<Self> {
        // Every cached load must come from a disjoint loan.
        if operand.matrix == target {
            return None;
        }
        let [index] = operand.indices.as_slice() else {
            return None;
        };
        if index.dependencies[1] {
            return None;
        }
        let [cells, rows, columns] = views.get(operand.matrix)?.geometry;
        if rows != 1 && columns != 1 {
            return None;
        }
        // The same affine endpoint proof as a rectangular row. It checks
        // every subexpression, including the last lane of an odd span.
        let [origin, stride] = fixed_rows::span(index, 0, [start, count], cells, binding)?;
        i32::try_from((origin + stride * (count - 1)).checked_mul(8)?).ok()?;
        let first = (origin * 8) as i32;
        let step = (stride * 8) as i32;
        Some(Self {
            matrix: operand.matrix,
            first,
            step,
        })
    }
}

impl<'a> Window<'a> {
    pub(super) fn derive(
        grid: &'a FixedCellWindows,
        views: &[AdmittedView],
        target: usize,
    ) -> Option<Vec<Self>> {
        // Direct and tail stores use signed 32-bit byte displacements.
        i32::try_from(grid.columns.checked_mul(8)?).ok()?;
        let mut cost = 0;
        let binding = grid.bindings.as_slice();
        grid.windows
            .iter()
            .map(|tile| {
                let [width, height] = tile.count;
                if height != 1 || width == 0 || tile.repetitions != 1 {
                    return None;
                }
                let unit = tile.path.values.len() as u64 + 4;
                let pairs = width / 2;
                let group = if width.div_ceil(2).checked_mul(unit)? > NODE_BUDGET - cost {
                    if !cfg!(all(target_arch = "aarch64", target_endian = "little")) {
                        return None;
                    }
                    // Budget the live input packs, one arithmetic result per
                    // pair and the loop's constants and validation masks.
                    let inputs = tile.path.reads.len() as u64;
                    Some([8, 4, 2, 1].into_iter().find(|&n| {
                        pairs >= n
                            && (inputs + 1) * n + 4 <= 32
                            && (n + pairs % n + width % 2) * unit <= NODE_BUDGET - cost
                    })?)
                } else {
                    None
                };
                cost += (group.map_or(pairs, |n| n + pairs % n) + width % 2) * unit;
                let reads = tile
                    .path
                    .reads
                    .iter()
                    .map(|operand| {
                        Read::derive(operand, [tile.start[0], width], views, target, binding)
                    })
                    .collect::<Option<Vec<_>>>()?;
                Some(Self {
                    start: tile.start[0],
                    count: width,
                    path: &tile.path,
                    reads,
                    group,
                })
            })
            .collect()
    }

    /// An already proved rectangular span, with a separate origin for
    /// each distinct row. Equal row origins may share overlapping loads.
    pub(super) fn stream_row(
        b: &mut FunctionBuilder<'_>,
        context: &Context<'_>,
        masks: Option<ResultMasks>,
        path: &'a CellPath,
        origins: &[Value],
        columns: impl Iterator<Item = [i32; 2]>,
        destination: Value,
        count: u64,
        group: u64,
        exact: Option<&ExactScales>,
    ) -> Result<(), NativeCompileError> {
        let mut slots = BTreeMap::new();
        let reads = origins.iter().zip(columns).enumerate().map(|(i, (&base, [first, step]))| {
            Read { matrix: *slots.entry(base).or_insert(i), first, step }
        }).collect();
        let row = Self { start: 1, count, path, reads, group: Some(group) };
        row.stream(b, context, masks, |i| origins[i], destination, group, exact)
    }

    /// A stream starting half a pair from its row origin can be rebuilt
    /// from two aligned streams that the expression already reads. Match
    /// the same immutable row, stride and adjacent cell offsets. Each
    /// neighbor has its own span proof, including in the partial tile.
    /// Only replace the shifted streams so joins cannot depend on joins.
    fn shifted_streams(&self) -> BTreeMap<usize, [usize; 2]> {
        let mut joins = BTreeMap::new();
        if !cfg!(all(target_arch = "aarch64", target_endian = "little")) {
            return joins;
        }
        let aligned = self.reads.iter().enumerate().filter_map(|(i, read)| {
            (read.step == 8 && read.first % 16 == 0)
                .then_some(((read.matrix, i64::from(read.first)), i))
        }).collect::<BTreeMap<_, _>>();
        for (i, read) in self.reads.iter().enumerate() {
            if read.step != 8 || read.first % 16 != 8 {
                continue;
            }
            let offset = i64::from(read.first);
            if let (Some(&left), Some(&right)) = (
                aligned.get(&(read.matrix, offset - 8)),
                aligned.get(&(read.matrix, offset + 8)),
            ) {
                joins.insert(i, [left, right]);
            }
        }
        joins
    }

    /// The destination is disjoint from all reads. Load each reached pair
    /// once, including shared neighbors, and schedule equal DAG levels
    /// together. No pair load may straddle the proved span.
    fn stream(
        &self,
        b: &mut FunctionBuilder<'_>,
        context: &Context<'_>,
        masks: Option<ResultMasks>,
        origin: impl Fn(usize) -> Value,
        destination: Value,
        group: u64,
        exact: Option<&ExactScales>,
    ) -> Result<(), NativeCompileError> {
        let flags = MemFlags::new();
        let dest = b.ins().iadd_imm(destination, ((self.start - 1) * 8) as i64);
        let joins = self.shifted_streams();
        let tile = |b: &mut FunctionBuilder<'_>,
                    at: Value,
                    pairs: u64,
                    carried: &[(usize, usize, Value)]|
         -> Result<Vec<Value>, NativeCompileError> {
            let mut loads = BTreeMap::new();
            let mut reads = Vec::new();
            for (i, read) in self.reads.iter().enumerate() {
                if joins.contains_key(&i) || carried.iter().any(|&(left, _, _)| i == left) {
                    reads.push(Vec::new());
                    continue;
                }
                let source = origin(read.matrix);
                let start = b.ins().iadd_imm(source, i64::from(read.first));
                if read.step == 0 {
                    let x = b.ins().load(types::F64, flags, start, 0);
                    reads.push(vec![b.ins().splat(types::F64X2, x); pairs as usize]);
                    continue;
                }
                let base = b.ins().iadd(start, at);
                let mut values = Vec::new();
                for pair in 0..pairs {
                    let offset = (pair * 16) as i32;
                    let key = (read.matrix, i64::from(read.first) + i64::from(offset));
                    let next = (key.0, key.1 + 16);
                    let value = if let Some(&v) = loads.get(&key) {
                        v
                    } else if pair + 1 < pairs && !loads.contains_key(&next) {
                        let (lo, hi) = b.ins().load_f64x2_pair(types::F64X2, flags, base, offset);
                        loads.insert(next, hi);
                        lo
                    } else {
                        b.ins().load(types::F64X2, flags, base, offset)
                    };
                    loads.insert(key, value);
                    values.push(value);
                }
                reads.push(values);
            }
            let mut outgoing = Vec::with_capacity(carried.len());
            for &(left, right, first) in carried {
                // The origins differ by one pair. The final right pack
                // starts exactly where the next tile's left stream begins.
                let (&last, prefix) = reads[right].split_last().unwrap();
                outgoing.push(last);
                reads[left] = std::iter::once(first).chain(prefix.iter().copied()).collect();
            }
            for (&i, &[left, right]) in &joins {
                reads[i] = reads[left].iter().zip(&reads[right])
                    .map(|(&a, &c)| join_neighbors(b, a, c))
                    .collect();
            }
            let mut values = Vec::<Vec<Value>>::new();
            let mut pending = vec![BTreeMap::new(); pairs as usize];
            for (at, node) in self.path.values.iter().enumerate() {
                let mut level = Vec::new();
                for pair in 0..pairs as usize {
                    let v = if let Some(value) = exact.and_then(|p| {
                        p.lower(b, &self.path.values, at, &mut pending[pair], |i| values[i][pair])
                    }) {
                        value
                    } else {
                        evaluate_node(
                            b, context.captures, node, true,
                            |i| values[i][pair], |_, i| reads[i][pair],
                        )?
                    };
                    if pairs > 1 && matches!(node, CellValue::Unary(..) | CellValue::Binary(..)) {
                        b.func.preserve_value_placement(v);
                    }
                    level.push(v);
                }
                values.push(level);
            }
            let base = b.ins().iadd(dest, at);
            for (i, packs) in values[self.path.result].chunks(2).enumerate() {
                if let Some(masks) = masks {
                    for &v in packs {
                        masks.push(b, v, true);
                    }
                }
                let offset = (i * 32) as i32;
                if let &[lo, hi] = packs {
                    b.ins().store_f64x2_pair(flags, lo, hi, base, offset);
                } else {
                    b.ins().store(flags, packs[0], base, offset);
                }
            }
            Ok(outgoing)
        };
        let pairs = self.count / 2;
        let full = pairs - pairs % group;
        let head = b.create_block();
        let done = b.create_block();
        let at = b.append_block_param(head, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        // The left and right streams in each join are disjoint from the
        // destination. Seed only a proved first pack, once per row. Do not
        // chain carries or introduce a read beyond the final full tile.
        let mut initial = vec![zero.into()];
        let mut carried = Vec::new();
        if full >= 2 * group {
            let mut used = BTreeSet::new();
            for &[left, right] in joins.values() {
                if used.contains(&left) || used.contains(&right) {
                    continue;
                }
                used.extend([left, right]);
                let read = &self.reads[left];
                let first = b.ins().load(types::F64X2, flags, origin(read.matrix), read.first);
                initial.push(first.into());
                carried.push((left, right, b.append_block_param(head, types::F64X2)));
            }
        }
        b.ins().jump(head, &initial);
        b.switch_to_block(head);
        let outgoing = tile(b, at, group, &carried)?;
        let next = b.ins().iadd_imm(at, (group * 16) as i64);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, (full * 16) as i64);
        let mut args = vec![next.into()];
        args.extend(outgoing.into_iter().map(cranelift_codegen::ir::BlockArg::from));
        b.ins().brif(more, head, &args, done, &[]);
        b.switch_to_block(done);
        if full != pairs {
            let at = b.ins().iconst(types::I64, (full * 16) as i64);
            tile(b, at, pairs - full, &[])?;
        }
        if self.count % 2 != 0 {
            let value = evaluate_scales(b, context.captures, self.path, false, exact, |b, index| {
                let read = &self.reads[index];
                let offset = read.first + (self.count - 1) as i32 * read.step;
                b.ins()
                    .load(types::F64, flags, origin(read.matrix), offset)
            })?;
            if let Some(masks) = masks {
                masks.push(b, value, false);
            }
            b.ins()
                .store(flags, value, dest, ((self.count - 1) * 8) as i32);
        }
        Ok(())
    }

    pub(super) fn register_span(&self) -> Option<(i32, usize)> {
        self.group
            .is_none()
            .then_some((((self.start - 1) * 8) as i32, self.count as usize))
    }

    pub(super) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        context: &Context<'_>,
        masks: Option<ResultMasks>,
        views: &[AdmittedView],
        destination: Value,
        registers: Option<RegisterUse<'_>>,
    ) -> Result<(), NativeCompileError> {
        if let Some(group) = self.group {
            debug_assert!(registers.is_none());
            return self.stream(b, context, masks, |i| views[i].words().0, destination, group, None);
        }
        let mut loaded = BTreeMap::new();
        // Within a disjoint fixed window, two already-required loads in the output packing can supply a shifted
        // pair with one contiguous register extraction.
        let packing = (((self.start - 1) % 2) * 8) as i32;
        let packed_reads: BTreeSet<_> =
            if cfg!(target_arch = "aarch64") && masks.is_none() && registers.is_none() {
                self.reads
                    .iter()
                    .filter(|read| read.step == 8 && read.first % 16 == packing)
                    .flat_map(|read| {
                        (0..self.count / 2).map(|pair| (read.matrix, read.first + 16 * pair as i32))
                    })
                    .collect()
            } else {
                BTreeSet::new()
            };
        for at in (0..self.count).step_by(2) {
            let vector = at + 1 < self.count;
            let result = evaluate(b, context.captures, self.path, vector, |b, index| {
                let read = &self.reads[index];
                let offset = read.first + read.step * at as i32;
                let packed = vector && read.step != 0;
                let source = views[read.matrix].words().0;
                let key = (read.matrix, offset, packed);
                let value = if let Some(&value) = loaded.get(&key) {
                    value
                } else {
                    let value = if let Some(RegisterUse::Read { bank, matrix }) = registers
                        && read.matrix == matrix
                    {
                        bank.read(b, offset, packed)
                    } else if packed
                        && offset % 16 != packing
                        && let Some(next) = offset.checked_add(8)
                        && packed_reads.contains(&(read.matrix, offset - 8))
                        && packed_reads.contains(&(read.matrix, next))
                    {
                        let [left, right] = [offset - 8, next].map(|at| {
                            *loaded.entry((read.matrix, at, true)).or_insert_with(|| {
                                b.ins().load(types::F64X2, MemFlags::new(), source, at)
                            })
                        });
                        join_neighbors(b, left, right)
                    } else {
                        let ty = if packed { types::F64X2 } else { types::F64 };
                        b.ins().load(ty, MemFlags::new(), source, offset)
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
                masks.push(b, result, vector);
            }
            let offset = ((self.start - 1 + at) * 8) as i32;
            if let Some(RegisterUse::Produce(bank)) = registers {
                b.def_var(bank.pairs[at as usize / 2], result);
            } else {
                b.ins().store(MemFlags::new(), result, destination, offset);
            }
        }
        Ok(())
    }
}

/// Concatenate the upper lane of the left pair with the lower lane of the right pair.
pub(super) fn join_neighbors(b: &mut FunctionBuilder<'_>, left: Value, right: Value) -> Value {
    let flags = MemFlags::new().with_endianness(Endianness::Little);
    let left = b.ins().bitcast(types::I8X16, flags, left);
    let right = b.ins().bitcast(types::I8X16, flags, right);
    let mask = b
        .func
        .dfg
        .immediates
        .push(ConstantData::from((8u8..24).collect::<Vec<_>>()));
    let joined = b.ins().shuffle(left, right, mask);
    b.ins().bitcast(types::F64X2, flags, joined)
}
