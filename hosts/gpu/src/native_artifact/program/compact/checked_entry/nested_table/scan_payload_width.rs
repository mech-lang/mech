//! Bound payload widths using the exact fixed and freshly built code rows.

use super::super::super::super::header_runs::{tuple_source, writer::visit_source};
use super::{
    Kind, Loop, Op, Place, Primitive, Resolver, ResourceMembers, Shape, Site, SourceValue as Value,
    Tail, binary, binds, parse_passes, scan_header_items, scan_values::Transport,
};
use mech_core::ValueData;
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) codebook_elements: u64,
    pub(super) recipe_elements: u64,
    pub(super) offset_slot_elements: u64,
    pub(super) maximum_literal_width: u64,
    maximum_code_width: u64,
    maximum_recipe_width: u64,
    canonical: u32,
    pub(super) maximum_payload_bits: u64,
    pub(super) maximum_append_bytes: u64,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    at: Site,
    [codewords, recipes, slots]: [Value; 3],
    [current_codewords, current_recipes]: [Value; 2],
    width: (Value, Site),
    header: &scan_header_items::Proof,
    pass: &parse_passes::Proof,
    members: &ResourceMembers<'_>,
    partial: &Tail,
) -> Option<Proof> {
    let values = Transport::new(shape);
    let resolver = Resolver::new(shape);
    let (test, _, _) = shape.branch(header.payload_selection())?;
    let (_, [(fixed, fixed_at), (dynamic, dynamic_at)]) =
        shape.values_selected_by(codewords, test, at)?;
    if !binds(&values, dynamic, dynamic_at, pass.rows.tallied, 1) {
        return None;
    }
    let origin = resolver.resolve(pass.codebook_source(shape)?);
    let build = pass.rows.code_scope;
    let Loop::Tail(builder) = shape.plan().iterations().get(build as usize)? else {
        return None;
    };
    let phase = members.phases.get(&build)?.as_ref().ok()?;
    if origin.value != builder.result() || !shape.definition_precedes(builder.exit(), origin.at) {
        return None;
    }
    let current = visit_source(
        shape,
        &resolver,
        phase,
        2,
        origin.copy_from(builder.returned(), builder.finish()),
    )?;
    let runs = members
        .header_runs
        .get(&header.run_producer())?
        .as_ref()
        .ok()?;
    let (canonical_id, lane, elements) = runs.codebook_domain();
    let canonical = members.canonical_words.get(&canonical_id)?;
    if current.value != builder.carrier() || current.fields != [lane] {
        return None;
    }
    let split = runs.codes.prefix_copy_bytes / size_of::<u32>() as u64;
    if pass.rows.alphabet != elements || pass.rows.sentinel >= split {
        return None;
    }
    let [fixed_literals, fixed_max] = fixed_widths(&values, fixed, fixed_at, elements, split)?;
    let maximum_literal_width = canonical.first_phase_width.max(1).max(fixed_literals);
    let maximum_code_width = canonical.maximum_width.max(1).max(fixed_max);
    let (recipes, _) = shape.row_input(recipes, at, shape.scope(at))?;
    let (slots, _) = shape.row_input(slots, at, shape.scope(at))?;
    let recipe_row = u32_words(shape, recipes)?;
    let recipe_elements = recipe_row.len() as u64;
    let maximum_recipe_width = recipe_row
        .iter()
        .copied()
        .map(|word| u64::from(word >> 16))
        .max()?;
    let offset_slots = shape
        .plan()
        .constants()
        .iter()
        .find(|c| c.value() == slots)?;
    let ValueData::Matrix(offset_slots) = offset_slots.constant().data() else {
        return None;
    };
    let offset_slot_elements = offset_slots.elements().len() as u64;
    if maximum_literal_width > 14 || maximum_code_width > 15 || maximum_recipe_width > 13 {
        return None;
    }
    let domain = Domain {
        values: &values,
        words: current_codewords,
        recipes: current_recipes,
        literal_width: maximum_literal_width,
        code_width: maximum_code_width,
        recipe_width: maximum_recipe_width,
        partial_result: partial.result(),
    };
    let maximum_payload_bits = domain.bits(Place::value(width.0, width.1), 0)?;
    let pending = maximum_payload_bits.checked_add(7)?;
    if pending > 63 {
        return None;
    }
    Some(Proof {
        codebook_elements: elements,
        recipe_elements,
        offset_slot_elements,
        maximum_literal_width,
        maximum_code_width,
        maximum_recipe_width,
        canonical: canonical_id,
        maximum_payload_bits,
        maximum_append_bytes: pending / 8,
    })
}

