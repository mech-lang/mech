//! Parse an admitted suffix directly and avoid constructing single-character
//! strings when all their uses are tests against literal ASCII characters.
use super::{Action, Flow, Id, P, Plan, Read, Result, S, Scalar, Value, ValueData, types};
use crate::native_artifact::program::prepare::collection_reductions::after;
use cranelift_codegen::ir::{InstBuilder, MemFlags, condcodes::IntCC};
use mech_engine::native_artifact::NativeProgramFacts;
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub(super) struct Suffix {
    pub(super) text: Id,
    pub(super) first: Id,
}

pub(super) struct TextOps {
    suffixes: Vec<Option<Suffix>>,
    word_suffixes: Vec<Option<super::split_words::WordView>>,
    skipped: Vec<bool>,
    ascii: Vec<bool>,
}

impl TextOps {
    pub(super) fn derive(facts: &NativeProgramFacts<'_>, words: &super::split_words::Views) -> Self {
        let plan = facts.plan();
        let mut suffixes = vec![None; plan.values().len()];
        let mut word_suffixes = vec![None; plan.values().len()];
        let mut skipped = vec![false; plan.values().len()];
        let mut ascii = vec![false; plan.values().len()];
        for (site, block) in plan.blocks().iter().enumerate() {
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                continue;
            };
            match (template.primitive(), operands.as_ref()) {
                (P::NumberParseU64, &[slice]) => {
                    if let Some((selection, &[row, ordinal])) =
                        call_source(facts, slice, site as u32, P::MatrixScalarAccess)
                        && let Some(view) = words.view(row)
                        && literal(plan, ordinal).and_then(|data| {
                            mech_core::selector::signed_positional_ordinal(data).ok()
                        }) == Some(-1)
                        && after(plan, selection) == Some(site as u32)
                    {
                        skipped[slice.get() as usize] = true;
                        word_suffixes[output.get() as usize] = Some(view);
                        continue;
                    }
                    let Some((view, &[text, range])) =
                        call_source(facts, slice, site as u32, P::StringRangeAccess)
                    else {
                        continue;
                    };
                    let Some((range_site, &[first, last])) =
                        call_source(facts, range, view, P::RangeInclusive)
                    else {
                        continue;
                    };
                    let Some((_, &[owner])) =
                        call_source(facts, last, range_site, P::SequenceLength)
                    else {
                        continue;
                    };
                    if owner != text
                        || after(plan, range_site) != Some(view)
                        || after(plan, view) != Some(site as u32)
                        || plan.values()[first.get() as usize].definition().body() != &super::U64
                    {
                        continue;
                    }
                    skipped[last.get() as usize] = true;
                    skipped[range.get() as usize] = true;
                    skipped[slice.get() as usize] = true;
                    suffixes[output.get() as usize] = Some(Suffix { text, first });
                }
                (P::StringScalarAccess, &[_, ordinal])
                    if literal(plan, ordinal).and_then(|data| {
                        mech_core::selector::signed_positional_ordinal(data).ok()
                    }) == Some(1) =>
                {
                    if let Some(reads) = comparisons(facts, *output) {
                        for value in reads {
                            ascii[value as usize] = true;
                        }
                    }
                }
                _ => {}
            }
        }
        Self {
            suffixes,
            word_suffixes,
            skipped,
            ascii,
        }
    }

    pub(super) fn suffix(&self, output: Id) -> Option<Suffix> {
        self.suffixes[output.get() as usize]
    }

    pub(super) fn word_suffix(&self, output: Id) -> Option<super::split_words::WordView> {
        self.word_suffixes[output.get() as usize]
    }

    pub(super) fn elides(&self, output: Id) -> bool {
        self.skipped[output.get() as usize]
    }

    pub(super) fn is_ascii_head(&self, value: Id) -> bool {
        self.ascii[value.get() as usize]
    }
}

fn literal(plan: &Plan, value: Id) -> Option<&ValueData> {
    plan.constants()
        .iter()
        .find(|item| item.value() == value)
        .map(|item| item.constant().data())
}

