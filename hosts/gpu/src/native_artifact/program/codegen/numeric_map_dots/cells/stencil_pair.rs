//! Fuse two centered fixed vector maps whose source state proves their order.
use super::{
    CellPath, CellValue, evaluate, evaluate_node,
    fixed_line::{RegisterBank, join_neighbors},
    fixed_rows::span,
};
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::program::codegen::numeric_transpose::interleave;
use crate::native_artifact::program::prepare::{
    numeric_maps::dots::FixedCellWindows,
    numeric_phase::matrix_maps::Replacement,
    readonly_numeric::{Operation, Proof},
};
use cranelift_codegen::ir::{
    InstBuilder, MemFlags, StackSlot, StackSlotData, StackSlotKind, Value, immediates::Ieee64,
    types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeBufferFrameOperation as Frame, NativeBufferFrames, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeProgramArtifactPlan as Plan,
    NativeProgramFacts as Facts, NativeStructuralObservation as Observation, NativeTailLoop,
};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::codegen) struct StencilPair {
    pub producer: usize,
    pub consumer: usize,
    pub returned: usize,
    pub temporary: usize,
    pub tiled: bool,
    pairs: i32,
    group: i32,
    first: Stencil,
    second: Stencil,
}

/// Exact vector constants shared by the paired stencil maps.
pub(in crate::native_artifact::program::codegen) struct SplitLiteral {
    slot: StackSlot,
    bits: u64,
}

struct Stencil {
    path: CellPath,
    taps: Vec<usize>,
}

impl Stencil {
    fn derive(grid: &FixedCellWindows, map: &Replacement, input: usize) -> Option<Self> {
        let [window] = grid.windows.as_slice() else {
            return None;
        };
        // The omitted cells are proved same-cell identities. Interior reads
        // can each be supplied by the left, center or right SIMD window.
        if window.start != [2, 1]
            || window.count != [grid.columns.checked_sub(2)?, 1]
            || window
                .path
                .values
                .iter()
                .any(|v| matches!(v, CellValue::Capture(_)))
        {
            return None;
        }
        let binding = grid.bindings.as_slice();
        let taps = window
            .path
            .reads
            .iter()
            .map(|read| {
                let [index] = read.indices.as_slice() else {
                    return None;
                };
                if map.arrays.get(read.matrix) != Some(&input) {
                    return None;
                }
                let [first, step] = span(index, 0, [2, grid.columns - 2], grid.columns, binding)?;
                (step == 1 && first <= 2).then_some(first as usize)
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            path: window.path.clone(),
            taps,
        })
    }

    fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        captures: &BTreeMap<u32, Value>,
        windows: [Value; 3],
    ) -> Result<Value, NativeCompileError> {
        evaluate(b, captures, &self.path, true, |_, read| {
            windows[self.taps[read]]
        })
    }

    /// Emit each source node across independent pairs before proceeding
    /// to its users. The operands and arithmetic order within each result
    /// are identical to emitting the cell DAG on its own.
    fn emit_group(
        &self,
        b: &mut FunctionBuilder<'_>,
        captures: &BTreeMap<u32, Value>,
        windows: &[[Value; 3]],
        literal: Option<(u64, Value)>,
    ) -> Result<Vec<Value>, NativeCompileError> {
        let mut values = Vec::<Vec<Value>>::with_capacity(self.path.values.len());
        for node in &self.path.values {
            if let (CellValue::Constant(bits), Some((expected, value))) = (node, literal)
                && *bits == expected
            {
                values.push(vec![value; windows.len()]);
                continue;
            }
            let placed = windows.len() > 1
                && matches!(node, CellValue::Unary(_, _) | CellValue::Binary(_, _));
            let results = windows
                .iter()
                .enumerate()
                .map(|(pair, window)| {
                    let result = evaluate_node(
                        b,
                        captures,
                        node,
                        true,
                        |value| values[value][pair],
                        |_, read| window[self.taps[read]],
                    )?;
                    // Keep the independent arithmetic together through egraph
                    // elaboration, which otherwise rebuilds one use at a time.
                    if placed {
                        b.func.preserve_value_placement(result);
                    }
                    Ok(result)
                })
                .collect::<Result<Vec<_>, NativeCompileError>>()?;
            values.push(results);
        }
        Ok(values.swap_remove(self.path.result))
    }
}

