//! Follow a cache row and its one-based cursor together through checked Tail values.
use super::{
    Action, CompactPortKind, Kind, Loop, Op, Primitive, Scalar, Tail, Value, admission,
    shapes::{Shape, Site},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) cache_lane: usize,
    pub(super) child_tails: BTreeSet<u32>,
    pub(super) writes: BTreeMap<Site, Write>,
}

#[derive(Serialize)]
pub(super) struct Write {
    pointer: Value,
    selector: Value,
    word: Value,
    pub(super) length: Value,
}

#[derive(Clone)]
pub(super) struct Place {
    pub(super) value: Value,
    pub(super) fields: Vec<usize>,
    pub(super) at: Site,
}

impl Place {
    pub(super) fn value(value: Value, at: Site) -> Self {
        Self {
            value,
            fields: Vec::new(),
            at,
        }
    }

    pub(super) fn field(value: Value, ordinal: usize, at: Site) -> Self {
        Self {
            value,
            fields: vec![ordinal],
            at,
        }
    }

    pub(super) fn same(&self, other: &Self) -> bool {
        self.value == other.value && self.fields == other.fields
    }

    fn key(&self) -> (u32, Site, Vec<usize>) {
        (self.value.get(), self.at, self.fields.clone())
    }

    pub(super) fn copy_from(&self, value: Value, at: Site) -> Self {
        Self {
            value,
            at,
            fields: self.fields.clone(),
        }
    }
}

type Pair = [Place; 2];

pub(super) fn prove(
    shape: &Shape<'_, '_>,
    tail: &Tail,
    row: Value,
    pointer: Value,
    previous_pointer_lane: usize,
    at: Site,
) -> Result<Proof, Site> {
    let resolver = Resolver::new(shape);
    let seed = shape.pack(tail.seed(), tail.initialize()).ok_or(at)?;
    let pair = [Place::value(row, at), Place::value(pointer, at)];
    let mut missing = at;
    for (cache_lane, &value) in seed.iter().enumerate() {
        if !resolver.is_cache(value) {
            continue;
        }
        let base = carrier(tail, [cache_lane, previous_pointer_lane]);
        let mut proof = Proof {
            cache_lane,
            child_tails: BTreeSet::new(),
            writes: BTreeMap::new(),
        };
        match resolver.trace(pair.clone(), &base, &mut proof) {
            Ok(()) if !proof.writes.is_empty() => return Ok(proof),
            Ok(()) => {}
            Err(site) => missing = site,
        }
    }
    Err(missing)
}

fn carrier(tail: &Tail, lanes: [usize; 2]) -> Pair {
    lanes.map(|lane| Place::field(tail.carrier(), lane, tail.header()))
}

pub(super) struct Resolver<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    pub(super) tails: BTreeMap<u32, (u32, &'p Tail)>,
}

impl<'a, 'p> Resolver<'a, 'p> {
    pub(super) fn new(shape: &'a Shape<'a, 'p>) -> Self {
        let tails = shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .filter_map(|(id, cycle)| {
                let Loop::Tail(tail) = cycle else { return None };
                Some((tail.result().get(), (id as u32, tail)))
            })
            .collect();
        Self { shape, tails }
    }

    fn is_cache(&self, value: Value) -> bool {
        admission::LayoutDomain::UnsignedRows.row(
            self.shape.plan().values()[value.get() as usize]
                .definition()
                .body(),
        ) == Some(CompactPortKind::U32Row)
    }

    pub(super) fn resolve(&self, mut place: Place) -> Place {
        let mut visited = BTreeSet::new();
        while visited.insert(place.key()) && !self.tails.contains_key(&place.value.get()) {
            let Some(site) = self.shape.site(place.value) else {
                break;
            };
            if site == place.at || !self.shape.definition_precedes(site, place.at) {
                break;
            }
            if let Some(value) = self.shape.facts.unique_identity_copy(place.value) {
                place = place.copy_from(value, site);
            } else if let Some((frame, ordinal)) = self.shape.frame_projection(place.value) {
                place = place.copy_from(frame, site);
                place.fields.insert(0, ordinal);
            } else if let Some((&ordinal, remaining)) = place.fields.split_first()
                && let Action::LibraryCall {
                    template,
                    operands,
                    output,
                } = self.shape.action(site)
                && *output == place.value
                && matches!(template.primitive(), Primitive::CompositePack(_))
                && let Some(&value) = operands.get(ordinal)
            {
                place = Place {
                    value,
                    fields: remaining.to_vec(),
                    at: site,
                };
            } else {
                break;
            }
        }
        place
    }

