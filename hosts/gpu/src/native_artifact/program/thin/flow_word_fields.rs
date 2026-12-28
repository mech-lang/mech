//! Scalar replacement of short split projections. A typed comprehension
//! can vanish when it only keeps present values and every downstream use
//! is a count or a constant ordinal. Count all words, even beyond the
//! requested prefix. Reads still check bounds where they occur in Mech.
use super::{
    Action, End, Flow, Id, IntCC, Loop, NativeStructuralObservation as Obs, NativeStructuralStep as Field, P,
    Plan, Read, Result, Scalar, Source, Term, ValueData, types,
};
use crate::native_artifact::program::prepare::collection_reductions::after;
use cranelift_codegen::ir::{InstBuilder, StackSlot, StackSlotData, StackSlotKind};
use mech_engine::native_artifact::NativeProgramFacts;

#[derive(Clone, Copy)]
enum Op {
    Scan(Id, u64),
    UnsignedRow(u8),
    ScanLine(u32, Id, u64),
    CacheLine(u32, Id, u64),
    CopyLine(Id, Id),
    Count(Id, bool),
    LengthIs(Id, u32),
    At(u8),
    Compare(Id, u8, u8, bool),
    Number(Id, u8),
    Kept(Id, u8),
    Skip,
}

#[derive(Default)]
struct Projection {
    bytes: u16,
    numbers: u16,
    kept: u8,
    floating: bool,
    filter: Option<u32>,
    steps: Vec<(u32, Op)>,
}

fn ordinal(plan: &Plan, index: Id) -> Option<u8> {
    let literal = plan.constants().iter().find(|c| c.value() == index)?;
    let position = mech_core::selector::signed_positional_ordinal(literal.constant().data()).ok()?;
    (1..=16).contains(&position).then_some((position - 1) as u8)
}

