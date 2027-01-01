//! Contiguous string selectors borrow a span from the original UTF-8 owner.
use super::{Action, D, Flow, Id, IntCC, MemFlags, P, Plan, Result, S, Scope, U64, Value, ValueData, backend, types};
use cranelift_codegen::ir::InstBuilder;
use mech_core::{FloatWidth, IntegerWidth, selector::{PORTABLE_SELECTOR_INDEX_MAX, signed_positional_ordinal}};
use mech_engine::native_artifact::{NativeProgramFacts, NativeProgramReadRole};

pub(super) const ASCII_SPAN_OWNER: u64 =
    crate::native_artifact::program::thin::ThinProgramObject::ASCII_SPAN_OWNER;

#[derive(Clone, Copy)]
pub(super) enum Endpoints {
    Unsigned,
    Measured(Id),
    Literal([u64; 2]),
    Reverse,
}

pub(super) struct CheckedLengths {
    pub(super) repeated: Vec<Option<(Id, Id)>>,
    observed: Vec<Option<(usize, Id)>>,
}

/// Reuse a checked root grapheme count when the same immutable string is
/// measured inside a loop. The root query must run on every path to the use.
pub(super) fn checked_lengths(facts: &NativeProgramFacts<'_>) -> CheckedLengths {
    let plan = facts.plan();
    let root = Scope::Immutable { iteration: None };
    let reads = plan.blocks().iter().enumerate().filter_map(|(site, block)| {
        let Action::LibraryCall { template, operands, output } = block.action() else {
            return None;
        };
        let &[input] = operands.as_ref() else {
            return None;
        };
        let source = input.get() as usize;
        (template.primitive() == P::SequenceLength
            && template.output().body() == &U64
            && plan.values()[source].definition().body() == &S::String
            && plan.value_scopes()[source] == root)
            .then_some((site, block.iteration(), input, *output))
    });

    let mut observed = vec![None; plan.values().len()];
    let mut reused = vec![None; plan.blocks().len()];
    for (site, iteration, input, output) in reads.clone() {
        if iteration.is_none()
            && plan.value_scopes()[output.get() as usize] == root
            && matches!(facts.definition_sites(input.get()), Ok([_]))
            && matches!(facts.definition_sites(output.get()), Ok([_]))
        {
            observed[input.get() as usize].get_or_insert((site, output));
        }
    }
    for (site, iteration, input, output) in reads {
        if iteration.is_some()
            && let Some((earlier, length)) = observed[input.get() as usize]
            && facts.strictly_dominates(earlier as u32, site as u32) == Ok(true)
        {
            // The first count keeps its range check. Neither it nor the string
            // can change across visits, so the later query has the same result.
            reused[site] = Some((output, length));
        }
    }
    CheckedLengths { repeated: reused, observed }
}