    fn trace(&self, pair: Pair, base: &Pair, proof: &mut Proof) -> Result<(), Site> {
        let shape = self.shape;
        let mut pending = vec![pair];
        let mut visited = BTreeSet::new();
        while let Some(pair) = pending.pop() {
            let [row, pointer] = pair.map(|place| self.resolve(place));
            if row.same(&base[0]) && pointer.same(&base[1]) {
                continue;
            }
            if !visited.insert([row.key(), pointer.key()]) {
                // A pair reached by multiple branch alternatives has already
                // been scheduled. Only the explicit Tail proof cuts cycles.
                continue;
            }
            if row.value == pointer.value {
                if let Some(&(id, child)) = self.tails.get(&row.value.get()) {
                    let [row_field] = row.fields.as_slice() else {
                        return Err(row.at);
                    };
                    let [pointer_field] = pointer.fields.as_slice() else {
                        return Err(pointer.at);
                    };
                    if !shape.definition_precedes(child.exit(), row.at)
                        || !shape.definition_precedes(child.exit(), pointer.at)
                    {
                        return Err(child.exit());
                    }
                    let seed = self.child(id, child, [*row_field, *pointer_field], base, proof)?;
                    pending.push(seed);
                    continue;
                }
                if let Some(values) = self.alternatives(&row, &pointer) {
                    pending.extend(values);
                    continue;
                }
            }
            if let Some(alternatives) = self.parallel_choices(&row, &pointer) {
                pending.extend(alternatives);
                continue;
            }
            if !row.fields.is_empty() || !pointer.fields.is_empty() {
                return Err(row.at);
            }
            let site = shape.site(row.value).ok_or(row.at)?;
            let (advance, &[first, second]) = shape
                .primitive(pointer.value, Op::U64WrappingAdd)
                .or_else(|| shape.primitive(pointer.value, Op::U64Add))
                .ok_or(pointer.at)?
            else {
                return Err(pointer.at);
            };
            if !shape.definition_precedes(site, row.at)
                || !shape.definition_precedes(advance, pointer.at)
            {
                return Err(site);
            }
            let previous_pointer = if shape.u64(second) == Some(1) {
                first
            } else {
                second
            };
            if !shape.plus_one(&[first, second], previous_pointer) {
                return Err(advance);
            }
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = shape.action(site)
            else {
                return Err(site);
            };
            let &[old_row, word, selector] = operands.as_ref() else {
                return Err(site);
            };
            let (index, args) = shape
                .primitive(selector, Op::U64WrappingAdd)
                .or_else(|| shape.primitive(selector, Op::U64Add))
                .ok_or(site)?;
            let normalized_pointer = self.resolve(Place::value(previous_pointer, advance));
            let same_index = args.len() == 2
                && args.iter().any(|&arg| {
                    shape.plus_one(args, arg)
                        && self
                            .resolve(Place::value(arg, index))
                            .same(&normalized_pointer)
                });
            if template.primitive() != Primitive::MatrixIndexedReplace
                || *output != row.value
                || !self.is_cache(row.value)
                || !same_index
                || !shape.definition_precedes(index, site)
            {
                return Err(site);
            }
            let length = self.entry_length(word, site).ok_or(site)?;
            proof.writes.insert(
                site,
                Write {
                    pointer: pointer.value,
                    selector,
                    word,
                    length,
                },
            );
            pending.push([Place::value(old_row, site), normalized_pointer]);
        }
        Ok(())
    }

