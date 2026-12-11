//! Fuse an unobserved per-line period reduction into one borrowed text scan.
use super::period_search::{Query as PeriodSearch, Walk};
use super::{Action, End, Id, Matcher, Op, P, Query as ResidueQuery, Read, Scalar, Source, T, after, generator};
use crate::native_artifact::program::prepare::collection_reductions::string_word_lookup;
use mech_core::{SchemaBody, ValueData};

#[derive(Clone, Copy)]
pub(super) struct Query {
    pub(super) start: u32,
    pub(super) next: u32,
    pub(super) text: Id,
    pub(super) join: bool,
    pub(super) requires_nonempty: bool,
    pub(super) result: Id,
    pub(super) masks: [u8; 256],
}

impl Matcher<'_, '_> {
    pub(super) fn line_period_sum(&self, period: ResidueQuery) -> Option<Query> {
        if period.missing != 0 {
            return None;
        }
        self.sum_text_rows(
            PeriodSearch {
                start: period.start,
                next: period.next,
                codes: period.codes,
                result: period.result,
                colors: 8,
            },
            Some(period.length),
        )
    }

    pub(super) fn sum_text_rows(
        &self,
        period: PeriodSearch,
        length: Option<Id>,
    ) -> Option<Query> {
        let (id, codes) = self
            .plan
            .collections()
            .iter()
            .enumerate()
            .find(|(_, collection)| collection.output() == period.codes)?;
        let outer_id = codes.parent_collection()?;
        let outer = self.collection(outer_id)?;
        let (iteration, lines) = generator(self.plan, outer_id)?;
        let (_, colors) = generator(self.plan, id as u32)?;
        if codes.parent() != Some(iteration)
            || after(self.plan, codes.begin())? != colors.initialize()
        {
            return None;
        }
        let (row, palette) = string_word_lookup(self.plan, id as u32, colors)?;
        if lines.element() != Some(row) {
            return None;
        }
        let Source::Value(rows) = lines.source() else {
            return None;
        };
        let line_schema = self
            .plan
            .values()
            .get(rows.get() as usize)?
            .definition()
            .body();
        if !matches!(line_schema, SchemaBody::Matrix { element, .. } if element.as_ref() == &SchemaBody::String)
        {
            return None;
        }
        let length_site = after(self.plan, lines.body())?;
        let (args, line_length) = self.library(length_site, P::SequenceLength)?;
        let guard = after(self.plan, length_site)?;
        let ([word, zero], nonempty) = self.primitive(guard, Op::U64Gt)? else {
            return None;
        };
        if args != [row]
            || *word != line_length
            || self.u64_constant(*zero) != Some(0)
            || self.guard(guard, nonempty, lines.latch())? != codes.begin()
        {
            return None;
        }
        let mut next = after(self.plan, codes.finish())?;
        if let Some(length) = length {
            let (args, measured) = self.library(next, P::SequenceLength)?;
            if args != [codes.output()] || measured != length {
                return None;
            }
            next = after(self.plan, next)?;
        }
        if next != period.start {
            return None;
        }
        self.push(period.next, outer_id, period.result)?;
        let sum = after(self.plan, outer.finish())?;
        let (args, result) = self.library(sum, P::Sum)?;
        if args != [outer.output()]
            || !matches!(self.facts.read_roles(outer.output()).ok()?, [Read::Action(site)] if *site == sum)
        {
            return None;
        }
        let masks = self.constraint_masks(palette, lines.initialize(), period.colors)?;
        self.private_region(lines.initialize(), sum)?;
        Some(Query {
            start: lines.initialize(),
            next: after(self.plan, sum)?,
            text: *rows,
            join: false,
            requires_nonempty: false,
            result,
            masks,
        })
    }

    pub(super) fn joined_guarded_period(&self, search: PeriodSearch) -> Option<Query> {
        let (id, projection) = self.plan.collections().iter().enumerate()
            .find(|(_, collection)| collection.output() == search.codes)?;
        let (_, g) = generator(self.plan, id as u32)?;
        let (joined, palette) = string_word_lookup(self.plan, id as u32, g)?;
        let start = projection.begin();
        let join = after(self.plan, start)?;
        let ([rows, separator], value) = self.library(join, P::TextJoin)? else {
            return None;
        };
        if value != joined
            || !matches!(self.constant(*separator)?, ValueData::String(value) if value.is_empty())
            || after(self.plan, join)? != g.initialize()
        {
            return None;
        }
        let [definition] = self.facts.definition_sites(rows.get()).ok()? else {
            return None;
        };
        self.library(definition.site()?, P::TextLines)?;
        let masks = self.constraint_masks(palette, start, search.colors)?;
        let mut check = Walk {
            proof: self,
            site: after(self.plan, projection.finish())?,
        };
        let length = check.library(P::SequenceLength, &[search.codes])?;
        let ([value, zero], nonempty) = self.primitive(check.site, Op::U64Gt)? else {
            return None;
        };
        if *value != length || self.u64_constant(*zero) != Some(0) {
            return None;
        }
        check.advance()?;
        let block = self.plan.blocks().get(check.site as usize)?;
        let T::Scalar(End::Branch { condition, yes, no }) = block.terminator() else {
            return None;
        };
        let rejected = self.plan.blocks().get(no as usize)?;
        if condition != nonempty
            || !matches!(block.action(), Action::Scalar(Scalar::None))
            || !matches!(rejected.action(), Action::Scalar(Scalar::None))
            || rejected.terminator() != T::Scalar(End::IntegrityFailure)
        {
            return None;
        }
        check.site = yes;
        check.assign(|value| value == nonempty)?;
        if check.site != search.start {
            return None;
        }
        self.private_region_except(start, search.next, Some(search.result), Some(no))?;
        Some(Query {
            start,
            next: search.next,
            text: *rows,
            join: true,
            requires_nonempty: true,
            result: search.result,
            masks,
        })
    }

    pub(super) fn constraint_masks(
        &self,
        palette: Id,
        before: u32,
        colors: u64,
    ) -> Option<[u8; 256]> {
        let [definition] = self.facts.definition_sites(palette.get()).ok()? else {
            return None;
        };
        let site = definition.site()?;
        if !self.facts.strictly_dominates(site, before).ok()? {
            return None;
        }
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = self.plan.blocks().get(site as usize)?.action()
        else {
            return None;
        };
        if !matches!(template.primitive(), P::CompositePack(_)) || *output != palette {
            return None;
        }
        let (entries, remainder) = operands.as_chunks::<2>();
        if !remainder.is_empty() {
            return None;
        }
        let mut masks = [0; 256];
        for &[key, value] in entries {
            let ValueData::String(key) = self.constant(key)? else {
                return None;
            };
            let &[byte] = key.as_bytes() else {
                return None;
            };
            let value = self.u64_constant(value)?;
            if value > colors || !byte.is_ascii() || matches!(byte, b'\r' | b'\n') {
                return None;
            }
            masks[usize::from(byte)] = if value == 0 {
                u8::MAX
            } else {
                1 << (value - 1)
            };
        }
        Some(masks)
    }
}