/// Track exact tag constructors on one source segment. Numeric branch
/// outcomes remain unknown, so both source edges must reach a legal boundary.
#[derive(Clone, Default)]
struct State {
    at: u32,
    tags: BTreeMap<u32, u32>,
    booleans: BTreeMap<u32, bool>,
}

struct Route<'a, 'p> {
    facts: &'a Facts<'p>,
    frames: &'a NativeBufferFrames,
    tail: &'a NativeTailLoop,
    proof: &'a Proof,
    writers: &'a [u32],
    terminal: u32,
}

impl Route<'_, '_> {
    fn boundaries(&self, at: u32, tag: Option<u32>) -> Option<BTreeSet<u32>> {
        let carrier = self.tail.carrier().get();
        let plan = self.facts.plan();
        let entry = |at, tag: Option<u32>| State {
            at,
            tags: tag.map(|tag| (carrier, tag)).into_iter().collect(),
            booleans: BTreeMap::new(),
        };
        let mut pending = vec![entry(at, tag)];
        let mut boundaries = BTreeSet::new();
        for _ in 0..512 {
            let Some(mut state) = pending.pop() else {
                return Some(boundaries);
            };
            let at = state.at;
            if self.writers.contains(&at) {
                boundaries.insert(at);
                continue;
            }
            if at == self.terminal || at == self.tail.exit() {
                boundaries.insert(self.terminal);
                continue;
            }
            if self.proof.sites.binary_search(&(at as usize)).is_err() {
                return None;
            }
            if at == self.tail.latch() {
                pending.push(entry(
                    self.tail.header(),
                    Some(*state.tags.get(&self.tail.next().get())?),
                ));
                continue;
            }
            let block = plan.blocks().get(at as usize)?;
            let definition = match block.action() {
                Action::Scalar(Scalar::None) => None,
                Action::Scalar(Scalar::Copy { source, output }) => Some((
                    output.get(),
                    state.tags.get(&source.get()).copied(),
                    state.booleans.get(&source.get()).copied(),
                )),
                Action::Scalar(Scalar::Primitive { output, .. }) => {
                    Some((output.get(), None, None))
                }
                Action::Structural {
                    source,
                    path,
                    observation: Observation::EnumOrdinal { ordinal },
                    output,
                } if path.is_empty() => Some((
                    output.get(),
                    None,
                    state.tags.get(&source.get()).map(|&tag| tag == *ordinal),
                )),
                Action::Structural { output, .. } => Some((output.get(), None, None)),
                Action::LibraryCall { output, .. } => {
                    let tag = match self.frames.action(at as usize)?.operation() {
                        Frame::EnumPack {
                            output: value,
                            ordinal,
                            ..
                        } if value == output => Some(*ordinal),
                        Frame::Copy {
                            source,
                            output: value,
                        } if value == output => state.tags.get(&source.get()).copied(),
                        _ => None,
                    };
                    Some((output.get(), tag, None))
                }
                _ => return None,
            };
            if let Some((word, tag, truth)) = definition {
                if word == carrier {
                    return None;
                }
                state.tags.remove(&word);
                state.booleans.remove(&word);
                if let Some(tag) = tag {
                    state.tags.insert(word, tag);
                }
                if let Some(truth) = truth {
                    state.booleans.insert(word, truth);
                }
            }
            match block.terminator() {
                Term::TailHeader { body, .. } if at == self.tail.header() => state.at = body,
                Term::Scalar(Branch::Jump(next)) => state.at = next,
                Term::Scalar(
                    Branch::Branch { yes, no, .. } | Branch::LiteralBranch { yes, no, .. },
                ) => {
                    let known = match block.terminator() {
                        Term::Scalar(Branch::Branch { condition, .. }) => [Some(condition), None],
                        Term::Scalar(Branch::LiteralBranch { left, right, .. }) => {
                            [Some(left), Some(right)]
                        }
                        _ => unreachable!(),
                    }
                    .into_iter()
                    .flatten()
                    .find_map(|value| {
                        let &truth = state.booleans.get(&value.get())?;
                        let (false_edge, true_edge) = self.facts.boolean_branch_edges(at, value)?;
                        Some(if truth { true_edge } else { false_edge })
                    });
                    state.at = if let Some(next) = known {
                        next
                    } else {
                        pending.push(State {
                            at: no,
                            ..state.clone()
                        });
                        yes
                    };
                }
                _ => return None,
            }
            pending.push(state);
        }
        None
    }
}