    pub(super) fn copies(&self, value: &Place) -> Option<Vec<Place>> {
        let shape = self.shape;
        let defs = shape.facts.definition_sites(value.value.get()).ok()?;
        if defs.len() < 2 {
            return None;
        }
        let sites = defs
            .iter()
            .map(|def| def.site())
            .collect::<Option<Vec<_>>>()?;
        // A completed branch join can be consumed in a nested
        // collection. Check both alternatives in the defining activation
        // so the inner cursor's entry does not hide the outer definitions.
        let use_scope = shape.scope(value.at);
        let owner = shape.scope(sites[0]);
        let scope = if shape.facts.lexical_ancestor(owner, use_scope)
            && sites.iter().all(|&site| shape.scope(site) == owner)
        {
            owner
        } else {
            use_scope
        };
        if sites.contains(&value.at)
            || !shape.current_precedes(&sites, value.at, scope)
        {
            return None;
        }
        sites
            .into_iter()
            .map(|site| {
                let Action::Scalar(Scalar::Copy { source, output }) = shape.action(site) else {
                    return None;
                };
                (*output == value.value).then_some(value.copy_from(*source, site))
            })
            .collect()
    }

    fn alternatives(&self, row: &Place, pointer: &Place) -> Option<Vec<Pair>> {
        let producer_rows = self.copies(row)?;
        let producer_pointers = self.copies(pointer)?;
        producer_rows
            .into_iter()
            .zip(producer_pointers)
            .map(|(row, pointer)| {
                (row.at == pointer.at && row.value == pointer.value).then_some([row, pointer])
            })
            .collect()
    }

    fn parallel_choices(&self, row: &Place, pointer: &Place) -> Option<[Pair; 2]> {
        let shape = self.shape;
        let (row_guard, row_test, [row_true, row_false]) =
            shape.boolean_selection(row.value, row.at)?;
        let (pointer_guard, pointer_test, [pointer_true, pointer_false]) =
            shape.boolean_selection(pointer.value, pointer.at)?;
        if row_test == pointer_test {
            if row_guard != pointer_guard
                && !self.invariant_operands(&[row_test], row_guard, pointer_guard)
            {
                return None;
            }
        } else {
            let (row_at, row_args) = shape.primitive(row_test, Op::U64Gt)?;
            let (pointer_at, pointer_args) = shape.primitive(pointer_test, Op::U64Gt)?;
            if row_args != pointer_args
                || !self.invariant_operands(row_args, row_at, pointer_at)
                || !shape.definition_precedes(row_at, row_guard)
                || !shape.definition_precedes(pointer_at, pointer_guard)
            {
                return None;
            }
        }
        let row_arms = shape.values_selected_by(row.value, row_test, row.at)?.1;
        let pointer_arms = shape
            .values_selected_by(pointer.value, pointer_test, pointer.at)?
            .1;
        let [(a, row_true_at), (b, row_false_at)] = row_arms;
        let [(c, pointer_true_at), (d, pointer_false_at)] = pointer_arms;
        (a == row_true && b == row_false && c == pointer_true && d == pointer_false).then_some([
            [
                row.copy_from(a, row_true_at),
                pointer.copy_from(c, pointer_true_at),
            ],
            [
                row.copy_from(b, row_false_at),
                pointer.copy_from(d, pointer_false_at),
            ],
        ])
    }