struct Domain<'a, 'p> {
    values: &'a Transport<'a, 'p>,
    words: Value,
    recipes: Value,
    literal_width: u64,
    code_width: u64,
    recipe_width: u64,
    partial_result: Value,
}

impl Domain<'_, '_> {
    fn bits(&self, start: Place, depth: u8) -> Option<u64> {
        if depth == 12 {
            return None;
        }
        let mut maximum = 0;
        let partial = |place: &Place| place.value == self.partial_result && place.fields == [1];
        for place in self.values.sources_until(start, partial, |_| Some(()))? {
            let bits = if partial(&place) {
                3 * self.literal_width
            } else if place.fields.is_empty() {
                self.scalar_bits(place, depth)?
            } else {
                return None;
            };
            maximum = maximum.max(bits);
        }
        Some(maximum)
    }

    fn scalar_bits(&self, place: Place, depth: u8) -> Option<u64> {
        let shape = self.values.shape;
        let value = place.value;
        let at = place.at;
        if let Some(constant) = shape.u64(value) {
            return Some(constant);
        }
        let site = shape.site(value)?;
        if let Some([left, right]) = binary(shape, value, Op::U64WrappingAdd, at)
            .or_else(|| binary(shape, value, Op::U64Add, at))
        {
            return self
                .bits(Place::value(left, site), depth + 1)?
                .checked_add(self.bits(Place::value(right, site), depth + 1)?);
        }
        if let Some([_, mask]) = binary(shape, value, Op::U64BitAnd, at) {
            return shape.u64(mask);
        }
        let [packed, sixteen] = binary(shape, value, Op::U64ShrWrap, at)?;
        if shape.u64(sixteen) != Some(16) {
            return None;
        }
        let (widen, &[word]) = shape.primitive(packed, Op::U32ToU64)? else {
            return None;
        };
        let (row, index, read) = shape.guarded_integer(word, widen, Kind::U32)?;
        match tuple_source(shape, row, read) {
            row if row == self.words => Some(
                if byte_index(shape, tuple_source(shape, index, read), read) {
                    self.literal_width
                } else {
                    self.code_width
                },
            ),
            row if row == self.recipes => Some(self.recipe_width),
            _ => None,
        }
    }
}

fn byte_index(shape: &Shape<'_, '_>, value: Value, at: Site) -> bool {
    if binary(shape, value, Op::U64BitAnd, at)
        .is_some_and(|[_, mask]| shape.u64(mask).is_some_and(|mask| mask <= 255))
    {
        return true;
    }
    binary(shape, value, Op::U64ShrWrap, at).is_some_and(|[word, shift]| {
        shape.u64(shift) == Some(24) && shape.primitive(word, Op::U32ToU64).is_some()
    })
}

fn fixed_widths(
    values: &Transport<'_, '_>,
    fixed: Value,
    at: Site,
    elements: u64,
    split: u64,
) -> Option<[u64; 2]> {
    let shape = values.shape;
    let mut widths = [0; 2];
    for source in values.sources(Place::value(fixed, at))? {
        if !source.fields.is_empty() {
            return None;
        }
        let literal = if let Some((_, [literal, extra])) =
            parse_passes::call(shape, source.value, Primitive::SequenceReserve, source.at)
        {
            if shape.u64(extra) != Some(0) {
                return None;
            }
            literal
        } else {
            source.value
        };
        let words = u32_words(shape, literal)?;
        if words.len() as u64 != elements {
            return None;
        }
        for (slot, &word) in words.iter().enumerate() {
            let width = u64::from(word >> 16);
            if (slot as u64) < split {
                widths[0] = widths[0].max(width);
            }
            widths[1] = widths[1].max(width);
        }
    }
    Some(widths)
}

fn u32_words(shape: &Shape<'_, '_>, value: Value) -> Option<Vec<u32>> {
    let data = shape
        .plan()
        .constants()
        .iter()
        .find(|c| c.value() == value)?
        .constant()
        .data();
    let ValueData::Matrix(elements) = data else {
        return None;
    };
    let values = elements.elements();
    (0..values.len())
        .map(|i| match values.value_at(i)? {
            ValueData::U32(value) => Some(value),
            _ => None,
        })
        .collect()
}
