//! Borrow word spans when an immediate split only sees a literal delimiter
//! replaced by whitespace and the source text survives the generator.
use super::{Action, Id, Loop, P, Plan, Read, Scalar, Scope, Source, ValueData};
use crate::native_artifact::program::prepare::collection_reductions::after;
use mech_engine::native_artifact::NativeProgramFacts;

#[derive(Clone, Copy)]
pub(super) struct Split {
    pub(super) input: Id,
    pub(super) separator: u8,
}

pub(super) struct Splits {
    generators: Vec<Option<Split>>,
    skipped: Vec<bool>,
}

impl Splits {
    pub(super) fn derive(facts: &NativeProgramFacts<'_>) -> Self {
        let plan = facts.plan();
        let mut generators = vec![None; plan.iterations().len()];
        let mut skipped = vec![false; plan.values().len()];
        let literal = |id| {
            plan.constants()
                .iter()
                .find(|constant| constant.value() == id)
        };
        for (site, block) in plan.blocks().iter().enumerate() {
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                continue;
            };
            let &[normalized] = operands.as_ref() else {
                continue;
            };
            if template.primitive() != P::TextSplit {
                continue;
            }
            let Ok([Read::CollectionSource(iteration)]) = facts.read_roles(*output) else {
                continue;
            };
            let Loop::Collection(generator) = &plan.iterations()[*iteration as usize] else {
                continue;
            };
            let Ok([replace_at]) = facts.definition_sites(normalized.get()) else {
                continue;
            };
            let Some(replace_at) = replace_at.site() else {
                continue;
            };
            let Action::LibraryCall {
                template, operands, ..
            } = plan.blocks()[replace_at as usize].action()
            else {
                continue;
            };
            let &[input, from, to] = operands.as_ref() else {
                continue;
            };
            if template.primitive() != P::TextReplace
                || !matches!(facts.read_roles(normalized), Ok([Read::Action(consumer)]) if *consumer as usize == site)
                || after(plan, replace_at) != Some(site as u32)
                || after(plan, site as u32) != Some(generator.initialize())
                || !stable_owner(facts, input, 0)
            {
                continue;
            }
            let (Some(from), Some(to)) = (literal(from), literal(to)) else {
                continue;
            };
            let (ValueData::String(from), ValueData::String(to)) =
                (from.constant().data(), to.constant().data())
            else {
                continue;
            };
            let &[separator] = from.as_bytes() else {
                continue;
            };
            if !separator.is_ascii() || to.as_ref() != " " {
                continue;
            }
            generators[*iteration as usize] = Some(Split { input, separator });
            skipped[normalized.get() as usize] = true;
            skipped[output.get() as usize] = true;
        }
        Self {
            generators,
            skipped,
        }
    }

    pub(super) fn generator(&self, iteration: u32) -> Option<Split> {
        self.generators[iteration as usize]
    }

    pub(super) fn elides(&self, output: Id) -> bool {
        self.skipped[output.get() as usize]
    }
}

fn stable_owner(facts: &NativeProgramFacts<'_>, value: Id, depth: u8) -> bool {
    if depth >= 16 {
        return false;
    }
    let plan = facts.plan();
    if matches!(
        plan.value_scopes()[value.get() as usize],
        Scope::Immutable { iteration: None }
    ) {
        return true;
    }
    let Ok([definition]) = facts.definition_sites(value.get()) else {
        return false;
    };
    let Some(site) = definition.site() else {
        return false;
    };
    let source = match plan.blocks()[site as usize].action() {
        Action::Structural { source, .. } | Action::Scalar(Scalar::Copy { source, .. }) => *source,
        Action::CollectionElement { iteration } => {
            let Loop::Collection(generator) = &plan.iterations()[*iteration as usize] else {
                return false;
            };
            let Source::Value(source) = generator.source() else {
                return false;
            };
            *source
        }
        _ => return false,
    };
    stable_owner(facts, source, depth + 1)
}

/// Projecting individual words does not require normalized, owned text.
#[derive(Clone, Copy)]
pub(super) struct WordView {
    producer: Id,
    pub(super) input: Id,
    pub(super) separator: u64,
    only_last: bool,
}

