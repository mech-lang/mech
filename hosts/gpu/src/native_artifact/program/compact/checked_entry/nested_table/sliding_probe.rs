//! A sliding query either carries a short match, reports no distance,
//! or selects a complete extension. The same length/distance pair
//! must reach the latch and the terminal result.
use super::super::super::{Missing, latest_write::Resolver, match_blocks};
use super::*;

#[derive(Serialize)]
pub(in super::super::super) struct Probe {
    pub(in super::super) search: u32,
    pub(in super::super) position: Value,
    pub(in super::super) word: Value,
    pub(in super::super) cursor: Value,
    pub(in super::super) extension: u32,
    pub(in super::super) cap: Value,
    pub(super) minimum: u64,
    pub(super) maximum: u64,
    pub(in super::super) frame: Value,
    pub(in super::super) selected: Value,
    pub(in super::super) order: Site,
}

pub(in super::super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    routes: &BTreeMap<u32, Result<Route, Missing>>,
) -> BTreeMap<u32, Result<Probe, Missing>> {
    let shape = rows.shape;
    let check = Check {
        shape,
        rows,
        guards,
    };
    let resolver = Resolver::new(shape);
    routes
        .iter()
        .filter_map(|(&seek, proof)| Some((seek, proof.as_ref().ok()?)))
        .flat_map(|(seek, route)| route.scopes.iter().map(move |s| (seek, route, s.source)))
        .map(|(seek, route, scope)| (scope, check.packet(&resolver, route, seek, scope)))
        .collect()
}

