//! Follow each currently available field through the checked frame and Tail
//! graph. Extent and selector proofs can then inspect only real producers.

use super::{Action, Primitive, Shape, Site, Tail};
use super::{Place, Resolver};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

pub(in crate::native_artifact::program::compact::checked_entry::nested_table) struct Transport<
    'a,
    'p,
> {
    pub shape: &'a Shape<'a, 'p>,
    resolver: Resolver<'a, 'p>,
    carriers: BTreeMap<u32, (u32, &'p Tail)>,
    available: RefCell<BTreeMap<(Site, Site), bool>>,
}

impl<'a, 'p> Transport<'a, 'p> {
    pub fn new(shape: &'a Shape<'a, 'p>) -> Self {
        let resolver = Resolver::new(shape);
        let carriers = resolver
            .tails
            .values()
            .map(|&(id, tail)| (tail.carrier().get(), (id, tail)))
            .collect();
        Self {
            shape,
            resolver,
            carriers,
            available: RefCell::new(BTreeMap::new()),
        }
    }

    pub fn available(&self, definition: Site, frontier: Site) -> bool {
        let key = (definition, frontier);
        if let Some(&known) = self.available.borrow().get(&key) {
            return known;
        }
        let known = available(self.shape, definition, frontier);
        self.available.borrow_mut().insert(key, known);
        known
    }

    // A tail carry is the only possible input cycle. Trace its seed and
    // backedge together. An arithmetic producer remains a leaf so callers
    // cannot mistake an evolving value for an identity recurrence.
    pub fn sources(&self, start: Place) -> Option<Vec<Place>> {
        self.checked_sources(start, |_| Some(()))
    }

    pub fn checked_sources(
        &self,
        start: Place,
        check: impl FnMut(&Place) -> Option<()>,
    ) -> Option<Vec<Place>> {
        self.sources_until(start, |_| false, check)
    }

    pub fn sources_until(
        &self,
        start: Place,
        mut stop: impl FnMut(&Place) -> bool,
        mut check: impl FnMut(&Place) -> Option<()>,
    ) -> Option<Vec<Place>> {
        let mut pending = vec![start];
        let mut seen = BTreeSet::new();
        let mut leaves = Vec::new();
        while let Some(place) = pending.pop() {
            if !seen.insert((place.value.get(), place.at, place.fields.clone())) {
                continue;
            }
            let shape = self.shape;
            check(&place)?;
            if stop(&place) {
                leaves.push(place);
            } else if let Some(&(id, tail)) = self.carriers.get(&place.value.get()) {
                shape.tail_geometry(id, tail)?;
                if !shape
                    .facts
                    .lexical_ancestor(Some(id), shape.scope(place.at))
                {
                    return None;
                }
                let (&field, rest) = place.fields.split_first()?;
                for (value, at) in [
                    (tail.seed(), tail.initialize()),
                    (tail.next(), tail.latch()),
                ] {
                    let mut fields = vec![field];
                    fields.extend_from_slice(rest);
                    pending.push(Place { value, at, fields });
                }
            } else if let Some(&(id, tail)) = self.resolver.tails.get(&place.value.get()) {
                shape.tail_geometry(id, tail)?;
                if !shape.definition_precedes(tail.exit(), place.at) {
                    return None;
                }
                pending.push(place.copy_from(tail.returned(), tail.finish()));
            } else if let Some(source) = self.single_step(&place) {
                pending.push(source);
            } else if let Some(branches) = self.resolver.copies(&place) {
                pending.extend(branches);
            } else {
                leaves.push(place);
            }
        }
        (!leaves.is_empty()).then_some(leaves)
    }
    fn single_step(&self, place: &Place) -> Option<Place> {
        let shape = self.shape;
        let site = shape.site(place.value)?;
        if !self.available(site, place.at) {
            return None;
        }
        if let Some(source) = shape.facts.unique_identity_copy(place.value) {
            return Some(place.copy_from(source, site));
        }
        let projection = shape.frame_projection(place.value)
            .or_else(|| shape.scalar_record_field(place.value))
            .or_else(|| {
                let Action::Structural { source, .. } = shape.action(site) else {
                    return None;
                };
                Some((*source, shape.lane(*source, place.value)? as usize))
            });
        if let Some((frame, field)) = projection {
            let mut source = place.copy_from(frame, site);
            source.fields.insert(0, field);
            return Some(source);
        }
        let (&field, remaining) = place.fields.split_first()?;
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = shape.action(site)
        else {
            return None;
        };
        if *output != place.value || !matches!(template.primitive(), Primitive::CompositePack(_)) {
            return None;
        }
        Some(Place {
            value: *operands.get(field)?,
            at: site,
            fields: remaining.to_vec(),
        })
    }
}

pub(super) fn available(shape: &Shape<'_, '_>, definition: Site, use_site: Site) -> bool {
    definition != use_site
        && shape
            .facts
            .lexical_ancestor(shape.scope(definition), shape.scope(use_site))
        && shape.current_precedes(&[definition], use_site, shape.scope(definition))
}
