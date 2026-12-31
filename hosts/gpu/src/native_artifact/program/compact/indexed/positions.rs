//! Compress or expand rows at positions selected by independent cursor bits.
//! Interpret both control paths and prove all integer intermediates exact.
//! No shape, dimension count or residue is built into the transfer.
use super::super::arrays::Arrays;
use super::*;
use crate::native_artifact::{compact_runtime::INVALID, compiler::guard};
use cranelift_module::DataDescription;
use mech_engine::{ComprehensionKind, native_artifact::NativeCollectionPrimitive as Primitive};
mod bits;
use bits::{Expr, Mask};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Read(Id, Id),
    Fill(u64),
}

#[derive(Default)]
struct Path {
    sites: BTreeSet<usize>,
    steps: Vec<(Op, Id, Id, Id)>,
    test: Option<Id>,
    push: Option<Cell>,
}
impl Path {
    fn follow(input: &Input<'_>, iteration: u32, take: bool) -> Option<Self> {
        let Loop::Collection(c) = &input.plan.iterations()[iteration as usize] else {
            return None;
        };
        if !matches!(input.plan.blocks()[c.body() as usize].action(),
            Action::CollectionElement{iteration:i} if *i==iteration)
        {
            return None;
        }
        let mut path = Self::default();
        let mut address = None;
        let mut read = None;
        let mut aliases = BTreeMap::new();
        let mut site = c.body();
        while site != c.latch() {
            let at = site as usize;
            let block = input.plan.blocks().get(at)?;
            if !path.sites.insert(at)
                || path.sites.len() > 96
                || block.iteration() != Some(iteration)
            {
                return None;
            }
            let resolve = |id: Id| {
                aliases.get(&id.get()).copied().or_else(|| {
                    (input.layout.ty(id.get()).kind == DOUBLE)
                        .then(|| input.bits(id).map(Cell::Fill))
                        .flatten()
                })
            };
            match block.action() {
                Action::CollectionElement { iteration: i }
                    if *i == iteration && site == c.body() =>
                {
                    ()
                }
                Action::Scalar(Scalar::None) => (),
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => {
                    let &[x, y] = operands.as_ref() else {
                        return None;
                    };
                    // A conditional read may compute its index inside
                    // the taken arm. Prove that arithmetic as well. The
                    // only operation handled separately is the final
                    // conversion to the matrix's one-based index.
                    if address.is_some() || (path.test.is_some() && !take) {
                        return None;
                    }
                    let one_based = path.test.is_some()
                        && *op == Op::U64Add
                        && (input.bits(x) == Some(1) || input.bits(y) == Some(1));
                    if one_based {
                        let base = if input.bits(y) == Some(1) { x } else { y };
                        address = Some((*output, base));
                    } else if matches!(
                        op,
                        Op::U64Div | Op::U64Rem | Op::U64Mul | Op::U64Add | Op::U64Eq | Op::BoolAnd
                    ) {
                        path.steps.push((*op, x, y, *output));
                    } else {
                        return None;
                    }
                }
                Action::LibraryCall { template, .. }
                    if template.primitive() == Primitive::MatrixScalarAccess && read.is_none() =>
                {
                    let Recipe::Read {
                        source,
                        index,
                        column: None,
                        output,
                    } = &input.actions[at]
                    else {
                        return None;
                    };
                    let (one_based, base) = address?;
                    if one_based != *index || input.layout.ty(output.get()).kind != DOUBLE {
                        return None;
                    }
                    input.array(*source, DOUBLE)?;
                    read = Some(Cell::Read(*source, base));
                    aliases.insert(output.get(), read?);
                }
                Action::Scalar(Scalar::Copy { source, output }) if path.test.is_some() => {
                    let cell = resolve(*source)?;
                    aliases.insert(output.get(), cell);
                }
                Action::CollectionPush { collection, value }
                    if *collection == c.collection()
                        && path.push.is_none()
                        && path.test.is_some() =>
                {
                    path.push = Some(resolve(*value)?);
                }
                _ => return None,
            }
            let choose = |path: &mut Self, id: Id, yes, no| {
                if *path.test.get_or_insert(id) != id {
                    return None;
                }
                Some(if take { yes } else { no })
            };
            site = match block.terminator() {
                Term::Scalar(Branch::Jump(s)) => s,
                Term::Scalar(Branch::Branch { condition, yes, no }) => {
                    choose(&mut path, condition, yes, no)?
                }
                Term::Scalar(Branch::LiteralBranch {
                    left,
                    right,
                    yes,
                    no,
                }) => match input.bits(right)? {
                    1 => choose(&mut path, left, yes, no)?,
                    0 => choose(&mut path, left, no, yes)?,
                    _ => return None,
                },
                _ => return None,
            };
        }
        if path.test.is_none()
            || address.is_some() != read.is_some()
            || (read.is_some() && read != path.push)
        {
            return None;
        }
        Some(path)
    }
}

