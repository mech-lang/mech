//! Only a match appends a token. Each one advances by at least
//! the proved minimum width. The phase and block both test the new count.
use super::*;

impl Check<'_, '_> {
    pub(super) fn initial(
        &self,
        value: Value,
        begin: Value,
        length: Value,
        at: Site,
    ) -> Option<()> {
        let shape = self.shape;
        let [start, delta] = binary(shape, value, Op::U64WrappingAdd, at)?;
        let (branch, test, [one, zero]) = shape.boolean_selection(delta, at)?;
        let [first, nonempty] = binary(shape, test, Op::BoolAnd, branch)?;
        let [base, a] = binary(shape, first, Op::U64Eq, branch)?;
        let [end, b] = binary(shape, nonempty, Op::U64Ne, branch)?;
        (start == begin
            && base == begin
            && end == length
            && [one, zero, a, b].map(|v| shape.u64(v)) == [1, 0, 0, 0].map(Some))
        .then_some(())
    }

    pub(super) fn split(
        &self,
        id: u32,
        body: &Tail,
        result: Value,
        begin: Value,
        stop: Value,
        cap: u64,
    ) -> Option<(u64, Site)> {
        let shape = self.shape;
        let (gate, test) = branches(shape, id).find(|(edge, _)| {
            shape.true_edge_precedes(*edge, body.latch())
                && shape.branch_edge_precedes(*edge, false, body.finish())
        })?;
        let [more, keep] = binary(shape, test, Op::BoolAnd, gate)?;
        let [inside, space] = binary(shape, more, Op::BoolAnd, gate)?;
        let [at, end] = binary(shape, inside, Op::U64Lt, gate)?;
        let [count, maximum] = binary(shape, space, Op::U64Lt, gate)?;
        let (measure, [tokens]) = operands_for(shape, count, Primitive::SequenceLength, gate)?;
        if end != stop
            || project(shape, at) != Some((result, 6))
            || project(shape, tokens) != Some((result, 3))
            || shape.u64(maximum)? != cap
        {
            return None;
        }
        let &[split] = scalar(shape, keep, Op::BoolNot, gate)? else {
            return None;
        };
        let (decision, _, [_, (absent, _)]) = shape.conditional_copies(split, shape.site(keep)?)?;
        if shape.boolean(absent)? {
            return None;
        }
        self.guards.within(Some(id)).find_map(|g| {
            let n = g.minimum(shape, g.upper)?;
            let [position, base] = binary(shape, g.upper, Op::U64Sub, g.comparison)?;
            (g.branch == decision
                && g.taken
                && base == begin
                && n > 0
                && project(shape, position) == Some((result, 6)))
            .then_some((n, measure))
        })
    }

    pub(super) fn final_bit(
        &self,
        outer: &Tail,
        id: u32,
        body: &Tail,
        length: Value,
        flag: Value,
        interval: &Interval,
    ) -> Option<(Value, Value)> {
        let shape = self.shape;
        let init = outer.initialize();
        let seed = shape.pack(outer.seed(), init)?;
        if scalar(shape, *seed.get(11)?, Op::BoolNot, init)? != [interval.selected] {
            return None;
        }
        let (end, last) = branches(shape, id).find(|(edge, _)| {
            shape.true_edge_precedes(*edge, outer.finish())
                && shape.branch_edge_precedes(*edge, false, outer.latch())
        })?;
        let [position, total] = binary(shape, last, Op::U64Eq, end)?;
        if project(shape, position) != Some((body.result(), 5))
            || total != length
            || !shape.definition_precedes(body.exit(), end)
        {
            return None;
        }
        let selected = branches(shape, id).find_map(|(at, test)| {
            (binary(shape, test, Op::BoolAnd, at) == Some([last, flag])).then_some(test)
        })?;
        Some((last, selected))
    }