impl Check<'_, '_> {
    fn packet(
        &self,
        resolver: &Resolver<'_, '_>,
        route: &Route,
        seek: u32,
        parent: u32,
    ) -> Result<Probe, Missing> {
        let shape = self.shape;
        let bad = (
            route.gate.branch,
            "match distance and length must be selected from the same live window",
        );
        let outer = self.tail(parent).ok_or(bad)?;
        let seed = shape.pack(outer.seed(), outer.initialize()).ok_or(bad)?;
        let prepared = seed.len() == 13;
        let fixed = if parent == seek {
            route.reserve != 0
        } else {
            prepared
        };
        let next = shape.pack(outer.next(), outer.latch()).ok_or(bad)?;
        let (search, body) = shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .find_map(|(i, cycle)| {
                let Loop::Tail(t) = cycle else { return None };
                (t.parent() == Some(parent)
                    && matches!(shape.pack(t.seed(), t.initialize())?.len(), 9 | 11))
                .then_some((i as u32, t))
            })
            .ok_or(bad)?;
        let init = body.initialize();
        let lanes = shape.pack(body.seed(), init).ok_or(bad)?;
        let position = lanes[2];
        let (cursor, word, used) = if parent == seek {
            if position != route.cursor {
                return Err(bad);
            }
            (position, route.word, outer.finish())
        } else {
            let [cursor, one] = binary(shape, position, Op::U64Add, init).ok_or(bad)?;
            if shape.lane(outer.carrier(), cursor) != Some(7) || shape.u64(one) != Some(1) {
                return Err(bad);
            }
            let &[.., length, distance] = next else {
                return Err(bad);
            };
            if prepared {
                let word = pair(shape, length, distance, outer.latch()).ok_or(bad)?;
                (cursor, word, outer.latch())
            } else {
                let (record, 3) = project(shape, length).ok_or(bad)? else {
                    return Err(bad);
                };
                if project(shape, distance) != Some((record, 4)) {
                    return Err(bad);
                }
                let arms = self
                    .rows
                    .sources_until(
                        Place::value(record, shape.site(length).ok_or(bad)?),
                        |p| shape.pack(p.value, p.at).is_some(),
                        |_| Some(()),
                    )
                    .ok_or(bad)?;
                let mut selected = None;
                for arm in arms {
                    if !arm.fields.is_empty() {
                        return Err(bad);
                    }
                    let &[_, _, _, n, d] = shape.pack(arm.value, arm.at).ok_or(bad)? else {
                        return Err(bad);
                    };
                    if shape.u64(d) == Some(0) {
                        continue;
                    }
                    let word = pair(shape, n, d, arm.at).ok_or(bad)?;
                    if selected.replace((word, arm.at)).is_some() {
                        return Err(bad);
                    }
                }
                let (word, used) = selected.ok_or(bad)?;
                (cursor, word, used)
            }
        };
        let bad = (
            init,
            "short matches require a live distance and a positive width covered by the input guard",
        );
        let (_, test, [(short_width, _), _]) =
            shape.conditional_copies(lanes[6], init).ok_or(bad)?;
        let [short, zero] = binary(shape, test, Op::U64Ne, init).ok_or(bad)?;
        // A nonzero distance carries either this width or the result of
        // the extension. Its initial prefix is also the minimum space
        // guaranteed on the clipped path.
        let minimum = shape.u64(short_width).ok_or(bad)?;
        let prefix = u64::from(u32::BITS / u8::BITS);
        if !(1..=prefix).contains(&minimum)
            || shape.u64(zero) != Some(0)
            || short != lanes[7]
            || self
                .guards
                .ceiling(self.rows, short, init)
                .is_none_or(|n| n > u64::from(u16::MAX))
        {
            return Err(bad);
        }
        let (extension, cap, frame, selected, order) =
            self.extension(resolver, search, body).ok_or((
                init,
                "search must retain its previous match or replace both fields by a longer prefix",
            ))?;
        let maximum = if fixed {
            route.reserve
        } else {
            shape.clipped_limit(cap, Some(parent), init).ok_or(bad)?.1
        };
        if !(prefix..=(u64::MAX >> u16::BITS)).contains(&maximum) {
            return Err(bad);
        }
        let eligible = |at| {
            if fixed {
                if shape.u64(cap) != Some(maximum) {
                    return false;
                }
                return parent != seek
                    || self.guards.within(Some(parent)).any(|g| {
                        g.strict
                            && g.lower == route.cursor
                            && g.upper == route.limit
                            && g.reaches(shape, at)
                    });
            }
            let Some((available, max, clip)) = shape.clipped_limit(cap, Some(parent), at) else {
                return false;
            };
            let Some([end, pos]) = binary(shape, available, Op::U64WrappingSub, clip)
                .or_else(|| binary(shape, available, Op::U64Sub, clip))
            else {
                return false;
            };
            if max != maximum
                || pos != position
                || shape
                    .row_origin(end, clip, |v, _| v == route.extent)
                    .is_none()
            {
                return false;
            }
            if parent == seek
                && !self.guards.within(Some(parent)).any(|g| {
                    g.strict
                        && g.lower == route.cursor
                        && g.upper == route.limit
                        && g.reaches(shape, at)
                })
            {
                return false;
            }
            self.guards
                .within(Some(parent))
                .any(|g| g.minimum(shape, cap).is_some_and(|n| n >= prefix) && g.reaches(shape, at))
        };
        if !eligible(init) {
            return Err((init, "match extension requires a current remaining span"));
        }
        let alternatives = self
            .rows
            .sources_until(
                Place::value(word, used),
                |p| p.value == body.result(),
                |_| Some(()),
            )
            .ok_or(bad)?;
        let mut found = false;
        for arm in alternatives {
            if !arm.fields.is_empty() {
                return Err(bad);
            }
            if arm.value == body.result() {
                if !shape.definition_precedes(body.exit(), arm.at) {
                    return Err(bad);
                }
                found = true;
            } else if shape.u64(arm.value) != Some(0) {
                if let Some([_, bits]) = binary(shape, arm.value, Op::U64ShlWrap, arm.at) {
                    if shape.u64(bits) != Some(16) {
                        return Err(bad);
                    }
                    continue;
                }
                let [n, d] = binary(shape, arm.value, Op::U64BitOr, arm.at).ok_or(bad)?;
                let [length, bits] = binary(shape, n, Op::U64ShlWrap, arm.at).ok_or(bad)?;
                if d != short
                    || shape.u64(bits) != Some(16)
                    || length != lanes[6]
                    || !eligible(arm.at)
                {
                    return Err(bad);
                }
            }
        }
        if !found {
            return Err(bad);
        }
        Ok(Probe {
            minimum,
            maximum,
            search,
            cursor,
            position,
            word,
            extension,
            cap,
            frame,
            selected,
            order,
        })
    }