impl Projection {
    fn collect(
        &mut self, facts: &NativeProgramFacts<'_>, parsed: Id, site: u32, kind: &super::S,
    ) -> Option<()> {
        let plan = facts.plan();
        // Parsing produces exactly one optional value per word. A count
        // before filtering therefore uses the raw word count.
        let mut source = None;
        for role in facts.read_roles(parsed).ok()? {
            match role {
                Read::CollectionSource(i) if source.is_none() => source = Some(i),
                Read::Action(at) if facts.strictly_dominates(site, *at).ok()? => {
                    let Action::LibraryCall { template, operands, output } =
                        plan.blocks()[*at as usize].action() else { return None };
                    if template.primitive() != P::SequenceLength || operands.as_ref() != [parsed] {
                        return None;
                    }
                    self.steps.push((*at, Op::Count(*output, false)));
                }
                _ => return None,
            }
        }
        let iteration = source?;
        let Loop::Collection(g) = &plan.iterations()[*iteration as usize] else { return None };
        let c = &plan.collections()[g.collection() as usize];
        let row = c.output();
        let [parsed_def] = facts.definition_sites(parsed.get()).ok()? else { return None };
        if parsed_def.site()? != site
            || !super::shapes::single_dynamic_row(facts, g.collection())
            || self.filter.is_some()
            || !matches!(g.source(), Source::Value(x) if *x == parsed)
            || c.generators() != [*iteration]
            || c.kind() != mech_engine::ComprehensionKind::Matrix
            || !super::wide::is_flat_word_matrix(
                plan.values()[row.get() as usize].definition().body(),
                kind,
            )
            || !matches!(plan.blocks()[g.body() as usize].action(), Action::CollectionElement { iteration: i } if i == iteration)
            || !matches!(after(plan, site)?, i if i == g.initialize()
                || (i == c.begin() && after(plan, i)? == g.initialize()))
        {
            return None;
        }
        let test = &plan.blocks()[after(plan, g.body())? as usize];
        let Action::Structural { source, path, observation: Obs::OptionPresent, output } = test.action()
        else {
            return None;
        };
        let Term::Scalar(End::Branch { condition, yes, no }) = test.terminator() else { return None };
        if Some(*source) != g.element() || !path.is_empty() || condition != *output || no != g.latch() {
            return None;
        }
        let payload = if matches!(plan.blocks()[yes as usize].action(), Action::Scalar(Scalar::None)) {
            after(plan, yes)?
        } else {
            yes
        };
        let Action::Structural { source: option, path, observation, output } =
            plan.blocks()[payload as usize].action()
        else {
            return None;
        };
        if !matches!(observation, Obs::CanonicalValue)
            && !(kind == &super::U64 && matches!(observation, Obs::U64))
        {
            return None;
        }
        if option != source
            || !matches!(path.as_ref(), [Field::OptionPayload {}])
            || after(plan, payload)? != c.push()
            || after(plan, c.push())? != g.latch()
            || !matches!(plan.blocks()[c.push() as usize].action(),Action::CollectionPush{collection,value}
                if *collection==g.collection() && value==output)
        {
            return None;
        }
        self.filter = Some(*iteration);
        for i in [site, c.begin(), c.finish(), g.initialize()] {
            self.steps.push((i, Op::Skip));
        }
        for &read in facts.read_roles(row).ok()? {
            let Read::Action(at) = read else { return None };
            if !facts.strictly_dominates(c.finish(), at).ok()? {
                return None;
            }
            let (out, index) = match plan.blocks()[at as usize].action() {
                Action::Structural { source, path, observation, output }
                    if *source == row && path.is_empty() =>
                {
                    match observation {
                        Obs::SequenceLength { length } => {
                            self.steps.push((at, Op::LengthIs(*output, *length)));
                            continue;
                        }
                        Obs::SequenceElement { ordinal } if *ordinal < 16 => (*output, *ordinal as u8),
                        _ => return None,
                    }
                }
                Action::LibraryCall { template, operands, output } => {
                    match (template.primitive(), operands.as_ref()) {
                        (P::SequenceLength, [arg]) if *arg == row => {
                            self.steps.push((at, Op::Count(*output, true)));
                            continue;
                        }
                        (P::MatrixScalarAccess, [arg, index]) if *arg == row => {
                            (*output, ordinal(plan, *index)?)
                        }
                        _ => return None,
                    }
                }
                _ => return None,
            };
            self.kept = self.kept.max(index + 1);
            self.steps.push((at, Op::Kept(out, index)));
        }
        Some(())
    }

    // A split directly on a generator's line can scan the fields while
    // finding the line boundary. This is a pure projection. An unused
    // line cannot trigger a bounds or conversion failure during the scan.
    fn line(facts: &NativeProgramFacts<'_>, input: Id, at: u32) -> Option<(u32, u32)> {
        let plan = facts.plan();
        let [def] = facts.definition_sites(input.get()).ok()? else { return None };
        let site = def.site()?;
        let Action::CollectionElement { iteration } = plan.blocks()[site as usize].action() else {
            return None;
        };
        let Loop::Collection(g) = &plan.iterations()[*iteration as usize] else { return None };
        let Source::Value(row) = g.source() else { return None };
        let [source] = facts.definition_sites(row.get()).ok()? else { return None };
        if !matches!(plan.blocks()[source.site()? as usize].action(), Action::LibraryCall{template,..} if template.primitive()==P::TextLines)
            || plan.blocks()[at as usize].iteration() != Some(*iteration)
            || g.element() != Some(input)
            || site != g.body()
        {
            return None;
        }
        Some((site, *iteration))
    }

    // A fixed row of scalar strings needs no joined string buffer or
    // optional matrix when its only consumer filters successful parses.
    // Each operand remains a single field, even when it contains spaces.
    fn unsigned_row(facts: &NativeProgramFacts<'_>, row: Id, at: u32) -> Option<Self> {
        let [def] = facts.definition_sites(row.get()).ok()? else { return None };
        let [Read::Action(site)] = facts.read_roles(row).ok()? else { return None };
        if def.site()? != at || after(facts.plan(), at)? != *site { return None; }
        let Action::LibraryCall { template, operands, output } =
            facts.plan().blocks()[*site as usize].action() else { return None };
        if template.primitive() != P::OptionalU64Conversion || operands.as_ref() != [row] {
            return None;
        }
        let mut projection = Self::default();
        projection.collect(facts, *output, *site, &super::U64)?;
        projection.steps.push((at, Op::UnsignedRow(projection.kept)));
        Some(projection)
    }