pub(in crate::native_artifact::program::compact) struct Transfer {
    sites: BTreeSet<usize>,
    input: Id,
    collection: u32,
    scale: Option<Id>,
    masks: Vec<Mask>,
    fill: Option<u64>,
}
impl Transfer {
    // A zero-filled expansion with one selected low bit per coordinate.
    // Pick a phase from the bit proof, then require the actual mask and
    // value to match it at run time. Other periods retain normal lowering.
    pub(in crate::native_artifact::program::compact) fn expansion(
        input: &Input<'_>,
        iteration: u32,
        sites: &mut BTreeSet<usize>,
    ) -> Option<(Self, Id, u32, [i8; 3])> {
        let t = Self::derive(input, iteration)?;
        if t.fill != Some(0) {
            return None;
        }
        let side = t.scale?.get();
        let source = t.input;
        let phase = t.phase()?;
        sites.extend(&t.sites);
        Some((t, source, side, phase))
    }

    pub(in crate::native_artifact::program::compact) fn phase(&self) -> Option<[i8; 3]> {
        self.scale?;
        (2..=18).find_map(|k| {
            let m = self.masks[k];
            let bits = [1u64, 1 << k, 1 << (2 * k)];
            (m.fixed == bits.iter().sum::<u64>())
                .then(|| bits.map(|bit| i8::from(m.value & bit != 0)))
        })
    }