/// Derive a cyclic order from reachable tags and both sides of every
/// unresolved branch. An early exit is allowed only between complete cycles.
pub(super) fn writer_order(
    plan: &Plan,
    frames: &NativeBufferFrames,
    tail: &NativeTailLoop,
    proof: &Proof,
    terminal: usize,
) -> Option<Vec<usize>> {
    let writers = proof
        .actions
        .iter()
        .filter_map(|(site, operation)| {
            matches!(operation, Operation::Map { .. }).then(|| u32::try_from(*site).ok())
        })
        .collect::<Option<Vec<_>>>()?;
    if writers.len() < 2 {
        return None;
    }
    let entry = proof.tagged.as_ref()?.prefix.as_ref()?.longest;
    let facts = plan.facts();
    let terminal = u32::try_from(terminal).ok()?;
    let route = Route {
        facts: &facts,
        frames,
        tail,
        proof,
        writers: &writers,
        terminal,
    };
    let mut next = route.boundaries(tail.header(), Some(entry))?;
    next.remove(&terminal);
    let mut order = Vec::new();
    while order.len() < writers.len() {
        let at = next.pop_first()? as usize;
        if !next.is_empty() || order.contains(&at) {
            return None;
        }
        let Operation::Map { replacement } = proof.action(at)? else {
            return None;
        };
        order.push(at);
        next = route.boundaries(replacement.source.after, None)?;
    }
    next.is_subset(&BTreeSet::from([order[0] as u32, terminal]))
        .then_some(order)
}

/// A phase can return before either writer. After the first writer it
/// must reach the second before it revisits the first or returns.
pub(in crate::native_artifact::program::codegen) fn prove_alternating(
    plan: &Plan,
    frames: &NativeBufferFrames,
    tail: &NativeTailLoop,
    proof: &Proof,
    terminal: usize,
    [(producer, first), (consumer, second)]: [(usize, &Replacement); 2],
) -> Option<()> {
    let entry_tag = proof.tagged.as_ref()?.prefix.as_ref()?.longest;
    let facts = plan.facts();
    let [p, c] = [u32::try_from(producer).ok()?, u32::try_from(consumer).ok()?];
    let terminal = u32::try_from(terminal).ok()?;
    let route = Route {
        facts: &facts,
        frames,
        tail,
        proof,
        writers: &[p, c],
        terminal,
    };
    let start = route.boundaries(tail.header(), Some(entry_tag))?;
    let allowed = BTreeSet::from([p, terminal]);
    if !start.contains(&p)
        || !start.is_subset(&allowed)
        || route.boundaries(first.source.after, None)? != BTreeSet::from([c])
        || !route
            .boundaries(second.source.after, None)?
            .is_subset(&allowed)
    {
        return None;
    }
    Some(())
}

// Profitability is separate from window, boundary and recurrence legality.
// Count temporaries live across each source operation. Reads alias the input
// window, and a select needs one extra register for its comparison mask.
fn temporary_pressure(nodes: &[CellValue]) -> Option<usize> {
    let mut live = BTreeSet::new();
    let mut peak = 0;
    for (at, node) in nodes.iter().enumerate().rev() {
        if matches!(node, CellValue::Read(_)) {
            continue;
        }
        live.remove(&at);
        let mut input = |i| {
            if i >= at {
                return None;
            }
            if !matches!(nodes[i], CellValue::Read(_)) {
                live.insert(i);
            }
            Some(())
        };
        match *node {
            CellValue::Unary(_, i) => input(i)?,
            CellValue::Binary(_, inputs) => {
                for i in inputs {
                    input(i)?;
                }
            }
            CellValue::CompareSelect { compared, arms, .. } => {
                for i in compared.into_iter().chain(arms) {
                    input(i)?;
                }
            }
            _ => {}
        }
        let mask = usize::from(matches!(node, CellValue::CompareSelect { .. }));
        peak = peak.max(live.len() + 1 + mask);
    }
    Some(peak.max(1))
}