    fn derive(facts: &NativeProgramFacts<'_>, row: Id) -> Option<Self> {
        let plan = facts.plan();
        let [_] = facts.definition_sites(row.get()).ok()? else { return None };
        let mut projection = Self::default();
        for &read in facts.read_roles(row).ok()? {
            let Read::Action(site) = read else { return None };
            let Action::LibraryCall { template, operands, output } = plan.blocks()[site as usize].action()
            else {
                return None;
            };
            match (template.primitive(), operands.as_ref()) {
                (P::SequenceLength, [input]) if *input == row => {
                    projection.steps.push((site, Op::Count(*output, false)))
                }
                (op @ (P::OptionalI64Conversion | P::OptionalF64Conversion), [input]) if *input == row => {
                    projection.floating = op == P::OptionalF64Conversion;
                    let kind = if projection.floating { &super::F64 } else { &super::I64 };
                    projection.collect(facts, *output, site, kind)?
                }
                (P::MatrixScalarAccess, [input, index]) if *input == row => {
                    let pos = ordinal(plan, *index)?;
                    let [_] = facts.definition_sites(output.get()).ok()? else { return None };
                    let [Read::Action(user)] = facts.read_roles(*output).ok()? else { return None };
                    let Action::LibraryCall { template, operands, output: result } =
                        plan.blocks()[*user as usize].action()
                    else {
                        return None;
                    };
                    let op = match (template.primitive(), operands.as_ref()) {
                        (P::OptionalI64Conversion, [input]) if input == output => {
                            projection.numbers |= 1 << pos;
                            Op::Number(*result, pos)
                        }
                        (op @ (P::StringEqual | P::StringNotEqual), [a, b]) => {
                            let other = if a == output {
                                *b
                            } else if b == output {
                                *a
                            } else {
                                return None;
                            };
                            let literal = plan.constants().iter().find(|c| c.value() == other)?;
                            let ValueData::String(text) = literal.constant().data() else { return None };
                            let &[byte] = text.as_bytes() else { return None };
                            projection.bytes |= 1 << pos;
                            Op::Compare(*result, pos, byte, op == P::StringNotEqual)
                        }
                        _ => return None,
                    };
                    projection.steps.extend([(site, Op::At(pos)), (*user, op)]);
                }
                _ => return None,
            }
        }
        (projection.numbers & projection.bytes == 0
            && (!projection.floating || projection.numbers == 0)
            && (projection.numbers != 0 || projection.filter.is_some()))
        .then_some(projection)
    }
}

pub(super) struct Projections {
    steps: Vec<Option<(StackSlot, u8, Op)>>,
    skipped: Vec<bool>,
}