    pub(in crate::native_artifact::program::compact) fn require_phase<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        n: Value,
        plane: Value,
        phase: [i8; 3],
        miss: Block,
    ) -> Result<(), NativeCompileError> {
        // mask() proves that the shared side is a power of two. With n>=4
        // these are three distinct bits in the complete n^3 domain.
        let (fixed, value) = self.mask(module, b, words, layout, miss)?;
        let mut mask = b.ins().iconst(types::I64, 1);
        let mut required = b.ins().iconst(types::I64, i64::from(phase[0]));
        for (bit, selected) in [(n, phase[1]), (plane, phase[2])] {
            mask = b.ins().bor(mask, bit);
            if selected != 0 {
                required = b.ins().bor(required, bit);
            }
        }
        let a = b.ins().icmp(I::Equal, mask, fixed);
        let v = b.ins().icmp(I::Equal, required, value);
        let ok = b.ins().band(a, v);
        guard(b, ok, miss, INVALID);
        Ok(())
    }

    // A fused consumer must read exactly the preceding producer.
    // All non-constant arithmetic must use the same bound as the producer.
    pub(in crate::native_artifact::program::compact) fn compression(
        input: &Input<'_>,
        iteration: u32,
        producer: u32,
        side: u32,
        sites: &mut BTreeSet<usize>,
    ) -> Option<Self> {
        let transfer = Self::derive(input, iteration)?;
        if transfer.input.get() != producer
            || transfer.fill.is_some()
            || transfer.scale.is_some_and(|id| id.get() != side)
            || !sites.is_disjoint(&transfer.sites)
        {
            return None;
        }
        sites.extend(&transfer.sites);
        Some(transfer)
    }
    pub(in crate::native_artifact::program::compact) fn positions<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        count: Value,
        miss: Block,
    ) -> Result<Positions, NativeCompileError> {
        let (fixed, value) = self.mask(module, b, words, layout, miss)?;
        let any = b.ins().icmp_imm(I::NotEqual, fixed, 0);
        guard(b, any, miss, INVALID);
        // The selected bits must all be below the lowest set bit of
        // count. This also excludes empty ranges and incomplete periods.
        let neg = b.ins().ineg(count);
        let low = b.ins().band(count, neg);
        let complete = b.ins().icmp(I::UnsignedLessThan, fixed, low);
        guard(b, complete, miss, INVALID);
        let shift = b.ins().popcnt(fixed);
        let selected = b.ins().ushr(count, shift);
        Ok(Positions {
            fixed,
            value,
            len: selected,
        })
    }

    fn derive(input: &Input<'_>, iteration: u32) -> Option<Self> {
        let Loop::Collection(c) = &input.plan.iterations()[iteration as usize] else {
            return None;
        };
        let def = &input.plan.collections()[c.collection() as usize];
        if !matches!(c.source(), Source::U64Range(_))
            || !matches!(
                def.result(),
                mech_engine::native_artifact::NativeCollectionResult::Materialized
            )
            || def.kind() != ComprehensionKind::Matrix
            || def.generators() != [iteration]
            || input.layout.ty(c.element()?.get()).kind != INDEX
            || !matches!(
                input.plan.blocks()[c.header() as usize].action(),
                Action::Scalar(Scalar::None)
            )
        {
            return None;
        }
        input.array(def.output(), DOUBLE)?;
        let yes = Path::follow(input, iteration, true)?;
        let no = Path::follow(input, iteration, false)?;
        let (Some(Cell::Read(source, address)), fill) = (yes.push, no.push) else {
            return None;
        };
        let fill = match fill {
            Some(Cell::Fill(v)) => Some(v),
            None => None,
            _ => return None,
        };
        let sites = yes.sites.union(&no.sites).copied().collect::<BTreeSet<_>>();
        // The jump to exit keeps the header's normal edge cleanup.
        // No bypassed backedge may own an additional retirement.
        let header = c.header() as usize;
        let latch = c.latch() as usize;
        if !input.owners.retire_after(latch).is_empty()
            || !input
                .owners
                .retire_on_edge(header, c.body() as usize)
                .is_empty()
            || !input.owners.retire_on_edge(latch, header).is_empty()
            || input.plan.activation_boundary() == Some(c.latch())
            || !input.closed(&sites, latch, &BTreeSet::new())
            || sites
                .iter()
                .any(|&s| input.plan.activation_boundary() == Some(s as u32))
            || !input.owners.live_at_entry(
                c.header() as usize,
                input.layout.slot(source.get()) + super::super::layout::ARRAY_OWNER,
            )
        {
            return None;
        }
        let cursor = c.element()?;
        let mut locals = BTreeSet::from([cursor.get()]);
        let mut scale = None;
        for &(_, x, y, out) in &yes.steps {
            for id in [x, y] {
                if !locals.contains(&id.get()) && input.bits(id).is_none() {
                    if input.layout.ty(id.get()).kind != INDEX || *scale.get_or_insert(id) != id {
                        return None;
                    }
                }
            }
            if !locals.insert(out.get()) {
                return None;
            }
        }
        // A single dynamic power of two has only 64 possible shifts.
        // Invalid shifts get a zero mask, which always declines at entry.
        let prove = |shift| -> Option<Mask> {
            let mut values = BTreeMap::from([(cursor.get(), Expr::cursor())]);
            if let Some(s) = scale {
                values.insert(s.get(), Expr::Literal(1u64 << shift));
            }
            for &(op, x, y, out) in &yes.steps {
                let get = |id: Id| {
                    values
                        .get(&id.get())
                        .copied()
                        .or_else(|| input.bits(id).map(Expr::Literal))
                };
                let result = get(x)?.apply(op, get(y)?)?;
                values.insert(out.get(), result);
            }
            let Expr::Test(m) = *values.get(&yes.test?.get())? else {
                return None;
            };
            let index = *values.get(&address.get())?;
            let correct = if fill.is_some() {
                index.is_ordinal(m)
            } else {
                index == Expr::cursor()
            };
            (correct && m.fixed != 0).then_some(m)
        };
        let masks = (0..if scale.is_some() { 64 } else { 1 })
            .map(|s| prove(s).unwrap_or(Mask { fixed: 0, value: 0 }))
            .collect::<Vec<_>>();
        if masks.iter().all(|m| m.fixed == 0) {
            return None;
        }
        Some(Self {
            sites,
            input: source,
            collection: c.collection(),
            scale,
            masks,
            fill,
        })
    }

    fn mask<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        miss: Block,
    ) -> Result<(Value, Value), NativeCompileError> {
        let Some(scale) = self.scale else {
            let m = self.masks[0];
            return Ok((
                b.ins().iconst(types::I64, m.fixed as i64),
                b.ins().iconst(types::I64, m.value as i64),
            ));
        };
        let n = words.read(b, layout.slot(scale.get()));
        let positive = b.ins().icmp_imm(I::NotEqual, n, 0);
        guard(b, positive, miss, INVALID);
        let prev = b.ins().iadd_imm(n, -1);
        let rest = b.ins().band(n, prev);
        let power = b.ins().icmp_imm(I::Equal, rest, 0);
        guard(b, power, miss, INVALID);
        let table = module
            .declare_anonymous_data(false, false)
            .map_err(backend)?;
        let mut data = DataDescription::new();
        let bytes = self
            .masks
            .iter()
            .flat_map(|m| [m.fixed, m.value])
            .flat_map(u64::to_ne_bytes)
            .collect::<Vec<_>>();
        data.define(bytes.into_boxed_slice());
        data.set_align(8);
        module.define_data(table, &data).map_err(backend)?;
        let symbol = module.declare_data_in_func(table, b.func);
        let base = b.ins().global_value(types::I64, symbol);
        let shift = b.ins().ctz(n);
        let offset = b.ins().ishl_imm(shift, 4);
        let ptr = b.ins().iadd(base, offset);
        let fixed = b.ins().load(types::I64, MemFlags::new(), ptr, 0);
        let value = b.ins().load(types::I64, MemFlags::new(), ptr, 8);
        Ok((fixed, value))
    }
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact) struct Positions {
    fixed: Value,
    value: Value,
    pub(in crate::native_artifact::program::compact) len: Value,
}