    fn reset(
        &self,
        dag: &mut WorkDag,
        outer: &Tail,
        last: Value,
        body: &Tail,
        interval: &Interval,
    ) -> Option<Reset> {
        let shape = self.shape;
        let init = outer.initialize();
        let original = shape.pack(outer.seed(), init)?[7];
        let seed_at = shape.site(original)?;
        let ActionProof::AllocateObserved { result: seed, .. } =
            interval.allocations.get(&seed_at)?
        else {
            return None;
        };
        let cleared = shape.pack(outer.next(), outer.latch())?[7];
        let (at, [old]) = operands_for(shape, cleared, Primitive::SequenceClear, outer.latch())?;
        let projection = shape.site(old)?;
        let zero = dag.constant(0);
        if seed.row.value != original
            || seed.kind != CompactPortKind::U64Row
            || seed.extent.exact != Some(zero)
            || !shape.definition_precedes(seed_at, init)
            || project(shape, old) != Some((body.result(), 3))
            || !shape.definition_precedes(body.exit(), projection)
            || !shape.definition_precedes(projection, at)
            || !branches(shape, body.parent()?)
                .any(|(edge, test)| test == last && shape.branch_edge_precedes(edge, false, at))
        {
            return None;
        }
        Some(Reset {
            seed: *seed,
            site: at,
            source: RowVersion { value: old, at },
            result: RowFact {
                row: RowVersion { value: cleared, at },
                kind: seed.kind,
                extent: RowExtent {
                    reservation: None,
                    ..seed.extent
                },
            },
            block: RowVersion {
                value: body.result(),
                at: projection,
            },
            block_field: 3,
            next_lane: 7,
        })
    }

    pub(super) fn tokens(
        &self,
        dag: &mut WorkDag,
        outer: &Tail,
        last: Value,
        body: &Tail,
        result: Value,
        count: Site,
        phases: [&Phase; 2],
        tokens: Expr,
        interval: &Interval,
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<Reset, Missing> {
        let shape = self.shape;
        let bad = (
            count,
            "token row must start empty, carry only this phase's appends and clear the current block",
        );
        let reset = self.reset(dag, outer, last, body, interval).ok_or(bad)?;
        let seed = shape.pack(body.seed(), body.initialize()).ok_or(bad)?;
        let next = shape.pack(body.next(), body.latch()).ok_or(bad)?;
        let returned = shape.pack(body.returned(), body.finish()).ok_or(bad)?;
        if shape.lane(outer.carrier(), seed[4]) != Some(7)
            || project(shape, next[4]) != Some((result, 3))
            || project(shape, returned[3]) != Some((result, 3))
        {
            return Err(bad);
        }
        for phase in phases {
            let source = self.tail(phase.scope.source).ok_or(bad)?;
            let start = shape.pack(source.seed(), source.initialize()).ok_or(bad)?;
            if shape.lane(body.carrier(), start[4]) != Some(4)
                || shape.lane(source.carrier(), phase.tokens) != Some(4)
            {
                return Err(bad);
            }
            for &at in &phase.appends {
                let Action::LibraryCall {
                    operands, output, ..
                } = shape.action(at)
                else {
                    return Err(bad);
                };
                let &[row, word] = operands.as_ref() else {
                    return Err(bad);
                };
                bounded_append(dag, at, tokens, [row, *output, word], actions)?;
            }
        }
        let root = body.parent().ok_or(bad)?;
        for (idx, block) in shape.plan().blocks().iter().enumerate() {
            let Action::LibraryCall {
                operands,
                output,
                template,
            } = block.action()
            else {
                continue;
            };
            if template.primitive() != Primitive::SequenceLength {
                continue;
            }
            let &[row] = operands.as_ref() else { continue };
            let at = idx as Site;
            let Some(id) = block.iteration() else {
                continue;
            };
            let current = if id == root {
                project(shape, row) == Some((body.result(), 3))
                    && shape.definition_precedes(body.exit(), at)
            } else if Some(id) == shape.scope(body.header()) {
                shape.same_row(body.carrier(), 4, row, at) || at == count
            } else if phases.iter().any(|phase| phase.count == at) {
                true
            } else {
                self.tail(id).is_some_and(|writer| {
                    if writer.parent() != Some(root) || !shape.invariant_lane(writer, 7) {
                        return false;
                    }
                    let value = shape.packed_source(row, at);
                    shape.lane(writer.carrier(), value) == Some(7)
                        && shape
                            .pack(writer.seed(), writer.initialize())
                            .and_then(|args| args.get(7))
                            .and_then(|&v| project(shape, v))
                            == Some((body.result(), 3))
                        && shape.definition_precedes(body.exit(), writer.initialize())
                })
            };
            if current {
                let row = RowFact {
                    row: RowVersion { value: row, at },
                    kind: CompactPortKind::U64Row,
                    extent: RowExtent {
                        exact: None,
                        minimum: 0,
                        upper: tokens,
                        reservation: None,
                    },
                };
                actions.insert(
                    at,
                    ActionProof::Length {
                        row,
                        result: RowVersion { value: *output, at },
                    },
                );
            }
        }
        Ok(reset)
    }
}