impl Projections {
    pub(super) fn reserve(flow: &mut Flow<'_, '_, '_>, budget: u64) -> Self {
        let plan = flow.plan;
        let mut result =
            Self { steps: vec![None; plan.blocks().len()], skipped: vec![false; plan.iterations().len()] };
        let mut remaining = (budget / 16).min(1024);
        for (at, block) in plan.blocks().iter().enumerate() {
            let Action::LibraryCall { template, operands, output } = block.action() else { continue };
            let (fields, width, bytes) = if matches!(template.primitive(), P::MatrixHorizontal(_))
                && (1..=16).contains(&operands.len())
                && super::lines(flow.schema(*output).body())
                && operands.iter().all(|id| flow.schema(*id).body() == &super::S::String)
            {
                let Some(fields) = Projection::unsigned_row(flow.facts, *output, at as u32)
                else { continue };
                let words = 3 + u64::from(fields.kept) + 3 * operands.len() as u64;
                (fields, 0, words * 8)
            } else if template.primitive() == P::TextSplit {
                let Some(view) = flow.word_views.view(*output) else { continue };
                let &[input] = operands.as_ref() else { continue };
                if view.producer != *output
                    || !(view.separator == 256 && input == view.input
                        || view.separator < 128 && flow.word_views.replaces(input))
                {
                    continue;
                }
                let Some(mut fields) = Projection::derive(flow.facts, *output) else { continue };
                let width = (16 - (fields.bytes | fields.numbers).leading_zeros()) as u8;
                let bytes = (3 + u64::from(width) + u64::from(fields.kept)) * 8;
                // 0 encodes whitespace only. The other codes are ASCII + 1.
                let delimiter = if view.separator == 256 { 0 } else { view.separator + 1 };
                let spec = u64::from(fields.bytes)
                    | (u64::from(fields.numbers) << 16)
                    | (u64::from(fields.kept) << 32)
                    | (u64::from(fields.filter.is_some()) << 40)
                    | (u64::from(fields.floating) << 41)
                    | (delimiter << 42);
                if let Some((site, i)) = Projection::line(flow.facts, view.input, at as u32)
                    && result.steps[site as usize].is_none()
                {
                    fields.steps.push((site, Op::ScanLine(i, view.input, spec)));
                    fields.steps.push((at as u32, Op::Skip));
                } else {
                    fields.steps.push((at as u32, Op::Scan(view.input, spec)));
                }
                (fields, width, bytes)
            } else {
                continue;
            };
            if bytes > remaining { continue; }
            if fields.steps.iter().any(|(site, _)| result.steps[*site as usize].is_some()) {
                continue;
            }
            remaining -= bytes;
            let slot = flow.body.b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                bytes as u32,
                3,
            ));
            if let Some(i) = fields.filter {
                result.skipped[i as usize] = true;
            }
            for (site, op) in fields.steps {
                result.steps[site as usize] = Some((slot, width, op));
            }
        }
        result
    }

    // The word view already owns a bounded stack slot. Fuse the
    // immediate split with the line cursor while preserving every
    // original bounds check at the point of use.
    pub(super) fn fuse_split_lines(&mut self, flow: &Flow<'_, '_, '_>) {
        for (at, block) in flow.plan.blocks().iter().enumerate() {
            if self.steps[at].is_some() { continue; }
            let Action::LibraryCall { template, operands, output } = block.action() else { continue };
            if template.primitive() != P::TextSplit { continue; }
            let Some(view) = flow.word_views.view(*output) else { continue };
            if view.producer != *output || operands.as_ref() != [view.input] || view.separator != 256 {
                continue;
            }
            let Some((slot, count)) = flow.word_views.split_storage(*output) else { continue };
            let Some((site, i)) = Projection::line(flow.facts, view.input, at as u32) else { continue };
            if self.steps[site as usize].is_some() || after(flow.plan, site) != Some(at as u32) { continue; }
            self.steps[site as usize] = Some((slot, 0, Op::CacheLine(i, view.input, u64::from(count))));
            self.steps[at] = Some((slot, 0, Op::CopyLine(view.input, *output)));
        }
    }

    pub(super) fn omits(&self, site: usize) -> bool {
        matches!(self.steps[site], Some((_, _, Op::Skip | Op::UnsignedRow(_))))
    }

    pub(super) fn skipped(&self, i: u32) -> bool {
        self.skipped[i as usize]
    }

    pub(super) fn emit(&self, flow: &mut Flow<'_, '_, '_>, site: usize) -> Result<bool> {
        let Some((slot, width, op)) = self.steps[site] else { return Ok(false) };
        let load = |flow: &mut Flow<'_, '_, '_>, i: u8| {
            flow.body.b.ins().stack_load(types::I64, slot, i32::from(i) * 8)
        };
        let check = |flow: &mut Flow<'_, '_, '_>, i: u8, pos: u8| {
            let n = load(flow, i);
            let bad = flow.body.b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, n, i64::from(pos));
            flow.body.reject(bad, flow.body.failure);
        };
        match op {
            Op::UnsignedRow(kept) => {
                let Action::LibraryCall { operands, .. } = flow.plan.blocks()[site].action()
                else { unreachable!("proved scalar text row") };
                let mut offset = (3 + i32::from(kept)) * 8;
                for &operand in operands.iter() {
                    let [owner, start, length] = flow.get(operand)[..] else {
                        return Err(super::backend("expected a scalar text span"));
                    };
                    for word in [owner, start, length] {
                        flow.body.b.ins().stack_store(word, slot, offset);
                        offset += 8;
                    }
                }
                let count = flow.iconst(operands.len() as u64);
                let kept = flow.iconst(u64::from(kept));
                let ptr = flow.body.b.ins().stack_addr(types::I64, slot, 0);
                let status = flow.call("mech_thin_project_unsigned_row", &[count, kept, ptr])?;
                flow.check_status(status);
            }
            Op::CopyLine(input, output) => flow.copy(input, output)?,
            Op::ScanLine(i, line, spec) | Op::CacheLine(i, line, spec) => {
                let frame = flow.iterations[i as usize];
                let owner = flow.body.b.use_var(frame.owner);
                let start = flow.body.b.use_var(frame.first);
                let cursor = flow.body.b.use_var(frame.cursor);
                let end = flow.body.b.use_var(frame.limit);
                let spec = flow.iconst(spec);
                let fields = flow.body.b.ins().stack_addr(types::I64, slot, 0);
                let next = flow.call(
                    if matches!(op, Op::CacheLine(..)) { "mech_thin_cache_line_words" }
                    else { "mech_thin_project_line" },
                    &[owner, start, cursor, end, spec, fields, flow.scratch],
                )?;
                let failed = flow.body.b.ins().icmp_imm(IntCC::Equal, next, 0);
                flow.body.reject(failed, flow.body.failure);
                flow.body.b.def_var(frame.next, next);
                let len = flow.body.b.ins().load(types::I64, super::MemFlags::trusted(), flow.scratch, 0);
                flow.write(line, &[owner, cursor, len])?;
            }
            Op::Scan(text, spec) => {
                let mut args = flow.get(text);
                args.push(flow.iconst(spec));
                args.push(flow.body.b.ins().stack_addr(types::I64, slot, 0));
                let status = flow.call("mech_thin_project_words", &args)?;
                flow.check_status(status);
            }
            Op::At(pos) => check(flow, 0, pos),
            Op::Count(id, kept) => {
                let n = load(flow, u8::from(kept));
                flow.write(id, &[n])?;
            }
            Op::LengthIs(id, len) => {
                let n = load(flow, 1);
                let flag = flow.body.b.ins().icmp_imm(IntCC::Equal, n, i64::from(len));
                let bit = flow.body.b.ins().uextend(types::I64, flag);
                flow.write(id, &[bit])?;
            }
            Op::Kept(id, pos) => {
                check(flow, 1, pos);
                let x = load(flow, 3 + width + pos);
                flow.write(id, &[x])?;
            }
            Op::Compare(id, pos, byte, invert) => {
                let value = load(flow, 3 + pos);
                let cc = if invert { IntCC::NotEqual } else { IntCC::Equal };
                let cmp = flow.body.b.ins().icmp_imm(cc, value, i64::from(byte));
                let bit = flow.body.b.ins().uextend(types::I64, cmp);
                flow.write(id, &[bit])?;
            }
            Op::Number(id, pos) => {
                let mask = load(flow, 2);
                let flag = flow.body.b.ins().ushr_imm(mask, i64::from(pos));
                let present = flow.body.b.ins().band_imm(flag, 1);
                let x = load(flow, 3 + pos);
                flow.write(id, &[present, x])?;
            }
            Op::Skip => {}
        }
        Ok(true)
    }
}
