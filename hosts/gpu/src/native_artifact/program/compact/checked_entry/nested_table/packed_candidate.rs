//! A live candidate's low word stores the length above an eleven-bit
//! inverse distance. A zero high word cannot win after the score penalty.
use super::*;
use history::offset;

pub(super) struct Origin {
    pub(super) id: u32,
    pub(super) position: Value,
    pub(super) limit: Value,
    pub(super) delta: u64,
    pub(super) history: Place,
    pub(super) look: Option<Value>,
}

// A guarded zero low field establishes this many equal whole bytes.
// A non-contiguous mask proves no equality above its first hole.
fn equal_bytes(mask: u64) -> Option<u64> {
    let n = mask.trailing_ones() / u8::BITS;
    (n != 0).then_some(u64::from(n))
}

#[derive(Serialize)]
pub(super) struct Probe {
    pub(super) minimum: u64,
    pub(super) maximum: u64,
    pub(super) site: Site,
    pub(super) delta: u64,
    scope: u32,
    prior: Value,
    guard: Site,
    extension: u32,
    width: Value,
    // The packed lookahead obtains both keys from the leading word.
    lead: Option<(Value, Site)>,
}

pub(super) struct Reads<'a, 'p, 'o> {
    pub(super) shape: &'a Shape<'a, 'p>,
    pub(super) input: RowExtent,
    pub(super) actions: &'o mut BTreeMap<Site, ActionProof>,
}

impl Check<'_, '_> {
    pub(super) fn candidates(
        &self,
        origin: Origin,
        start: Place,
        probes: &mut Vec<Probe>,
    ) -> Result<(), Missing> {
        let shape = self.shape();
        let bad = (
            start.at,
            "short choices require priced words or zero-score fallbacks",
        );
        let before = probes.len();
        for place in self.leaves(start).ok_or(bad)? {
            if !place.fields.is_empty() {
                return Err((place.at, bad.1));
            }
            if shape.u64(place.value).is_some_and(|n| n <= u32::MAX.into()) {
                continue;
            }
            let at = place.at;
            let bad = (
                at,
                "short candidate lost its score, length or inverse distance",
            );
            let [high, word] = binary(shape, place.value, Op::U64BitOr, at).ok_or(bad)?;
            let site = shape.site(place.value).ok_or(bad)?;
            let [_, shift] = binary(shape, high, Op::U64ShlWrap, at).ok_or(bad)?;
            let [width, low] = binary(shape, word, Op::U64BitOr, at).ok_or(bad)?;
            let [length, eleven] = binary(shape, width, Op::U64ShlWrap, at).ok_or(bad)?;
            let [base, distance] = binary(shape, low, Op::U64WrappingSub, at).ok_or(bad)?;
            let [one_based, previous] =
                binary(shape, distance, Op::U64WrappingSub, at).ok_or(bad)?;
            let position =
                super::super::super::huffman_tree::add_left(shape, one_based, 1, at).ok_or(bad)?;
            if [shift, eleven, base].map(|v| shape.u64(v)) != [32, 11, 2047].map(Some)
                || offset(shape, position, origin.position, at) != Some(origin.delta)
                || shape.scope(site) != Some(origin.id)
                || !self.guards.within(Some(origin.id)).any(|g| {
                    g.minimum(shape, length).is_some_and(|n| n > 0) && g.reaches(shape, site)
                })
            {
                return Err(bad);
            }
            // The score comparison is independent of the particular
            // table entry. Only a positive score can select this word.
            let bad = (
                site,
                "short comparison must extend its own clipped prefix or return zero",
            );
            let leaves = self
                .rows
                .sources_until(
                    Place::value(length, site),
                    |p| {
                        p.fields.is_empty()
                            && (self.resolver.tails.contains_key(&p.value.get())
                                || self.prefix(p.value, p.at).is_some())
                    },
                    |_| Some(()),
                )
                .ok_or(bad)?;
            let mut extended = None;
            for leaf in &leaves {
                if !leaf.fields.is_empty() {
                    return Err(bad);
                }
                if let Some(&(id, body)) = self.resolver.tails.get(&leaf.value.get()) {
                    if extended.replace((id, body)).is_some()
                        || body.parent() != Some(origin.id)
                        || !shape.definition_precedes(body.exit(), leaf.at)
                    {
                        return Err(bad);
                    }
                }
            }
            let (extension, body) = extended.ok_or(bad)?;
            let init = body.initialize();
            let &[_, pos, prior, first, cap] = shape.pack(body.seed(), init).ok_or(bad)? else {
                return Err(bad);
            };
            let [node, one] = binary(shape, prior, Op::U64WrappingSub, init).ok_or(bad)?;
            if pos != position
                || node != previous
                || shape.u64(one) != Some(1)
                || leaves.iter().any(|leaf| {
                    leaf.value != body.result()
                        && leaf.value != first
                        && shape.u64(leaf.value) != Some(0)
                })
            {
                return Err(bad);
            }
            match_blocks::extend_words(shape, &self.resolver, extension, body)
                .ok_or((init, "invalid short word or byte extension"))?;
            let (width, equal) = self
                .prefix(first, init)
                .ok_or((init, "short match needs a nonempty equal prefix"))?;
            let prior_site = shape.site(prior).ok_or(bad)?;
            let guard = self
                .guards
                .within(Some(origin.id))
                .find(|g| {
                    g.taken
                        && g.minimum(shape, previous).is_some_and(|n| n > 0)
                        && g.reaches(shape, prior_site)
                })
                .ok_or((prior_site, "short predecessor can be zero"))?
                .branch;
            self.predecessor(
                previous,
                prior_site,
                &origin.history,
                origin.position,
                origin.delta,
            )
            .ok_or((prior_site, "predecessor can refer to a future head"))?;
            if let Some(look) = origin.look {
                self.edge(origin.id, look, true, prior_site).ok_or(bad)?;
            }
            let (lead, maximum, readable) = self
                .width(&origin, position, cap, width, prior_site, init)
                .ok_or((
                    prior_site,
                    "the selected width or extension cap exceeds the readable suffix",
                ))?;
            probes.push(Probe {
                minimum: equal.min(readable),
                maximum,
                site,
                scope: origin.id,
                delta: origin.delta,
                guard,
                prior,
                extension,
                width,
                lead,
            });
        }
        if probes.len() == before {
            return Err(bad);
        }
        Ok(())
    }