#[derive(Clone, Copy)]
struct LineCell {
    producer: Id,
    position: u8,
}

pub(super) struct Views {
    views: Vec<Option<WordView>>,
    replaced: Vec<bool>,
    counts: Vec<u8>,
    slots: Vec<Option<cranelift_codegen::ir::StackSlot>>,
    line_producers: Vec<Option<Id>>,
    line_totals: Vec<bool>,
    line_counts: Vec<Option<cranelift_frontend::Variable>>,
    line_cells: Vec<Option<LineCell>>,
    checked_line_cells: Vec<bool>,
    unused_line_spans: Vec<bool>,
    line_words: Vec<u8>,
    line_numbers: Vec<u8>,
}

impl Views {
    pub(super) fn derive(facts: &NativeProgramFacts<'_>) -> Self {
        let plan = facts.plan();
        let mut views = vec![None; plan.values().len()];
        let mut replaced = vec![false; plan.values().len()];
        let mut counts = vec![0; plan.values().len()];
        let mut line_producers = vec![None; plan.values().len()];
        let mut line_totals = vec![false; plan.values().len()];
        for (site, block) in plan.blocks().iter().enumerate() {
            let Action::LibraryCall { template, operands, output } = block.action()
            else { continue };
            let &[source] = operands.as_ref() else { continue };
            if template.primitive() == P::TextLines {
                let Some((consumers, count, total, _)) = projected_cells(facts, *output, true) else { continue };
                if count == 0 { continue; }
                counts[output.get() as usize] = count;
                line_totals[output.get() as usize] = total;
                for row in consumers {
                    line_producers[row as usize] = Some(*output);
                }
                continue;
            }
            if template.primitive() != P::TextSplit {
                continue;
            }
            let Some((consumers, count, _, only_last)) = projected_cells(facts, *output, false) else { continue };
            counts[output.get() as usize] = count;
            let mut view = WordView { producer: *output, input: source, separator: 256, only_last };
            if let Some((input, separator)) = replaced_separator(facts, source, site as u32) {
                view = WordView { input, separator: u64::from(separator), ..view };
                replaced[source.get() as usize] = true;
            }
            for row in consumers {
                views[row as usize] = Some(view);
            }
        }
        Self {
            views, replaced, counts, slots: vec![None; plan.values().len()], line_producers,
            line_totals, line_counts: vec![None; plan.values().len()],
            line_cells: vec![None; plan.values().len()],
            checked_line_cells: vec![false; plan.values().len()],
            unused_line_spans: vec![false; plan.values().len()],
            line_words: vec![0; plan.values().len()],
            line_numbers: vec![0; plan.values().len()],
        }
    }

    /// A fixed projected line can supply its last word or parsed number
    /// during the same scan. Missing words and bad decimals stay deferred
    /// until their original consumers run.
    pub(super) fn derive_line_suffixes(&mut self, facts: &NativeProgramFacts<'_>, decimals: &super::decimal_text::TextOps) {
        let plan = facts.plan();
        for (site, block) in plan.blocks().iter().enumerate() {
            if let Action::LibraryCall { template, operands, output } = block.action()
                && template.primitive() == P::MatrixScalarAccess
                && let &[row, position] = operands.as_ref()
                && let Some(producer) = self.line_producers[row.get() as usize]
                && let Some(position) = constant_position(plan, position)
            {
                let index = output.get() as usize;
                self.line_cells[index] = Some(LineCell { producer, position });
                if matches!(facts.definition_sites(output.get()), Ok([_])) {
                    self.checked_line_cells[index] = line_exists(facts, site as u32, producer, position);
                    self.unused_line_spans[index] = self.all_reads_use_line_suffix(facts, *output);
                }
            }
        }
        for block in plan.blocks() {
            let Action::LibraryCall { template, operands, output } = block.action() else { continue };
            let word = match (template.primitive(), operands.as_ref()) {
                (P::MatrixScalarAccess, &[row, ordinal]) if is_last_word(plan, ordinal) => self.view(row),
                (P::NumberParseU64, &[_]) => decimals.word_suffix(*output),
                _ => None,
            };
            let Some(cell) = word.and_then(|word| self.line_cell(word)) else { continue };
            let index = cell.producer.get() as usize;
            let bit = 1 << (cell.position - 1);
            self.line_words[index] |= bit;
            if template.primitive() == P::NumberParseU64 {
                self.line_numbers[index] |= bit;
            }
        }
    }