fn ascii_literal(plan: &Plan, value: Id) -> Option<u8> {
    let ValueData::String(text) = literal(plan, value)? else {
        return None;
    };
    let &[byte] = text.as_bytes() else {
        return None;
    };
    byte.is_ascii().then_some(byte)
}

fn call_source<'a>(
    facts: &NativeProgramFacts<'a>,
    value: Id,
    reader: u32,
    primitive: P,
) -> Option<(u32, &'a [Id])> {
    if facts.read_roles(value).ok()? != [Read::Action(reader)] {
        return None;
    }
    let [definition] = facts.definition_sites(value.get()).ok()? else {
        return None;
    };
    let site = definition.site()?;
    let Action::LibraryCall {
        template, operands, ..
    } = facts.plan().blocks()[site as usize].action()
    else {
        return None;
    };
    (template.primitive() == primitive).then_some((site, operands.as_ref()))
}

fn comparisons(facts: &NativeProgramFacts<'_>, value: Id) -> Option<BTreeSet<u32>> {
    let plan = facts.plan();
    let mut pending = vec![value];
    let mut aliases = BTreeSet::new();
    let mut compares = false;
    while let Some(value) = pending.pop() {
        if !aliases.insert(value.get()) {
            continue;
        }
        let [_] = facts.definition_sites(value.get()).ok()? else {
            return None;
        };
        for &read in facts.read_roles(value).ok()? {
            let Read::Action(site) = read else {
                return None;
            };
            match plan.blocks()[site as usize].action() {
                Action::Scalar(Scalar::Copy { source, output }) if *source == value => {
                    pending.push(*output);
                }
                Action::LibraryCall {
                    template, operands, ..
                } if matches!(template.primitive(), P::StringEqual | P::StringNotEqual) => {
                    let &[left, right] = operands.as_ref() else {
                        return None;
                    };
                    let peer = if left == value {
                        right
                    } else if right == value {
                        left
                    } else {
                        return None;
                    };
                    ascii_literal(plan, peer)?;
                    compares = true;
                }
                _ => return None,
            }
        }
    }
    compares.then_some(aliases)
}

impl Flow<'_, '_, '_> {
    pub(super) fn emit_ascii_head(&mut self, source: Id, output: Id) -> Result<()> {
        let span = self.get(source);
        let ascii = self.call("mech_thin_flow_ascii_head", &span)?;
        let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, ascii, -1);
        self.body.reject(invalid, self.body.failure);
        let unused = self.iconst(0);
        self.write(output, &[ascii, unused, unused])
    }

    pub(super) fn compare_ascii_head(&mut self, left: Id, right: Id) -> Option<Value> {
        let (value, peer) = if self.text_ops.is_ascii_head(left) {
            (left, right)
        } else if self.text_ops.is_ascii_head(right) {
            (right, left)
        } else {
            return None;
        };
        let byte = ascii_literal(self.plan, peer)?;
        let code = self.get(value)[0];
        let equal = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::Equal, code, i64::from(byte));
        Some(self.body.b.ins().uextend(types::I64, equal))
    }

    pub(super) fn parse_last_decimal_word(
        &mut self, view: super::split_words::WordView,
    ) -> Result<[Value; 2]> {
        if let Some(result) = self.cached_line_number(view) {
            return Ok(result);
        }
        let mut args = self.get(view.input);
        args.extend([self.iconst(view.separator), self.scratch]);
        self.parse_optional_decimal("mech_thin_flow_parse_last_decimal_word", &args)
    }

    pub(super) fn parse_decimal_suffix(&mut self, suffix: Suffix) -> Result<[Value; 2]> {
        let first = self.string_position(suffix.first)?;
        let mut args = self.get(suffix.text);
        args.extend([first, self.scratch]);
        self.parse_optional_decimal("mech_thin_flow_parse_u64_suffix", &args)
    }

    pub(super) fn parse_optional_decimal(&mut self, helper: &str, args: &[Value]) -> Result<[Value; 2]> {
        let present = self.call(helper, args)?;
        let invalid = self.body.b.ins().icmp_imm(IntCC::Equal, present, -1);
        self.body.reject(invalid, self.body.failure);
        let value = self.body.b.ins().load(types::I64, MemFlags::trusted(), self.scratch, 0);
        Ok([present, value])
    }
}