/// Only private, single-definition ranges whose complete read set consists of
/// string selections can use endpoints in place of a materialized matrix.
pub(super) fn selector_ranges(
    facts: &NativeProgramFacts<'_>, lengths: &CheckedLengths,
) -> Vec<Option<Endpoints>> {
    let plan = facts.plan();
    let mut ranges = vec![None; plan.values().len()];
    // Selected collection yields replace the original range and slice
    // calls with two actions. The validated projection already proves a
    // private, single-use, forward U64 range immediately before the slice.
    // Retain its two endpoints in SSA, never a materialized index row.
    for projection in plan.collections().iter().filter_map(|c| c.string_span_projection()) {
        let endpoints = match lengths.observed[projection.source().get() as usize] {
            Some((site, count))
                if facts.strictly_dominates(site as u32, projection.selection_site()) == Ok(true) =>
                Endpoints::Measured(count),
            _ => Endpoints::Unsigned,
        };
        ranges[projection.selector().get() as usize] = Some(endpoints);
    }
    let schema = |id: Id| plan.values()[id.get() as usize].definition();
    let literal_endpoint = |id: Id| {
        let constant = plan.constants().iter().find(|entry| entry.value() == id)?;
        let ValueData::F64(bits) = constant.constant().data() else { return None };
        let value = bits.to_f64();
        let integer = value as u64;
        (value == integer as f64 && integer <= PORTABLE_SELECTOR_INDEX_MAX).then_some(integer)
    };
    for block in plan.blocks() {
        let Action::LibraryCall { template, operands, output } = block.action() else { continue };
        if !matches!(template.primitive(), P::RangeInclusive | P::RangeExclusive | P::RangeIncrementInclusive)
            || template.implementation_memory() != mech_core::ImplementationMemoryClass::NoAdditionalScratch
        {
            continue;
        }
        let reverse = template.primitive() == P::RangeIncrementInclusive;
        let (first, last) = match operands.as_ref() {
            [first, last] if !reverse => (first, last),
            [first, step, last] if reverse && plan.constants().iter().any(|entry|
                entry.value() == *step && matches!(entry.constant().data(), ValueData::I64(-1)))
                => (first, last),
            _ => continue,
        };
        let S::Matrix { element, dimensions } = template.output().body() else { continue };
        let [D::Constant(1), _] = dimensions.as_ref() else { continue };
        let Ok([_]) = facts.definition_sites(output.get()) else { continue };
        let Ok(reads) = facts.read_roles(*output) else { continue };
        if reads.is_empty() || !reads.iter().all(|read| {
            let NativeProgramReadRole::Action(site) = *read else { return false };
            matches!(plan.blocks()[site as usize].action(), Action::LibraryCall { template, operands, .. }
                if template.primitive() == P::StringRangeAccess
                    && matches!(operands.as_ref(), [source, range] if range == output && schema(*source).body() == &S::String))
        }) {
            continue;
        }
        let endpoints = match element.as_ref() {
            &super::I64 if reverse => Some(Endpoints::Reverse),
            &U64 if !reverse && (super::super::super::lower::is_open_u64_row(template.output())
                || matches!(dimensions[1], D::Constant(_))) => Some(Endpoints::Unsigned),
            S::FloatingPoint(FloatWidth::W64) if !reverse && matches!(dimensions[1], D::Constant(_)) => {
                literal_endpoint(*first).zip(literal_endpoint(*last))
                    .map(|(first, last)| Endpoints::Literal([first, last]))
            }
            _ => None,
        };
        ranges[output.get() as usize] = endpoints;
    }
    ranges
}

/// These definitions have a private text buffer. The lifetime pass checks
/// all borrowed spans before that buffer may be reused on the next visit.
pub(super) fn reusable_text_outputs(
    plan: &Plan, ranges: &[Option<Endpoints>], reverse: &super::reverse_text::Concats,
) -> Vec<Id> {
    plan.blocks()
        .iter()
        .filter_map(|block| {
            let iteration = block.iteration();
            let Action::LibraryCall { template, operands, output } = block.action() else {
                return None;
            };
            if plan.value_scopes()[output.get() as usize]
                != (super::Scope::Immutable { iteration })
            {
                return None;
            }
            match template.primitive() {
                P::TextSplit | P::TextReplace | P::NumberFormatRadix | P::NumberFormat => {
                    Some(*output)
                }
                P::StringConcat if iteration.is_some() => Some(*output),
                P::StringRangeAccess
                    if iteration.is_some()
                        && matches!(operands.as_ref(), [_, range] if matches!(ranges[range.get() as usize], Some(Endpoints::Reverse)))
                        && !reverse.elides(*output) => Some(*output),
                P::MapKeyAccess
                    if template.output().body() == &S::String
                        && super::maps::payload(template.inputs()[0].body()).is_some()
                        && !super::maps::borrows_text(plan, operands[0]) => Some(*output),
                P::ScalarTextConversion
                    if template.inputs()[0].body() == &super::I64
                        || template.inputs()[0].body() == &S::FloatingPoint(FloatWidth::W64)
                        || (iteration.is_some() && template.inputs()[0].body() == &U64) => Some(*output),
                _ => None,
            }
        })
        .collect()
}