fn schedule_group(pairs: usize, temporary: usize, registers: usize) -> Option<i32> {
    // Keep the old bank plus two endpoint packs, two producer neighbors
    // and the two rolling input neighbors. Only replicate independent DAG
    // temporaries when they fit the remaining vector register budget.
    let free = registers.checked_sub(pairs.checked_add(6)?)?;
    [4, 2, 1].into_iter().find(|&width| {
        let group = width as usize;
        (group == 1 || pairs >= 3 * group) && temporary <= free / group
    })
}

impl StencilPair {
    pub(in crate::native_artifact::program::codegen) fn derive(
        plan: &Plan,
        frames: &NativeBufferFrames,
        tail: &NativeTailLoop,
        proof: &Proof,
        terminal: usize,
        [(producer, first), (consumer, second)]: [(usize, &Replacement); 2],
        grids: &[FixedCellWindows],
    ) -> Option<Self> {
        let [a, b] = grids else { return None };
        if a.columns != b.columns || a.columns < 4 || a.columns % 2 != 0 {
            return None;
        }
        let pairs = usize::try_from((a.columns - 2) / 2).ok()?;
        let registers = if cfg!(target_arch = "aarch64") {
            32
        } else {
            16
        };
        i32::try_from(a.columns.checked_mul(8)?).ok()?;
        let first_kernel = Stencil::derive(a, first, second.target)?;
        let second_kernel = Stencil::derive(b, second, first.target)?;
        let pressure = temporary_pressure(&first_kernel.path.values)?
            .max(temporary_pressure(&second_kernel.path.values)?);
        let tiled = pairs > registers;
        let group = if tiled {
            if !cfg!(all(target_arch = "aarch64", target_endian = "little")) {
                return None;
            }
            // Two adjacent load streams, one rolling producer and a bounded
            // number of independent arithmetic chains. The size of the
            // vector no longer determines the number of live registers.
            [4, 2, 1]
                .into_iter()
                .find(|&n| (pressure + 2) * n + 4 <= registers)? as i32
        } else {
            schedule_group(pairs, pressure, registers)?
        };
        prove_alternating(
            plan,
            frames,
            tail,
            proof,
            terminal,
            [(producer, first), (consumer, second)],
        )?;
        Some(Self {
            producer,
            consumer,
            returned: second.target,
            temporary: first.target,
            tiled,
            pairs: i32::try_from(pairs).ok()?,
            group,
            first: first_kernel,
            second: second_kernel,
        })
    }

    pub(in crate::native_artifact::program::codegen) fn returned_cells(&self) -> usize {
        self.pairs as usize * 2
    }

    pub(in crate::native_artifact::program::codegen) fn split_lanes(&self) -> bool {
        // Each of the four endpoints can need two lane transfers per step.
        // Leave enough interior pairs to amortize these and the two transposes.
        let adjacent_shuffles = 2 * (self.pairs + 1);
        let endpoint_transfers = 8;
        self.pairs % 2 == 0 && adjacent_shuffles >= 2 * endpoint_transfers
    }