    // A cached last-word projection still needs the original owner, but
    // reads its bounds from the suffix slot. Any whole-line or other word
    // use keeps the original line bounds available.
    fn all_reads_use_line_suffix(&self, facts: &NativeProgramFacts<'_>, line: Id) -> bool {
        let Ok(reads) = facts.read_roles(line) else { return false };
        !reads.is_empty() && reads.iter().all(|read| {
            let Read::Action(site) = *read else { return false };
            let Action::LibraryCall { template, operands, output } =
                facts.plan().blocks()[site as usize].action() else { return false };
            template.primitive() == P::TextSplit
                && operands.as_ref() == [line]
                && self.view(*output).is_some_and(|view| {
                    view.producer == *output && view.input == line
                        && view.separator == 256 && view.only_last
                })
        })
    }

    fn line_cell(&self, word: WordView) -> Option<LineCell> {
        if word.separator != 256 {
            return None;
        }
        self.line_cells[word.input.get() as usize]
    }

    /// Pull a cached projection into the activation read when only pure
    /// string aliases intervene. A second incoming path keeps its own read.
    pub(super) fn initial_stdin_lines(
        &self,
        facts: &NativeProgramFacts<'_>,
        activation: u32,
        input: Id,
    ) -> Option<Id> {
        let plan = facts.plan();
        let mut site = activation;
        for _ in 0..plan.blocks().len() {
            if plan.blocks()[site as usize].iteration().is_some() {
                return None;
            }
            match plan.blocks()[site as usize].action() {
                Action::LibraryCall { template, operands, output }
                    if template.primitive() == P::TextLines => {
                    let &[source] = operands.as_ref() else { return None };
                    let index = output.get() as usize;
                    return (self.line_counts[index].is_some()
                        && super::carriers::uncopy(facts, source) == Some(input))
                        .then_some(*output);
                }
                Action::Scalar(Scalar::None) => {}
                Action::Scalar(Scalar::Copy { source, output })
                    if [source, output].into_iter().all(|id| {
                        plan.values()[id.get() as usize].definition().body() == &super::S::String
                    }) => {}
                _ => return None,
            }
            let super::Term::Scalar(super::End::Jump(next)) = plan.blocks()[site as usize].terminator()
            else { return None };
            if facts.predecessors(next).ok()? != [site] {
                return None;
            }
            site = next;
        }
        None
    }

    pub(super) fn can_borrow_ascii(&self) -> bool {
        self.line_words.iter().any(|&mask| mask != 0)
    }

    fn line_stride(&self, producer: usize) -> i32 {
        if self.line_words[producer] == 0 { 16 } else { 48 }
    }

    pub(super) fn view(&self, row: Id) -> Option<WordView> {
        self.views[row.get() as usize]
    }

    pub(super) fn replaces(&self, text: Id) -> bool {
        self.replaced[text.get() as usize]
    }
}

/// A cached line needs no repeated position check after a successful
/// equality comparison of the same row count in this evaluation.
fn line_exists(facts: &NativeProgramFacts<'_>, mut site: u32, producer: Id, position: u8) -> bool {
    let plan = facts.plan();
    if plan.blocks()[site as usize].iteration().is_some()
        || plan.value_scopes()[producer.get() as usize] != (Scope::Immutable { iteration: None })
    {
        return false;
    }
    for _ in 0..32 {
        let Ok([parent]) = facts.predecessors(site) else { return false };
        let block = &plan.blocks()[*parent as usize];
        if block.iteration().is_some() {
            return false;
        }
        let conditions = match block.terminator() {
            super::Term::Scalar(super::End::Branch { condition, .. }) => [Some(condition), None],
            super::Term::Scalar(super::End::LiteralBranch { left, right, .. }) => [Some(left), Some(right)],
            super::Term::Scalar(super::End::Jump(_)) => [None, None],
            _ => return false,
        };
        for condition in conditions.into_iter().flatten() {
            if let Some((_, successful)) = facts.boolean_branch_edges(*parent, condition)
                && successful == site
                && let Some((row, count)) = super::assertion_bounds::row_extent(facts, condition)
                && row == producer
                && count >= usize::from(position)
            {
                return true;
            }
        }
        site = *parent;
    }
    false
}