    fn prefix(&self, first: Value, at: Site) -> Option<(Value, u64)> {
        let shape = self.shape();
        let (choice, test, [width, bytes]) = shape.boolean_selection(first, at)?;
        if binary(shape, test, Op::U64Lt, choice) != Some([width, bytes]) {
            return None;
        }
        let [zeros, shift] = binary(shape, bytes, Op::U64ShrWrap, choice)?;
        let &[difference] = scalar(shape, zeros, Op::U64Ctz, choice)? else {
            return None;
        };
        if shape.u64(shift) != Some(u64::from(u8::BITS.ilog2())) {
            return None;
        }
        branches(shape, shape.scope(choice)?).find_map(|(guard, condition)| {
            let [prefix, zero] = binary(shape, condition, Op::U64Eq, guard)?;
            let [word, mask] = binary(shape, prefix, Op::U64BitAnd, guard)?;
            (shape.u64(zero) == Some(0)
                && word == difference
                && shape.true_edge_precedes(guard, choice))
            .then_some((width, equal_bytes(shape.u64(mask)?)?))
        })
    }

    fn width(
        &self,
        source: &Origin,
        pos: Value,
        cap: Value,
        width: Value,
        at: Site,
        init: Site,
    ) -> Option<(Option<(Value, Site)>, u64, u64)> {
        let shape = self.shape();
        let minimum = |v, used| {
            let (guard, test, pair) = shape.boolean_selection(v, used)?;
            (binary(shape, test, Op::U64Lt, guard) == Some(pair)).then_some(pair)
        };
        let (available, maximum) = if let Some([bound, room]) = minimum(cap, init) {
            if !(8..(1 << 9)).contains(&shape.u64(bound)?) {
                return None;
            }
            (room, shape.u64(bound)?)
        } else {
            // The short branch must be below the wide threshold.
            self.guards.within(Some(source.id)).find(|g| {
                g.lower == cap && g.strict && shape.u64(g.upper) == Some(8) && g.reaches(shape, at)
            })?;
            (cap, 7)
        };
        if binary(shape, available, Op::U64Sub, init) == Some([source.limit, pos]) {
            if !matches!(source.delta, 1 | 2) || shape.u64(width) != Some(9 - source.delta) {
                return None;
            }
            let guard = self.guards.within(Some(source.id)).find_map(|g| {
                let [end, base] = binary(shape, g.upper, Op::U64Sub, g.comparison)?;
                (end == source.limit
                    && add_is(shape, base, source.position, 1, g.comparison)
                    && g.minimum(shape, g.upper)? >= 9
                    && g.reaches(shape, at)
                    && self
                        .edge(source.id, source.look?, true, g.comparison)
                        .is_some())
                .then_some((base, g.branch))
            })?;
            return Some((Some(guard), maximum, shape.u64(width)?));
        }
        let (split, test, [(zero, _), (sub, used)]) = shape.conditional_copies(available, at)?;
        if binary(shape, test, Op::U64Lt, split) != Some([source.limit, pos])
            || shape.u64(zero) != Some(0)
            || binary(shape, sub, Op::U64Sub, used) != Some([source.limit, pos])
        {
            return None;
        }
        let required = |n| {
            self.guards.within(Some(source.id)).find(|g| {
                g.minimum(shape, available).is_some_and(|m| m >= n) && g.reaches(shape, at)
            })
        };
        let readable = if shape.u64(width) == Some(8) {
            required(8)?;
            8
        } else {
            let (guard, test, [(wide, _), (small, used)]) =
                shape.conditional_copies(width, init)?;
            let [room, eight] = binary(shape, test, Op::U64Ge, guard)?;
            let [rest, four] = minimum(small, used)?;
            let threshold = shape.u64(eight)?;
            let narrow = shape.u64(four)?;
            if [room, rest] != [available; 2]
                || shape.u64(wide)? != threshold
                || !(1..=size_of::<u64>() as u64).contains(&threshold)
                || !(1..=threshold).contains(&narrow)
            {
                return None;
            }
            let room = self
                .guards
                .within(Some(source.id))
                .filter(|g| g.reaches(shape, at))
                .filter_map(|g| g.minimum(shape, available))
                .max()?;
            room.min(narrow)
        };
        (readable > 0).then_some((None, maximum, readable))
    }

