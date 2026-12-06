//! Contiguous string selectors borrow a span from the original UTF-8 owner.
use super::{Action, D, Flow, Id, IntCC, MemFlags, P, Plan, Result, S, U64, Value, ValueData, backend, types};
use cranelift_codegen::ir::InstBuilder;
use mech_core::{FloatWidth, IntegerWidth, selector::{PORTABLE_SELECTOR_INDEX_MAX, signed_positional_ordinal}};
use mech_engine::native_artifact::NativeProgramReadRole;

#[derive(Clone, Copy)]
pub(super) enum Endpoints {
    Unsigned,
    Literal([u64; 2]),
}

/// Only private, single-definition ranges whose complete read set consists of
/// string selections can use endpoints in place of a materialized matrix.
pub(super) fn selector_ranges(plan: &Plan) -> Vec<Option<Endpoints>> {
    let facts = plan.facts();
    let mut ranges = vec![None; plan.values().len()];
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
        if !matches!(template.primitive(), P::RangeInclusive | P::RangeExclusive)
            || template.implementation_memory() != mech_core::ImplementationMemoryClass::NoAdditionalScratch
        {
            continue;
        }
        let [first, last] = operands.as_ref() else { continue };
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
            &U64 if super::super::super::lower::is_open_u64_row(template.output())
                || matches!(dimensions[1], D::Constant(_)) => Some(Endpoints::Unsigned),
            S::FloatingPoint(FloatWidth::W64) if matches!(dimensions[1], D::Constant(_)) => {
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
pub(super) fn reusable_text_outputs(plan: &Plan) -> Vec<Id> {
    plan.blocks()
        .iter()
        .filter_map(|block| {
            let iteration = block.iteration();
            let Action::LibraryCall { template, output, .. } = block.action() else {
                return None;
            };
            if plan.value_scopes()[output.get() as usize]
                != (super::Scope::Immutable { iteration })
            {
                return None;
            }
            match template.primitive() {
                P::TextSplit | P::TextReplace | P::NumberFormatRadix => Some(*output),
                P::StringConcat if iteration.is_some() => Some(*output),
                P::ScalarTextConversion
                    if template.inputs()[0].body() == &super::I64
                        || (iteration.is_some() && template.inputs()[0].body() == &U64) => Some(*output),
                _ => None,
            }
        })
        .collect()
}

impl Flow<'_, '_, '_> {
    pub(super) fn emit_string_selector_range(&mut self, op: P, operands: &[Id], output: Id) -> Result<()> {
        let [first, last] = operands else { return Err(backend("invalid thin string range operands")) };
        let (first, last) = match self.string_ranges[output.get() as usize] {
            Some(Endpoints::Literal([first, last])) => (self.iconst(first), self.iconst(last)),
            Some(Endpoints::Unsigned) => (self.word(*first)?, self.word(*last)?),
            None => return Err(backend("thin string range lacks endpoint provenance")),
        };
        let exact = match self.schema(output).body() {
            S::Matrix { dimensions, .. } => match dimensions.as_ref() {
                [D::Constant(1), D::Constant(count)] => Some(*count),
                _ => None,
            },
            _ => return Err(backend("thin string range requires a row")),
        };
        let (distance, descending) = self.body.b.ins().usub_overflow(last, first);
        self.body.reject(descending, self.body.failure);
        let (last, count) = if op == P::RangeInclusive {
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