fn positional_literal(plan: &Plan, id: Id) -> Option<i64> {
    let entry = plan.constants().iter().find(|entry| entry.value() == id)?;
    mech_core::selector::signed_positional_ordinal(entry.constant().data()).ok()
}

fn is_last_word(plan: &Plan, index: Id) -> bool {
    positional_literal(plan, index) == Some(-1)
}

fn constant_position(plan: &Plan, id: Id) -> Option<u8> {
    let index = positional_literal(plan, id)?;
    u8::try_from(index).ok().filter(|n| (1..=8).contains(n))
}

fn projected_cells(
    facts: &NativeProgramFacts<'_>, row: Id, lines: bool,
) -> Option<(Vec<u32>, u8, bool, bool)> {
    let mut pending = vec![row];
    let mut aliases = std::collections::BTreeSet::new();
    let plan = facts.plan();
    let mut projected = false;
    let mut count = Some(0u8);
    let mut total = false;
    let mut only_last = true;
    while let Some(row) = pending.pop() {
        if !aliases.insert(row.get()) {
            continue;
        }
        let [_] = facts.definition_sites(row.get()).ok()? else { return None };
        for &read in facts.read_roles(row).ok()? {
            let Read::Action(site) = read else { return None };
            match plan.blocks()[site as usize].action() {
                Action::Scalar(Scalar::Copy { source, output }) if *source == row => {
                    pending.push(*output);
                }
                Action::LibraryCall { template, operands, .. }
                    if matches!((template.primitive(), operands.as_ref()),
                        (P::MatrixScalarAccess, [source, _]) if *source == row)
                        && template.output().body() == &super::S::String =>
                {
                    projected = true;
                    only_last &= is_last_word(plan, operands[1]);
                    count = count.zip(constant_position(plan, operands[1])).map(|(a, b)| a.max(b));
                }
                Action::LibraryCall { template, operands, .. }
                    if lines && template.primitive() == P::SequenceLength && operands.as_ref() == [row] =>
                {
                    total = true;
                }
                _ => return None,
            }
        }
    }
    projected.then(|| (aliases.into_iter().collect(), count.unwrap_or(0), total, only_last))
}

fn replaced_separator(facts: &NativeProgramFacts<'_>, source: Id, reader: u32) -> Option<(Id, u8)> {
    if facts.read_roles(source).ok()? != [Read::Action(reader)] {
        return None;
    }
    let [definition] = facts.definition_sites(source.get()).ok()? else { return None };
    let plan = facts.plan();
    let Action::LibraryCall { template, operands, .. } =
        plan.blocks()[definition.site()? as usize].action()
    else { return None };
    let &[input, from, to] = operands.as_ref() else { return None };
    if template.primitive() != P::TextReplace {
        return None;
    }
    let constant = |id| -> Option<&str> {
        let value = plan.constants().iter().find(|entry| entry.value() == id)?;
        let ValueData::String(text) = value.constant().data() else { return None };
        Some(text)
    };
    let &[separator] = constant(from)?.as_bytes() else { return None };
    (separator.is_ascii() && constant(to)? == " ").then_some((input, separator))
}