pub(in crate::native_artifact::program::compact) struct Cursor {
    body: Block,
    positions: Positions,
    pub(in crate::native_artifact::program::compact) pos: Value,
    pub(in crate::native_artifact::program::compact) ordinal: Value,
}

impl Positions {
    pub(in crate::native_artifact::program::compact) fn start(
        self,
        b: &mut FunctionBuilder<'_>,
    ) -> Cursor {
        let zero = b.ins().iconst(types::I64, 0);
        let value = self.value;
        let body = b.create_block();
        let pos = b.append_block_param(body, types::I64);
        let ordinal = b.append_block_param(body, types::I64);
        b.ins().jump(body, &[value.into(), zero.into()]);
        b.switch_to_block(body);
        Cursor {
            body,
            positions: self,
            pos,
            ordinal,
        }
    }
}

impl Cursor {
    pub(in crate::native_artifact::program::compact) fn finish(self, b: &mut FunctionBuilder<'_>) {
        let Self {
            body,
            positions:
                Positions {
                    fixed,
                    value,
                    len: selected,
                },
            pos,
            ordinal,
        } = self;
        let done = b.create_block();
        // Set the fixed positions to one so the carry skips them.
        // Restore their required values after incrementing.
        let ones = b.ins().bor(pos, fixed);
        let plus = b.ins().iadd_imm(ones, 1);
        let varying = b.ins().band_not(plus, fixed);
        let next = b.ins().bor(varying, value);
        let j = b.ins().iadd_imm(ordinal, 1);
        let more = b.ins().icmp(I::UnsignedLessThan, j, selected);
        b.ins()
            .brif(more, body, &[next.into(), j.into()], done, &[]);
        b.switch_to_block(done);
    }
}