    /// A match selected after the seek can start zero, one or two
    /// bytes later. Its start has already been proved inside the same
    /// input. Count only the bytes preceding that exact start.
    pub(super) fn tally(
        &self,
        out: &mut Reads<'_, '_, '_>,
        parent: u32,
        public: Value,
        position: Value,
        chosen: Value,
        found: Value,
    ) -> Option<()> {
        let shape = out.shape;
        let mut candidates =
            shape
                .plan()
                .iterations()
                .iter()
                .enumerate()
                .filter_map(|(i, cycle)| {
                    let Loop::Tail(gap) = cycle else { return None };
                    if gap.parent() != Some(parent) {
                        return None;
                    }
                    let init = gap.initialize();
                    let &[input, _, start, end] = shape.pack(gap.seed(), init)? else {
                        return None;
                    };
                    (shape.scalar_record_field(end) == Some((chosen, 1))
                        && start == position
                        && shape.borrowed_row(input, init) == Some(public)
                        && self.edge(parent, found, true, init).is_some())
                    .then_some((i as u32, gap))
                });
        let (id, gap) = candidates.next()?;
        if candidates.next().is_some() {
            return None;
        }
        shape.tail_geometry(id, gap)?;
        let (rank, limit) = shape.rank_guard(id, gap)?;
        let &[input, _, next, _] = shape.pack(gap.next(), gap.latch())? else {
            return None;
        };
        if shape.lane(gap.carrier(), rank) != Some(2)
            || shape.lane(gap.carrier(), limit) != Some(3)
            || !shape.invariant_lane(gap, 0)
            || !shape.invariant_lane(gap, 3)
            || !add_is(shape, next, rank, 1, gap.latch())
        {
            return None;
        }
        let gate = branches(shape, id).find_map(|(site, test)| {
            (binary(shape, test, Op::U64Lt, site) == Some([rank, limit])
                && shape.true_edge_precedes(site, gap.latch()))
            .then_some(site)
        })?;
        for (index, block) in shape.plan().blocks().iter().enumerate() {
            if block.iteration() != Some(id) {
                continue;
            }
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                continue;
            };
            if template.primitive() != Primitive::MatrixScalarAccess
                || shape.kind(*output) != Some(Kind::U8)
            {
                continue;
            }
            let &[source, selector] = operands.as_ref() else {
                return None;
            };
            let at = index as Site;
            if source != input
                || !shape.true_edge_precedes(gate, at)
                || !add_is(shape, selector, rank, 1, at)
            {
                return None;
            }
            let row = RowFact {
                row: RowVersion { value: source, at },
                kind: CompactPortKind::U8,
                extent: out.input,
            };
            out.actions.insert(
                at,
                ActionProof::Read {
                    row,
                    selector,
                    result: RowVersion { value: *output, at },
                    length_guard: None,
                },
            );
        }
        Some(())
    }

    pub(super) fn reads(
        &self,
        out: &mut Reads<'_, '_, '_>,
        probes: &[Probe],
        public: Value,
        id: u32,
        seek: u32,
    ) -> Result<(), Missing> {
        let shape = out.shape;
        for (index, block) in shape.plan().blocks().iter().enumerate() {
            let Some(scope) = block.iteration() else {
                continue;
            };
            if scope != id && scope != seek {
                continue;
            }
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                continue;
            };
            if template.primitive() != Primitive::MatrixScalarAccess
                || shape.kind(*output) != Some(Kind::U8)
            {
                continue;
            }
            let &[row, selector] = operands.as_ref() else {
                continue;
            };
            let at = index as Site;
            let found = probes.iter().filter(|p| p.scope == scope).find_map(|p| {
                if let Some((lead, gate)) = p.lead
                    && let Some(offset) = repeat_scan::offset(shape, selector, lead, at)
                    && (1..=8).contains(&offset)
                    && shape.true_edge_precedes(gate, at)
                {
                    return Some(gate);
                }
                let offset = repeat_scan::offset(shape, selector, p.prior, at)?;
                if !(1..=8).contains(&offset) || !shape.true_edge_precedes(p.guard, at) {
                    return None;
                }
                if offset <= p.minimum || shape.u64(p.width).is_some() {
                    return Some(p.guard);
                }
                self.guards
                    .within(Some(scope))
                    .find(|g| {
                        g.minimum(shape, p.width).is_some_and(|m| m >= offset)
                            && g.reaches(shape, at)
                    })
                    .map(|g| g.branch)
            });
            let Some(_) = found else { continue };
            if shape.borrowed_row(row, at) != Some(public) {
                return Err((at, "short comparison changed its input loan"));
            }
            let row = RowFact {
                row: RowVersion { value: row, at },
                kind: CompactPortKind::U8,
                extent: out.input,
            };
            out.actions.insert(
                at,
                ActionProof::Read {
                    row,
                    result: RowVersion { value: *output, at },
                    selector,
                    length_guard: None,
                },
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::equal_bytes;

    #[test]
    fn only_complete_low_bytes_prove_equal_prefixes() {
        assert_eq!(equal_bytes(0), None);
        assert_eq!(equal_bytes(0xffff_ff7f), None);
        assert_eq!(equal_bytes(0xff00_ffff), Some(2));
        assert_eq!(equal_bytes(0x0fff_ffff_ffff), Some(5));
        assert_eq!(equal_bytes(u64::MAX), Some(8));
    }
}