impl super::Flow<'_, '_, '_> {
    pub(super) fn reserve_word_caches(&mut self, max_stack_bytes: u64) {
        use cranelift_codegen::ir::{StackSlotData, StackSlotKind, types};

        // Keep local projections within a small fraction of the admitted stack.
        let mut remaining = (max_stack_bytes / 8).min(1024);
        for (index, count) in self.word_views.counts.iter().copied().enumerate() {
            let bytes = u64::from(count) * self.word_views.line_stride(index) as u64;
            if bytes != 0 && bytes <= remaining {
                self.word_views.slots[index] = Some(self.body.b.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot, bytes as u32, 3,
                )));
                if self.word_views.line_producers[index].is_some() {
                    self.word_views.line_counts[index] = Some(self.body.b.declare_var(types::I64));
                }
                remaining -= bytes;
            }
        }
    }

    fn projected_line_arguments(
        &mut self, output: Id,
    ) -> Option<([super::Value; 3], cranelift_frontend::Variable)> {
        use cranelift_codegen::ir::{InstBuilder, types};
        let i = output.get() as usize;
        let slot = self.word_views.slots[i]?;
        let count = self.word_views.line_counts[i]?;
        let storage = self.body.b.ins().stack_addr(types::I64, slot, 0);
        let limit = self.iconst(u64::from(self.word_views.counts[i]));
        let flags = self.iconst(u64::from(self.word_views.line_totals[i])
            | (u64::from(self.word_views.line_words[i]) << 8)
            | (u64::from(self.word_views.line_numbers[i]) << 16));
        Some(([limit, flags, storage], count))
    }

    fn publish_line_count(&mut self, variable: cranelift_frontend::Variable, count: super::Value) {
        use cranelift_codegen::ir::{InstBuilder, condcodes::IntCC};
        let bad = self.body.b.ins().icmp_imm(IntCC::Equal, count, -1);
        self.body.reject(bad, self.body.failure);
        self.body.b.def_var(variable, count);
    }

    pub(super) fn cache_lines(&mut self, output: Id, source: Id) -> super::Result<()> {
        if self.cached_stdin_lines != Some(output)
            && let Some((projection, count)) = self.projected_line_arguments(output)
        {
            let mut args = self.get(source);
            args.extend(projection);
            let length = self.call("mech_thin_cache_lines", &args)?;
            self.publish_line_count(count, length);
        }
        Ok(())
    }

    pub(super) fn capture_cached_stdin_lines(&mut self, output: Id) -> super::Result<[super::Value; 3]> {
        use cranelift_codegen::ir::{InstBuilder, MemFlags, types};
        let ([limit, flags, storage], count) = self.projected_line_arguments(output)
            .ok_or_else(|| super::backend("thin stdin cache lacks projected storage"))?;
        let lines = self.call("mech_thin_cache_stdin_lines", &[limit, flags, storage, self.scratch])?;
        self.publish_line_count(count, lines);
        self.body.value_slots += 1;
        let owner = self.body.b.ins().load(types::I64, MemFlags::trusted(), self.scratch, 0);
        let length = self.body.b.ins().load(types::I64, MemFlags::trusted(), self.scratch, 8);
        Ok([owner, self.iconst(0), length])
    }

    pub(super) fn cached_line_count(&mut self, row: Id) -> Option<super::Value> {
        let producer = self.word_views.line_producers[row.get() as usize]?;
        let variable = self.word_views.line_counts[producer.get() as usize]?;
        Some(self.body.b.use_var(variable))
    }

    pub(super) fn cached_line(&mut self, row: Id, index: Id, output: Id) -> super::Result<bool> {
        use cranelift_codegen::ir::{InstBuilder, MemFlags, condcodes::IntCC, types};

        let Some(producer) = self.word_views.line_producers[row.get() as usize] else { return Ok(false) };
        let Some(slot) = self.word_views.slots[producer.get() as usize] else { return Ok(false) };
        let Some(position) = constant_position(self.plan, index) else { return Ok(false) };
        if !self.word_views.checked_line_cells[output.get() as usize] {
            let count = self.cached_line_count(row).ok_or_else(|| super::backend("thin line cache lacks a count"))?;
            let not_cached = self.body.b.ins().icmp_imm(IntCC::UnsignedLessThan, count, i64::from(position));
            self.body.reject(not_cached, self.body.failure);
        }
        let owner = self.get(row)[0];
        let bit = 1 << (position - 1);
        if self.word_views.unused_line_spans[output.get() as usize]
            && self.word_views.line_words[producer.get() as usize] & bit != 0
        {
            let zero = self.iconst(0);
            self.write(output, &[owner, zero, zero])?;
            return Ok(true);
        }
        let offset = i32::from(position - 1) * self.word_views.line_stride(producer.get() as usize);
        let address = self.body.b.ins().stack_addr(types::I64, slot, 0);
        // The count check admits this initialized slot. Nontrapping loads
        // can disappear when the word or number cache supplies every use.
        let flags = MemFlags::trusted();
        let start = self.body.b.ins().load(types::I64, flags, address, offset);
        let length = self.body.b.ins().load(types::I64, flags, address, offset + 8);
        self.write(output, &[owner, start, length])?;
        Ok(true)
    }

    fn cached_suffix_slot(
        &self, word: WordView, number: bool,
    ) -> Option<(cranelift_codegen::ir::StackSlot, i32)> {
        let cell = self.word_views.line_cell(word)?;
        let index = cell.producer.get() as usize;
        let mask = if number { self.word_views.line_numbers[index] } else { self.word_views.line_words[index] };
        let bit = 1 << (cell.position - 1);
        if mask & bit == 0 {
            return None;
        }
        let slot = self.word_views.slots[index]?;
        let offset = i32::from(cell.position - 1) * self.word_views.line_stride(index);
        Some((slot, offset))
    }

    pub(super) fn cached_line_number(&mut self, word: WordView) -> Option<[super::Value; 2]> {
        use cranelift_codegen::ir::{InstBuilder, types};
        let (slot, offset) = self.cached_suffix_slot(word, true)?;
        let present = self.body.b.ins().stack_load(types::I64, slot, offset + 40);
        let value = self.body.b.ins().stack_load(types::I64, slot, offset + 32);
        Some([present, value])
    }

    pub(super) fn cached_line_word(&mut self, row: Id, index: Id, output: Id) -> super::Result<bool> {
        use cranelift_codegen::ir::{InstBuilder, condcodes::IntCC, types};
        if !is_last_word(self.plan, index) {
            return Ok(false);
        }
        let Some(word) = self.word_views.view(row) else { return Ok(false) };
        let Some((slot, offset)) = self.cached_suffix_slot(word, false) else { return Ok(false) };
        let start = self.body.b.ins().stack_load(types::I64, slot, offset + 16);
        let tagged_length = self.body.b.ins().stack_load(types::I64, slot, offset + 24);
        let missing = self.body.b.ins().icmp_imm(IntCC::Equal, tagged_length, 0);
        self.body.reject(missing, self.body.failure);
        let owner = self.get(row)[0];
        let ascii = self.body.b.ins().icmp_imm(IntCC::SignedLessThan, tagged_length, 0);
        let tag = self.iconst(super::strings::ASCII_SPAN_OWNER);
        let owner = self.body.b.ins().select(ascii, tag, owner);
        let length = self.body.b.ins().band_imm(tagged_length, i64::MAX);
        self.write(output, &[owner, start, length])?;
        Ok(true)
    }

    pub(super) fn cache_words(&mut self, view: WordView) -> super::Result<()> {
        use cranelift_codegen::ir::{InstBuilder, types};

        let i = view.producer.get() as usize;
        if let Some(slot) = self.word_views.slots[i] {
            let storage = self.body.b.ins().stack_addr(types::I64, slot, 0);
            let count = self.iconst(u64::from(self.word_views.counts[i]));
            let separator = self.iconst(view.separator);
            let mut args = self.get(view.input);
            args.extend([separator, count, storage]);
            let status = self.call("mech_thin_cache_words", &args)?;
            self.check_status(status);
        }
        Ok(())
    }

    pub(super) fn cached_word(
        &mut self, row: Id, index: Id, output: Id,
    ) -> super::Result<bool> {
        use cranelift_codegen::ir::{InstBuilder, condcodes::IntCC, types};

        let Some(view) = self.word_views.view(row) else { return Ok(false) };
        let Some(slot) = self.word_views.slots[view.producer.get() as usize] else {
            return Ok(false);
        };
        let Some(position) = constant_position(self.plan, index) else { return Ok(false) };
        let offset = i32::from(position - 1) * 16;
        let start = self.body.b.ins().stack_load(types::I64, slot, offset);
        let size = self.body.b.ins().stack_load(types::I64, slot, offset + 8);
        let absent = self.body.b.ins().icmp_imm(IntCC::Equal, size, 0);
        self.body.reject(absent, self.body.failure);
        let owner = self.get(row)[0];
        self.write(output, &[owner, start, size])?;
        Ok(true)
    }
}