    fn extension(
        &self,
        resolver: &Resolver<'_, '_>,
        id: u32,
        body: &Tail,
    ) -> Option<(u32, Value, Value, Value, Site)> {
        let shape = self.shape;
        let latch = body.latch();
        let finish = body.finish();
        shape.tail_geometry(id, body)?;
        let seed = shape.pack(body.seed(), body.initialize())?;
        let next = shape.pack(body.next(), latch)?;
        if next.len() != seed.len() || !shape.invariant_lane(body, 2) {
            return None;
        }
        let (frame, 0) = shape.scalar_record_field(next[6])? else {
            return None;
        };
        let value = shape.packed_source(body.returned(), finish);
        let [high, low] = binary(shape, value, Op::U64BitOr, finish)?;
        let [width, by] = binary(shape, high, Op::U64ShlWrap, finish)?;
        if shape.u64(by)? != 16
            || shape.scalar_record_field(low) != Some((frame, 1))
            || shape.scalar_record_field(width) != Some((frame, 0))
            || shape.scalar_record_field(next[7]) != Some((frame, 1))
        {
            return None;
        }
        let (_, _, [(hit, at), (miss, used)]) =
            shape.conditional_copies(frame, shape.site(next[6])?)?;
        let &[old, prior, _] = shape.pack(miss, used)? else {
            return None;
        };
        let &[result, distance, _] = shape.pack(hit, at)? else {
            return None;
        };
        let (order, test, [(extended, site), (kept, _)]) = shape.conditional_copies(result, at)?;
        let (_, [(selected, where_selected), (saved, _)]) =
            shape.values_selected_by(distance, test, at)?;
        if [old, prior] != [kept, saved]
            || shape.lane(body.carrier(), old) != Some(6)
            || shape.lane(body.carrier(), prior) != Some(7)
            || binary(shape, test, Op::U64Gt, order)? != [extended, old]
        {
            return None;
        }
        let [_, mask] = binary(shape, selected, Op::U64BitAnd, where_selected)?;
        if shape.u64(mask)? != u64::from(u16::MAX) {
            return None;
        }
        let &(extension, child) = resolver.tails.get(&extended.get())?;
        let init = child.initialize();
        let &[_, position, _, four, maximum] = shape.pack(child.seed(), init)? else {
            return None;
        };
        if shape.u64(four)? != u64::from(u32::BITS / u8::BITS)
            || position != next[2]
            || child.parent() != Some(id)
            || !shape.definition_precedes(child.exit(), site)
        {
            return None;
        }
        let cap = if seed.len() == 9 {
            maximum
        } else {
            if shape.lane(body.carrier(), maximum) != Some(8) || !shape.invariant_lane(body, 8) {
                return None;
            }
            seed[8]
        };
        match_blocks::extend_words(shape, resolver, extension, child)?;
        Some((extension, cap, frame, selected, order))
    }
}

pub(super) fn pair(
    shape: &Shape<'_, '_>,
    length: Value,
    distance: Value,
    at: Site,
) -> Option<Value> {
    let [high, bits] = binary(shape, length, Op::U64ShrWrap, at)?;
    let [low, mask] = binary(shape, distance, Op::U64BitAnd, at)?;
    (high == low && shape.u64(bits)? == u64::from(u16::BITS) && shape.u64(mask)? == u64::from(u16::MAX)).then_some(high)
}