impl Input<'_> {
    pub(in crate::native_artifact::program::compact) fn emit_positions<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        arrays: &Arrays,
        collections: &Collections,
        iteration: u32,
        exit: Block,
    ) -> Result<Option<&'static str>, NativeCompileError> {
        let Some(t) = Transfer::derive(self, iteration) else {
            return Ok(None);
        };
        let Some((index, count, Some(start))) = collections.scan_cursor(b, iteration, true) else {
            return Ok(None);
        };
        let miss = b.create_block();
        b.append_block_param(miss, types::I64);
        let view = collections.view(b, t.collection);
        for v in [index, start, view[1], view[2], view[5]] {
            let empty = b.ins().icmp_imm(I::Equal, v, 0);
            guard(b, empty, miss, INVALID);
        }
        let ordered = collections.read_source_order(module, b, arrays)?;
        let automatic = b.ins().icmp_imm(I::Equal, ordered, 0);
        guard(b, automatic, miss, INVALID);
        let positions = t.positions(module, b, words, self.layout, count, miss)?;
        let selected = positions.len;
        let (input, output) = if t.fill.is_some() {
            (selected, count)
        } else {
            (count, selected)
        };
        let data = super::super::numeric_matrices::checked_row(
            b,
            words,
            self.layout,
            t.input,
            input,
            miss,
        )?;
        let ty = self.layout.ty(t.input.get()).element()?;
        let mut result = arrays.allocate(b, output, ty, t.fill == Some(0), miss)?;
        let zero = b.ins().iconst(types::I64, 0);
        let address = |b: &mut FunctionBuilder<'_>, ptr, i| {
            let offset = b.ins().ishl_imm(i, 3);
            b.ins().iadd(ptr, offset)
        };
        if let Some(bits) = t.fill.filter(|x| *x != 0) {
            let fill = b.ins().iconst(types::I64, bits as i64);
            let body = b.create_block();
            let done = b.create_block();
            let i = b.append_block_param(body, types::I64);
            b.ins().jump(body, &[zero.into()]);
            b.switch_to_block(body);
            let dst = address(b, result[0], i);
            b.ins().store(MemFlags::new(), fill, dst, 0);
            let next = b.ins().iadd_imm(i, 1);
            let more = b.ins().icmp(I::UnsignedLessThan, next, output);
            b.ins().brif(more, body, &[next.into()], done, &[]);
            b.switch_to_block(done);
        }
        let cursor = positions.start(b);
        let (pos, ordinal) = (cursor.pos, cursor.ordinal);
        let (src, dst) = if t.fill.is_some() {
            (ordinal, pos)
        } else {
            (pos, ordinal)
        };
        let src = address(b, data, src);
        let dst = address(b, result[0], dst);
        let cell = b.ins().load(types::I64, MemFlags::new(), src, 0);
        b.ins().store(MemFlags::new(), cell, dst, 0);
        cursor.finish(b);
        result[1] = output;
        result[4] = output;
        arrays.retain(b, result[5]);
        collections.commit_scan(b, iteration, t.collection, count, &result);
        b.ins().jump(exit, &[]);
        b.switch_to_block(miss);
        Ok(Some(if t.fill.is_some() {
            "expand-positions"
        } else {
            "compress-positions"
        }))
    }
}
