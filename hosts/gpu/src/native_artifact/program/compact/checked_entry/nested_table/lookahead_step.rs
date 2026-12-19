//! Carry the seek result through lookahead, the skipped keys and the
//! single token selected for this invocation.
use super::*;
use candidate::Origin;

impl Check<'_, '_> {
    pub(super) fn seek(
        &self,
        id: u32,
        body: &Tail,
        rank: Value,
        threshold: u64,
    ) -> Result<Vec<Probe>, Missing> {
        let shape = self.shape();
        let latch = body.latch();
        let bad = (
            latch,
            "short seek must advance one position only inside the remaining input",
        );
        shape.tail_geometry(id, body).ok_or(bad)?;
        let &[_, history, after, limit] = shape.pack(body.next(), latch).ok_or(bad)? else {
            return Err(bad);
        };
        let &[returned, word, position] = shape.pack(body.returned(), body.finish()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let (step, 0) = project(shape, history).ok_or(bad)? else {
            return Err(bad);
        };
        if rank != position
            || shape.lane(body.carrier(), rank) != Some(2)
            || !shape.invariant_lane(body, 0)
            || !shape.invariant_lane(body, 3)
            || !add_is(shape, after, rank, 1, latch)
            || project(shape, returned) != Some((step, 0))
            || project(shape, word) != Some((step, 1))
        {
            return Err(bad);
        }
        let (gate, live, [_, (absent, used)]) = shape
            .conditional_copies(step, shape.site(history).ok_or(bad)?)
            .ok_or(bad)?;
        let [span, lower] = binary(shape, live, Op::U64Ge, gate).ok_or(bad)?;
        let &[_, zero] = shape.pack(absent, used).ok_or(bad)? else {
            return Err(bad);
        };
        if binary(shape, span, Op::U64Sub, gate) != Some([limit, rank])
            || shape.u64(lower) != Some(threshold)
            || shape.u64(zero) != Some(0)
            || !self.guards.within(Some(id)).any(|g| {
                g.upper == span
                    && g.minimum(shape, span).is_some_and(|n| n >= threshold)
                    && g.reaches(shape, latch)
                    && g.reaches(shape, shape.site(after).unwrap_or(latch))
            })
        {
            return Err(bad);
        }
        let base = Place::field(body.carrier(), 1, body.header());
        self.history(
            Place::field(step, 0, shape.site(history).ok_or(bad)?),
            core::slice::from_ref(&base),
            Some(Horizon {
                position: rank,
                count: 1,
                group: None,
            }),
        )
        .ok_or((gate, "a seek replacement exceeds the next position"))?;
        let mut probes = Vec::new();
        self.candidates(
            Origin {
                id,
                position: rank,
                limit,
                delta: 0,
                history: base,
                look: None,
            },
            Place::field(step, 1, shape.site(word).ok_or(bad)?),
            &mut probes,
        )?;
        Ok(probes)
    }

    pub(super) fn skip(
        &self,
        dag: &mut WorkDag,
        id: u32,
        body: &Tail,
        position: Value,
        heads: Value,
        clipped: Value,
        seek: &Tail,
    ) -> Result<(Value, Value), Missing> {
        let shape = self.shape();
        let init = body.initialize();
        let bad = (
            init,
            "skipped history must start at the same clipped lookahead frontier",
        );
        adaptive::prove(self.rows, self.guards, dag, id, body).ok_or(bad)?;
        let (lookahead, 0) = project(shape, heads).ok_or(bad)? else {
            return Err(bad);
        };
        let (clip, _, [raw, _]) = shape.boolean_selection(clipped, init).ok_or(bad)?;
        let [base, stride] = binary(shape, raw, Op::U64Add, clip).ok_or(bad)?;
        let (_, look, [wide, narrow]) = shape.boolean_selection(stride, clip).ok_or(bad)?;
        if position != base || shape.u64(wide) != Some(3) || shape.u64(narrow) != Some(1) {
            return Err(bad);
        }
        let (_, arms) = shape
            .values_selected_by(lookahead, look, shape.site(heads).ok_or(bad)?)
            .ok_or(bad)?;
        let source = Place::field(seek.result(), 0, seek.exit());
        for ((value, at), count) in arms.into_iter().zip([3, 1]) {
            self.history(
                Place::field(value, 0, at),
                core::slice::from_ref(&source),
                Some(Horizon {
                    position,
                    count,
                    group: None,
                }),
            )
            .ok_or((at, "lookahead changed a later dictionary position"))?;
        }
        let latch = body.latch();
        let &[_, updated, after, stop, _] = shape.pack(body.next(), latch).ok_or(bad)? else {
            return Err(bad);
        };
        let [cursor, by] = binary(shape, after, Op::U64Add, latch).ok_or(bad)?;
        let (choice, quad, [four, one]) = shape.boolean_selection(by, latch).ok_or(bad)?;
        if shape.u64(four) != Some(4)
            || shape.u64(one) != Some(1)
            || !shape.invariant_lane(body, 3)
            || !self.guards.within(Some(id)).any(|g| {
                g.strict && g.lower == cursor && g.upper == stop && g.reaches(shape, latch)
            })
            || !self.guards.within(Some(id)).any(|g| {
                g.branch == choice
                    && g.taken
                    && g.minimum(shape, g.upper).is_some_and(|n| n >= 4)
                    && binary(shape, g.upper, Op::U64Sub, g.comparison) == Some([stop, cursor])
            })
        {
            return Err(bad);
        }
        // The same predicate first selects the writes and then the
        // cursor step. Only the earlier branch dominates those writes.
        let grouped = branches(shape, id)
            .find_map(|(site, test)| {
                (test == quad
                    && site != choice
                    && shape.definition_precedes(site, choice)
                    && shape.definition_precedes(shape.site(quad)?, site))
                .then_some(site)
            })
            .ok_or((
                init,
                "the grouped update and its stride must use the same test",
            ))?;
        let anchor = Place::field(body.carrier(), 1, body.header());
        for (value, at) in [(updated, latch), (body.returned(), body.finish())] {
            self.history(
                Place::value(value, at),
                core::slice::from_ref(&anchor),
                Some(Horizon {
                    position: cursor,
                    count: 4,
                    group: Some(grouped),
                }),
            )
            .ok_or((at, "skipped key outside the admitted stride"))?;
        }
        // On the terminal edge neither the grouped updates nor the
        // single-key update may reach the returned row.
        let idle = branches(shape, id)
            .find_map(|(site, test)| {
                (shape.branch_edge_precedes(site, false, body.finish())
                    && shape.true_edge_precedes(site, latch))
                .then_some(test)
            })
            .ok_or(bad)?;
        super::super::super::reduced_literal_entry::conjunct(
            shape,
            quad,
            choice,
            &|v| (v == idle).then_some(()),
            0,
        )
        .ok_or(bad)?;
        let (_, [_, (inactive, used)]) = shape
            .values_selected_by(updated, idle, latch)
            .or_else(|| {
                let (_, [_, (rest, at)]) = shape.values_selected_by(updated, quad, latch)?;
                shape.values_selected_by(rest, idle, at)
            })
            .ok_or(bad)?;
        if !shape.same_row(body.carrier(), 1, inactive, used)
            || shape.packed_source(body.returned(), body.finish()) != updated
        {
            return Err(bad);
        }
        Ok((lookahead, look))
    }

    pub(super) fn choices(
        &self,
        id: u32,
        chosen: Value,
        position: Value,
        limit: Value,
        lookahead: Value,
        look: Value,
        seek: &Tail,
        use_site: Site,
        probes: &mut Vec<Probe>,
    ) -> Result<(), Missing> {
        let shape = self.shape();
        let bad = (
            use_site,
            "short choice must keep each score, word and lookahead position together",
        );
        let look_site = shape.site(look).ok_or(bad)?;
        let [first_score, zero] = binary(shape, look, Op::U64Ne, use_site).ok_or(bad)?;
        let (first, 2) = shape.scalar_record_field(first_score).ok_or(bad)? else {
            return Err(bad);
        };
        if shape.u64(zero) != Some(0) {
            return Err(bad);
        }
        let mut offsets = BTreeSet::new();
        for item in self.leaves(Place::value(chosen, use_site)).ok_or(bad)? {
            if !item.fields.is_empty() {
                return Err(bad);
            }
            let &[word, at, score] = shape.pack(item.value, item.at).ok_or(bad)? else {
                return Err(bad);
            };
            let mark = shape.site(item.value).ok_or(bad)?;
            let [origin, delta] = binary(shape, at, Op::U64Add, mark).ok_or(bad)?;
            let step = shape.u64(delta).filter(|&n| n <= 2).ok_or(bad)?;
            if origin != position || !offsets.insert(step) {
                return Err(bad);
            }
            let &[narrow] = scalar(shape, word, Op::U64ToU32, mark).ok_or(bad)? else {
                return Err(bad);
            };
            let [packed, mask] = binary(shape, narrow, Op::U64BitAnd, mark).ok_or(bad)?;
            let (gate, test, [(zero, _), (net, used)]) =
                shape.conditional_copies(score, mark).ok_or(bad)?;
            let [points, cost] = binary(shape, test, Op::U64Lt, gate).ok_or(bad)?;
            let [actual, shift] = binary(shape, points, Op::U64ShrWrap, gate).ok_or(bad)?;
            if [shape.u64(mask), shape.u64(shift), shape.u64(zero)]
                != [Some(u32::MAX.into()), Some(32), Some(0)]
                || actual != packed
                || binary(shape, net, Op::U64Sub, used) != Some([points, cost])
            {
                return Err(bad);
            }
            if step == 0 {
                if item.value != first
                    || project(shape, packed) != Some((seek.result(), 1))
                    || !shape.definition_precedes(mark, look_site)
                {
                    return Err(bad);
                }
            } else {
                let field = step as usize;
                if project(shape, packed) != Some((lookahead, field)) {
                    return Err(bad);
                }
                self.candidates(
                    Origin {
                        id,
                        position,
                        limit,
                        delta: step,
                        history: Place::field(seek.result(), 0, seek.exit()),
                        look: Some(look),
                    },
                    Place::field(lookahead, field, shape.site(packed).ok_or(bad)?),
                    probes,
                )?;
            }
        }
        if offsets.len() != 3 {
            return Err(bad);
        }
        Ok(())
    }
}