    fn invariant_operands(&self, args: &[Value], first: Site, second: Site) -> bool {
        let shape = self.shape;
        let scope = shape.scope(first);
        if scope != shape.scope(second) {
            return false;
        }
        let (earlier, later) = if shape.current_precedes(&[first], second, scope) {
            (first, second)
        } else if shape.current_precedes(&[second], first, scope) {
            (second, first)
        } else {
            return false;
        };
        let mut definitions = BTreeSet::new();
        for &arg in args {
            if shape.u64(arg).is_some() || shape.boolean(arg).is_some() {
                continue;
            }
            let Ok(defs) = shape.facts.definition_sites(arg.get()) else {
                return false;
            };
            let Some(sites) = defs
                .iter()
                .map(|def| def.site())
                .collect::<Option<Vec<_>>>()
            else {
                return false;
            };
            if !shape.current_precedes(&sites, earlier, scope) {
                return false;
            }
            definitions.extend(sites);
        }
        let mut pending = vec![earlier];
        let mut visited = BTreeSet::new();
        while let Some(site) = pending.pop() {
            if site == later || !visited.insert(site) {
                continue;
            }
            if definitions.contains(&site) {
                return false;
            }
            let Ok(successors) = shape.facts.successors(site) else {
                return false;
            };
            pending.extend(successors.into_iter().flatten().filter(|&next| {
                shape.facts.lexical_ancestor(scope, shape.scope(next))
                    && !shape.is_backedge(site, next)
            }));
        }
        true
    }

    fn child(
        &self,
        id: u32,
        tail: &Tail,
        output: [usize; 2],
        parent_base: &Pair,
        proof: &mut Proof,
    ) -> Result<Pair, Site> {
        let shape = self.shape;
        let fail = tail.header();
        shape.tail_geometry(id, tail).ok_or(fail)?;
        let seed = shape.pack(tail.seed(), tail.initialize()).ok_or(fail)?;
        // A write chain starts at one input row and one cursor. Prove both
        // the carried and returned pair relative to that exact carrier.
        let mut missing = fail;
        for (row, &cached) in seed
            .iter()
            .enumerate()
            .filter(|&(_, &value)| self.is_cache(value))
        {
            for (ptr, &pointer) in seed
                .iter()
                .enumerate()
                .filter(|&(_, &value)| shape.kind(value) == Some(Kind::U64))
            {
                let start = [cached, pointer].map(|value| Place::value(value, tail.initialize()));
                let mut candidate = Proof {
                    cache_lane: proof.cache_lane,
                    child_tails: BTreeSet::new(),
                    writes: BTreeMap::new(),
                };
                if self
                    .trace(start.clone(), parent_base, &mut candidate)
                    .is_err()
                {
                    continue;
                }
                let lanes = [row, ptr];
                let base = carrier(tail, lanes);
                let next = lanes.map(|lane| Place::field(tail.next(), lane, tail.latch()));
                let returned =
                    output.map(|lane| Place::field(tail.returned(), lane, tail.finish()));
                match self
                    .trace(next, &base, &mut candidate)
                    .and_then(|_| self.trace(returned, &base, &mut candidate))
                {
                    Ok(()) => {
                        proof.child_tails.insert(id);
                        proof.child_tails.extend(candidate.child_tails);
                        proof.writes.extend(candidate.writes);
                        return Ok(start);
                    }
                    Err(site) => missing = site,
                }
            }
        }
        Err(missing)
    }

    fn entry_length(&self, word: Value, write: Site) -> Option<Value> {
        let shape = self.shape;
        let (narrow, &[widened]) = shape.primitive(word, Op::U64ToU32)? else {
            return None;
        };
        let widened = if let Some((at, &[inner, mask])) = shape.primitive(widened, Op::U64BitAnd) {
            if shape.u64(mask)? & u64::from(u32::MAX) != u64::from(u32::MAX)
                || !shape.definition_precedes(at, narrow)
            {
                return None;
            }
            inner
        } else {
            widened
        };
        let (packed, &[low, high]) = shape.primitive(widened, Op::U64BitOr)? else {
            return None;
        };
        let (masked, &[length, mask]) = shape.primitive(low, Op::U64BitAnd)? else {
            return None;
        };
        let (shifted, &[_, shift]) = shape.primitive(high, Op::U64ShlWrap)? else {
            return None;
        };
        (shape.u64(mask) == Some(u64::from(u16::MAX))
            && shape.u64(shift) == Some(u64::from(u16::BITS))
            && [masked, shifted]
                .iter()
                .all(|&at| shape.definition_precedes(at, packed))
            && shape.definition_precedes(packed, narrow)
            && shape.definition_precedes(narrow, write))
        .then_some(length)
    }
}