impl Flow<'_, '_, '_> {
    pub(super) fn emit_string_selector_range(&mut self, op: P, operands: &[Id], output: Id) -> Result<()> {
        let reverse = matches!(self.string_ranges[output.get() as usize], Some(Endpoints::Reverse));
        let (first, last) = match operands {
            [first, last] if !reverse => (first, last),
            [first, _, last] if reverse => (first, last),
            _ => return Err(backend("invalid thin string range operands")),
        };
        let (first, last) = match self.string_ranges[output.get() as usize] {
            Some(Endpoints::Literal([first, last])) => (self.iconst(first), self.iconst(last)),
            Some(Endpoints::Unsigned | Endpoints::Measured(_) | Endpoints::Reverse) => (self.word(*first)?, self.word(*last)?),
            None => return Err(backend("thin string range lacks endpoint provenance")),
        };
        if reverse && self.reverse_text.defers_range(output) {
            return self.write(output, &[first, last]);
        }
        let exact = match self.schema(output).body() {
            S::Matrix { dimensions, .. } => match dimensions.as_ref() {
                [D::Constant(1), D::Constant(count)] => Some(*count),
                _ => None,
            },
            _ => return Err(backend("thin string range requires a row")),
        };
        let distance = if reverse {
            let growing = self.body.b.ins().icmp(IntCC::SignedLessThan, first, last);
            self.body.reject(growing, self.body.failure);
            // A nonnegative distance fits in the corresponding unsigned word.
            self.body.b.ins().isub(first, last)
        } else {
            let (distance, descending) = self.body.b.ins().usub_overflow(last, first);
            self.body.reject(descending, self.body.failure);
            distance
        };
        let (last, count) = if matches!(op, P::RangeInclusive | P::RangeIncrementInclusive) {
            let one = self.iconst(1);
            let (count, overflow) = self.body.b.ins().uadd_overflow(distance, one);
            self.body.reject(overflow, self.body.failure);
            (last, count)
        } else {
            (self.body.b.ins().iadd_imm(last, -1), distance)
        };
        let zero = self.body.b.ins().icmp_imm(IntCC::Equal, count, 0);
        let too_large = self.body.b.ins().icmp_imm(
            IntCC::UnsignedGreaterThan, count, (isize::MAX / size_of::<u64>() as isize) as i64,
        );
        let invalid = self.body.b.ins().bor(zero, too_large);
        self.body.reject(invalid, self.body.failure);
        if let Some(exact) = exact {
            let wrong_size = self.body.b.ins().icmp_imm(IntCC::NotEqual, count, exact as i64);
            self.body.reject(wrong_size, self.body.failure);
        }
        self.write(output, &[first, last])
    }

    pub(super) fn string_position(&mut self, index: Id) -> Result<Value> {
        if let Some(value) = self.constant(index) {
            let ordinal = signed_positional_ordinal(value)
                .map_err(|_| backend("invalid thin constant string position"))?;
            return Ok(self.iconst(ordinal as u64));
        }
        match self.schema(index).body() {
            &S::Index | &U64 => {
                let word = self.word(index)?;
                let invalid = self.body.b.ins().icmp_imm(
                    IntCC::UnsignedGreaterThan, word, PORTABLE_SELECTOR_INDEX_MAX as i64,
                );
                self.body.reject(invalid, self.body.failure);
                Ok(word)
            }
            S::SignedInteger(IntegerWidth::W64) => self.word(index),
            _ => Err(backend("unsupported thin dynamic string position")),
        }
    }

    fn can_borrow_ascii(&self) -> bool {
        self.word_views.can_borrow_ascii() || self.reverse_text.can_borrow_ascii()
    }

    pub(super) fn grapheme_length(&mut self, source: Id) -> Result<Value> {
        let lanes = self.get(source);
        if !self.can_borrow_ascii() {
            return self.call("mech_thin_flow_text_len", &lanes);
        }
        let [owner, _, length] = lanes.as_slice() else {
            return Err(backend("invalid thin grapheme count lanes"));
        };
        let ascii = self.body.b.ins().icmp_imm(IntCC::Equal, *owner, ASCII_SPAN_OWNER as i64);
        let ordinary = self.body.b.create_block();
        let done = self.body.b.create_block();
        self.body.b.append_block_param(done, types::I64);
        self.body.b.ins().brif(ascii, done, &[(*length).into()], ordinary, &[]);
        self.body.b.switch_to_block(ordinary);
        let count = self.call("mech_thin_flow_text_len", &lanes)?;
        self.body.b.ins().jump(done, &[count.into()]);
        self.body.b.switch_to_block(done);
        Ok(self.body.b.block_params(done)[0])
    }

    pub(super) fn forward_string_slice(
        &mut self, source: Id, range: Id, first: Value, last: Value, output: Id,
    ) -> Result<()> {
        let endpoints = self.string_ranges[range.get() as usize];
        if !matches!(endpoints, Some(Endpoints::Measured(_))) && !self.can_borrow_ascii() {
            return self.string_slice(source, first, last, output);
        }
        let [owner, start, length] = self.get(source).try_into()
            .map_err(|_| backend("invalid thin forward string lanes"))?;
        // Every grapheme occupies at least one byte. Equality proves byte
        // offsets are grapheme offsets for this exact immutable span, even
        // if the backing buffer contains other text. A CRLF pair or a
        // multi-byte character necessarily takes the segmented path.
        let flat = if let Some(Endpoints::Measured(count)) = endpoints {
            let graphemes = self.word(count)?;
            self.body.b.ins().icmp(IntCC::Equal, length, graphemes)
        } else {
            self.body.b.ins().icmp_imm(IntCC::Equal, owner, ASCII_SPAN_OWNER as i64)
        };
        let direct = self.body.b.create_block();
        let ordinary = self.body.b.create_block();
        let done = self.body.b.create_block();
        // Keep the host's diagnostic for invalid positions.
        let positive = self.body.b.ins().icmp_imm(IntCC::NotEqual, first, 0);
        let inside = self.body.b.ins().icmp(IntCC::UnsignedLessThanOrEqual, last, length);
        let valid = self.body.b.ins().band(positive, inside);
        let fast = self.body.b.ins().band(flat, valid);
        self.body.b.ins().brif(fast, direct, &[], ordinary, &[]);
        self.body.b.switch_to_block(direct);
        // The range producer already checked the order and portable limit.
        let position = self.body.b.ins().iadd_imm(first, -1);
        let start = self.body.b.ins().iadd(start, position);
        let length = self.body.b.ins().isub(last, position);
        self.write(output, &[owner, start, length])?;
        self.body.b.ins().jump(done, &[]);
        self.body.b.switch_to_block(ordinary);
        self.string_slice(source, first, last, output)?;
        self.body.b.ins().jump(done, &[]);
        self.body.b.switch_to_block(done);
        Ok(())
    }

    pub(super) fn string_slice(&mut self, source: Id, first: Value, last: Value, output: Id) -> Result<()> {
        let [owner, start, length] = self.get(source).try_into()
            .map_err(|_| backend("invalid thin string lanes"))?;
        let status = self.call("mech_thin_flow_string_slice", &[owner, start, length, first, last, self.scratch])?;
        self.check_status(status);
        let selected_start = self.body.b.ins().load(types::I64, MemFlags::trusted(), self.scratch, 0);
        let selected_length = self.body.b.ins().load(types::I64, MemFlags::trusted(), self.scratch, 8);
        self.write(output, &[owner, selected_start, selected_length])
    }
}