    pub(in crate::native_artifact::program::codegen) fn stage_split_literal(
        &self,
        b: &mut FunctionBuilder<'_>,
    ) -> Option<SplitLiteral> {
        if !self.split_lanes() {
            return None;
        }
        let mut literals = self
            .first
            .path
            .values
            .iter()
            .chain(&self.second.path.values)
            .filter_map(|value| match *value {
                CellValue::Constant(bits) => Some(bits),
                _ => None,
            });
        let bits = literals.next()?;
        if literals.any(|other| other != bits) {
            return None;
        }
        let slot =
            b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 16, 4));
        let value = b.ins().f64const(Ieee64::with_bits(bits));
        let lanes = b.ins().splat(types::F64X2, value);
        b.ins().stack_store(lanes, slot, 0);
        Some(SplitLiteral { slot, bits })
    }

    fn boundary_pair(&self, b: &mut FunctionBuilder<'_>, base: Value) -> Value {
        let low = b.ins().load(types::F64, MemFlags::new(), base, 0);
        let high = b
            .ins()
            .load(types::F64, MemFlags::new(), base, 8 + self.pairs * 16);
        let first = b.ins().scalar_to_vector(types::F64X2, low);
        b.ins().insertlane(first, high, 1)
    }

    /// Borrowed seeds keep both endpoints unchanged across every sweep.
    pub(in crate::native_artifact::program::codegen) fn stage_split_boundaries(
        &self,
        b: &mut FunctionBuilder<'_>,
        bases: [Value; 2],
    ) -> Option<[Value; 2]> {
        self.split_lanes()
            .then(|| bases.map(|base| self.boundary_pair(b, base)))
    }

    /// Put each half in one lane. Compute the first and last producer pairs
    /// early so the consumer sees the adjacent cell across the lane split.
    /// Stream the interior through neighboring values and the two endpoints.
    fn emit_split(
        &self,
        b: &mut FunctionBuilder<'_>,
        bases: [Value; 2],
        bank: &RegisterBank,
        operand: Option<&SplitLiteral>,
        boundaries: Option<[Value; 2]>,
    ) -> Result<(), NativeCompileError> {
        let boundary = |b: &mut FunctionBuilder<'_>, at: usize| {
            boundaries.map_or_else(|| self.boundary_pair(b, bases[at]), |ends| ends[at])
        };
        let captures = BTreeMap::new();
        let literal = operand.map(|packed| {
            (
                packed.bits,
                b.ins().stack_load(types::F64X2, packed.slot, 0),
            )
        });
        let last = self.pairs - 1;
        let first_input = bank.get_pair(b, 0);
        let last_input = bank.get_pair(b, last);
        let source_ends = boundary(b, 0);
        let [left, _] = interleave(b, source_ends, last_input);
        let [_, right] = interleave(b, first_input, source_ends);
        let second_input = bank.get_pair(b, 1);
        let penultimate_input = bank.get_pair(b, last - 1);
        let endpoints = self.first.emit_group(
            b,
            &captures,
            &[
                [left, first_input, second_input],
                [penultimate_input, last_input, right],
            ],
            literal,
        )?;
        let [first_value, last_value] =
            <[Value; 2]>::try_from(endpoints.as_slice()).expect("two producer endpoints");

        let temporary_ends = boundary(b, 1);
        let [mut before, _] = interleave(b, temporary_ends, last_value);
        let mut at = first_value;
        let group = self.group;
        for start in (0..self.pairs).step_by(group as usize) {
            let end = (start + group).min(self.pairs);
            let inputs = (start + 1..=end.min(last - 1))
                .map(|pair| [pair - 1, pair, pair + 1].map(|index| bank.get_pair(b, index)))
                .collect::<Vec<_>>();
            let mut neighbors = vec![before, at];
            neighbors.extend(self.first.emit_group(b, &captures, &inputs, literal)?);
            if (start + 1..=end).contains(&last) {
                neighbors.push(last_value);
            }
            if end > last {
                let [_, after] = interleave(b, first_value, temporary_ends);
                neighbors.push(after);
            }
            let consumers = neighbors
                .windows(3)
                .map(|window| <[Value; 3]>::try_from(window).expect("three stencil neighbors"))
                .collect::<Vec<_>>();
            let updates = self.second.emit_group(b, &captures, &consumers, literal)?;
            debug_assert_eq!(updates.len() as i32, end - start);
            // The next tile's producer needs the first untouched A pack.
            // This tile can therefore publish its returned registers now.
            for (pair, value) in (start..end).zip(updates) {
                bank.set_pair(b, pair, value);
            }
            [before, at] = <[Value; 2]>::try_from(&neighbors[neighbors.len() - 2..])
                .expect("two carried producer packs");
        }
        Ok(())
    }

    /// B[j..j+2] needs A[j-1..j+3]. Together with the preceding B pair
    /// it completes A[j-1..j+1]. Thus a group of g producer pairs writes
    /// only through j+2g-2, strictly before the next group's first read
    /// at j+2g-1. The first and last scalar consumers use the respective
    /// unchanged endpoints of B. The initial source is borrowed. Every
    /// later source is the unpublished result itself.
    pub(in crate::native_artifact::program::codegen) fn emit_tiles(
        &self,
        b: &mut FunctionBuilder<'_>,
        source: Value,
        result: Value,
        temporary: Value,
    ) -> Result<(), NativeCompileError> {
        debug_assert!(self.tiled && self.pairs > self.group);
        let flags = MemFlags::new();
        let captures = BTreeMap::new();
        let pair =
            |b: &mut FunctionBuilder<'_>, base, at| b.ins().load(types::F64X2, flags, base, at);
        let initial = [0, 8, 16].map(|x| pair(b, source, x));
        let first = self.first.emit(b, &captures, initial)?;
        let endpoint =
            |b: &mut FunctionBuilder<'_>, pack, left: bool| -> Result<(), NativeCompileError> {
                let edge = if left { 0 } else { 8 + 16 * self.pairs };
                let seed = b.ins().load(types::F64, flags, temporary, edge);
                let low = b.ins().extractlane(pack, 0);
                let high = b.ins().extractlane(pack, 1);
                let window = if left {
                    [seed, low, high]
                } else {
                    [low, high, seed]
                };
                let cell = evaluate(b, &captures, &self.second.path, false, |_, index| {
                    window[self.second.taps[index]]
                })?;
                let offset = if left { 8 } else { 16 * self.pairs };
                b.ins().store(flags, cell, result, offset);
                Ok(())
            };
        endpoint(b, first, true)?;
        let group = |b: &mut FunctionBuilder<'_>,
                     at,
                     before,
                     width: i32|
         -> Result<Value, NativeCompileError> {
            let base = b.ins().iadd(source, at);
            let centers = b.ins().iadd_imm(base, 8);
            let load = |b: &mut FunctionBuilder<'_>, source| {
                let mut values = Vec::new();
                for i in (0..width).step_by(2) {
                    if i + 1 < width {
                        let (a, c) = b.ins().load_f64x2_pair(types::F64X2, flags, source, 16 * i);
                        values.extend([a, c]);
                    } else {
                        values.push(pair(b, source, 16 * i));
                    }
                }
                values
            };
            let mut sides = load(b, base);
            sides.push(pair(b, base, 16 * width));
            let inputs = sides
                .windows(2)
                .zip(load(b, centers))
                .map(|(s, mid)| [s[0], mid, s[1]])
                .collect::<Vec<_>>();
            let produced = self.first.emit_group(b, &captures, &inputs, None)?;
            let mut prior = before;
            let windows = produced
                .into_iter()
                .map(|next| {
                    let middle = join_neighbors(b, prior, next);
                    let window = [prior, middle, next];
                    prior = next;
                    window
                })
                .collect::<Vec<_>>();
            let results = self.second.emit_group(b, &captures, &windows, None)?;
            let base = b.ins().iadd(result, at);
            for (i, values) in results.chunks(2).enumerate() {
                let offset = (i * 32) as i32;
                if let &[lo, hi] = values {
                    b.ins().store_f64x2_pair(flags, lo, hi, base, offset);
                } else {
                    b.ins().store(flags, values[0], base, offset);
                }
            }
            Ok(prior)
        };

        let main = b.create_block();
        let tail = b.create_block();
        let base = b.append_block_param(main, types::I64);
        let prior = b.append_block_param(main, types::F64X2);
        let remaining = b.append_block_param(main, types::I64);
        let groups = b
            .ins()
            .iconst(types::I64, i64::from((self.pairs - 1) / self.group));
        let start = b.ins().iconst(types::I64, 16);
        b.ins()
            .jump(main, &[start.into(), first.into(), groups.into()]);
        b.switch_to_block(main);
        let last = group(b, base, prior, self.group)?;
        let next = b.ins().iadd_imm(base, i64::from(16 * self.group));
        let fewer = b.ins().iadd_imm(remaining, -1);
        b.ins().brif(
            fewer,
            main,
            &[next.into(), last.into(), fewer.into()],
            tail,
            &[],
        );
        b.switch_to_block(tail);
        let extra = (self.pairs - 1) % self.group;
        let last = if extra != 0 {
            group(b, next, last, extra)?
        } else {
            last
        };
        endpoint(b, last, false)
    }

    pub(in crate::native_artifact::program::codegen) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        [result, temporary]: [Value; 2],
        bank: &RegisterBank,
        operand: Option<&SplitLiteral>,
        boundaries: Option<[Value; 2]>,
    ) -> Result<(), NativeCompileError> {
        if self.split_lanes() {
            return self.emit_split(b, [result, temporary], bank, operand, boundaries);
        }
        let captures = BTreeMap::new();
        let flags = MemFlags::new();
        let edge = |b: &mut FunctionBuilder<'_>, base, offset| {
            let value = b.ins().load(types::F64, flags, base, offset);
            b.ins().splat(types::F64X2, value)
        };
        let last_edge = 8 + self.pairs * 16;
        let left_edge = edge(b, result, 0);
        let mut center = bank.get_pair(b, 0);
        let mut left = join_neighbors(b, left_edge, center);
        let left_temp_edge = edge(b, temporary, 0);
        let mut left_temp = None;
        let mut center_temp = None;
        for pair in 0..self.pairs {
            let next = if pair + 1 == self.pairs {
                edge(b, result, last_edge)
            } else {
                bank.get_pair(b, pair + 1)
            };
            let right = join_neighbors(b, center, next);
            let computed = self.first.emit(b, &captures, [left, center, right])?;
            if let Some(current) = center_temp {
                let left = left_temp.unwrap_or_else(|| join_neighbors(b, left_temp_edge, current));
                let right = join_neighbors(b, current, computed);
                let update = self.second.emit(b, &captures, [left, current, right])?;
                // The next producer pair has already read the last old cell
                // in this store. The joined pair supplies the next left tap.
                bank.set_pair(b, pair - 1, update);
                left_temp = Some(right);
            }
            center_temp = Some(computed);
            left = right;
            center = next;
        }
        let right_temp = edge(b, temporary, last_edge);
        let current = center_temp.expect("the admitted vector has an interior pair");
        let left = left_temp.unwrap_or_else(|| join_neighbors(b, left_temp_edge, current));
        let right = join_neighbors(b, current, right_temp);
        let update = self.second.emit(b, &captures, [left, current, right])?;
        bank.set_pair(b, self.pairs - 1, update);
        Ok(())
    }
}

#[cfg(test)]
mod pressure_tests {
    use super::*;
    use mech_engine::native_artifact::NativeScalarOp::F64Add;

    #[test]
    fn lifetimes_and_register_file_determine_the_window() {
        let cheap = [CellValue::Read(0), CellValue::Binary(F64Add, [0, 0])];
        let deep = [
            CellValue::Constant(1),
            CellValue::Constant(2),
            CellValue::Constant(3),
            CellValue::Binary(F64Add, [0, 1]),
            CellValue::Binary(F64Add, [2, 3]),
        ];
        let shallow = temporary_pressure(&cheap).unwrap();
        let heavy = temporary_pressure(&deep).unwrap();
        assert!(heavy > shallow);
        assert!(schedule_group(24, shallow, 32).is_some());
        assert!(schedule_group(24, heavy, 32).is_none());
        assert!(schedule_group(24, shallow, 16).is_none());
        assert_eq!(schedule_group(12, shallow, 32), Some(4));
        assert_eq!(
            temporary_pressure(&[CellValue::Binary(F64Add, [0, 1])]),
            None
        );
    }
}
