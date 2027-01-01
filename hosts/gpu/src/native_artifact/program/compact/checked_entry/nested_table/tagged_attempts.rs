//! Tagged predecessor walks have a finite set of transitions in one
//! attempt. Check every incoming tag at each assignment of the next
//! state, including the direct zero results.
use super::super::super::{
    Action, scanned_cursor::induction::resources::path_matches::payload_field,
};
use super::super::{Primitive, Shape, operands_for};
use super::{Guard, Op, Place, Search, Site, Tail, Value, Walk, binary};
use crate::native_artifact::program::prepare::numeric_phase::{Forest, flow::Flow};
use mech_core::{SchemaBody, ValueData};
use mech_engine::native_artifact::NativeStructuralStep as Step;

pub(in super::super) fn packed(shape: &Shape<'_, '_>, frame: Value, at: Site) -> Option<(u32, Value, Site)> {
    let (site, [key, payload]) = operands_for(shape, frame, Primitive::EnumPack, at)?;
    let key = shape
        .plan()
        .constants()
        .iter()
        .find(|item| item.value() == key)?;
    let ValueData::Index(key) = key.constant().data() else {
        return None;
    };
    let tag = u32::try_from(key.checked_sub(1)?).ok()?;
    let schema = |value: Value| {
        shape.plan().values()[value.get() as usize]
            .definition()
            .body()
    };
    let SchemaBody::Enum { variants, .. } = schema(frame) else {
        return None;
    };
    (variants.get(tag as usize)?.payload.as_ref() == Some(schema(payload)))
        .then_some((tag, payload, site))
}

fn zero(shape: &Shape<'_, '_>, value: Value, done: u32) -> bool {
    shape.plan().constants().iter().any(|item| {
        item.value() == value
            && matches!(item.constant().data(), ValueData::Enum(state)
            if state.ordinal() == done && matches!(state.payload(), Some(ValueData::U64(0))))
    })
}

struct Cycle<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    flow: Flow<'a, 'p>,
    done: u32,
}

impl Cycle<'_, '_> {
    fn source(&self, at: Site) -> Option<u32> {
        let mut live =
            (0..=self.done).filter(|&tag| self.flow.reaches(at as usize, None, Some(tag.into())));
        let only = live.next()?;
        (only != self.done && live.next().is_none()).then_some(only)
    }

    fn required(&self, tag: u32, at: Site, guard: Guard) -> bool {
        let Some((test, _, _)) = self.shape.branch(guard.branch) else {
            return false;
        };
        let tag = Some(u64::from(tag));
        !self
            .flow
            .reaches(at as usize, Some((guard.branch as usize, usize::MAX)), tag)
            && !self
                .flow
                .reaches_with(at as usize, None, tag, Some((test.get(), !guard.taken)))
    }

    fn field(&self, tag: u32, lane: u32, value: Value, at: Site) -> bool {
        payload_field(self.shape, self.flow.tail().carrier(), tag, lane, value, at)
    }

    fn result(&self, tag: u32, value: Value, at: Site) -> Option<Site> {
        let shape = self.shape;
        let [high, low] = binary(shape, value, Op::U64BitOr, at)?;
        let [count, shift] = binary(shape, high, Op::U64ShlWrap, at)?;
        (shape.u64(shift) == Some(16)
            && self.field(tag, 0, low, at)
            && self.field(tag, 1, count, at))
        .then_some(shape.site(value)?)
    }
}

impl Search<'_, '_> {
    /// A nonzero projected continuation excludes all zero alternatives.
    /// Each live definition must be guarded by at least two attempts
    /// in the candidate's upper field before subtracting one.
    pub(super) fn forwarded(&self, id: u32, tail: &Tail, before: Value, at: Site) -> Option<Guard> {
        let shape = self.rows.shape;
        let [found, shift] = binary(shape, before, Op::U64ShrWrap, at)?;
        if shape.u64(shift) != Some(16) {
            return None;
        }
        self.guards.within(Some(id)).find_map(|gate| {
            if gate.minimum(shape, gate.upper)? == 0
                || !gate.reaches(shape, tail.latch())
                || !gate.reaches(shape, at)
            {
                return None;
            }
            let (source, field) = shape.scalar_record_field(gate.upper)?;
            let mut guarded = false;
            for arm in self
                .resolver
                .copies(&Place::value(source, gate.comparison))?
            {
                let word = *shape.pack(arm.value, arm.at)?.get(field)?;
                if shape.u64(word) == Some(0) {
                    continue;
                }
                let used = shape.site(arm.value)?;
                let (_, condition, [(active, _), (zero, _)]) =
                    shape.conditional_copies(word, used)?;
                if shape.u64(zero) != Some(0) || shape.u64(active) == Some(0) {
                    return None;
                }
                let (decision, _) = shape.values_selected_by(word, condition, used)?;
                self.guards.within(Some(id)).find(|bound| {
                    bound.branch == decision
                        && bound.taken
                        && bound.minimum(shape, found).is_some_and(|n| n >= 2 << 16)
                })?;
                guarded = true;
            }
            guarded.then_some(gate)
        })
    }

    pub(super) fn tagged(&self, id: u32, body: &Tail) -> Option<(Value, Walk)> {
        let shape = self.rows.shape;
        let init = body.initialize();
        let (0, tuple, start) = packed(shape, body.seed(), init)? else {
            return None;
        };
        let &[origin, counter] = shape.pack(tuple, start)? else {
            return None;
        };
        let result = shape.packed_source(body.returned(), body.finish());
        let Action::Structural {
            source,
            path,
            output,
            ..
        } = shape.action(shape.site(result)?)
        else {
            return None;
        };
        let &[Step::EnumPayload { ordinal: done }] = path.as_ref() else {
            return None;
        };
        let SchemaBody::Enum { variants, .. } = shape.plan().values()
            [body.carrier().get() as usize]
            .definition()
            .body()
        else {
            return None;
        };
        if *source != body.carrier()
            || *output != result
            || !matches!(done, 1 | 2)
            || variants.len() != (done + 1) as usize
        {
            return None;
        }
        let forest = Forest::derive(shape.facts, shape.source_maps()?, body).ok()?;
        let flow = Flow {
            plan: shape.plan(),
            facts: shape.facts,
            frames: shape.frames?,
            aggregates: shape.facts.scalar_aggregates(),
            forest: &forest,
            loop_: forest.loops.iter().find(|member| member.iteration == id)?,
        };
        for tag in 0..=done {
            if flow.reaches(body.finish() as usize, None, Some(tag.into())) != (tag == done)
                || flow.reaches(body.latch() as usize, None, Some(tag.into())) != (tag != done)
            {
                return None;
            }
        }
        let cycle = Cycle { shape, flow, done };
        let mut progress = None;
        let mut returns = Vec::new();
        let mut middle = None;
        let last = done - 1;
        for step in self
            .resolver
            .copies(&Place::value(body.next(), body.latch()))?
        {
            let from = cycle.source(step.at)?;
            if zero(shape, step.value, done) {
                continue;
            }
            let (to, value, write) = packed(shape, step.value, step.at)?;
            if to == done && from == last {
                returns.push(cycle.result(from, value, write)?);
            } else if to == 1 && from == 0 && done == 2 {
                // A live comparison can return only a 16-bit ordinal.
                let &[distance, attempts, ..] = shape.pack(value, write)? else {
                    return None;
                };
                if !cycle.field(0, 0, distance, write) || !cycle.field(0, 1, attempts, write) {
                    return None;
                }
                let checked = self.guards.within(Some(id)).find(|g| {
                    cycle.field(0, 0, g.lower, g.comparison)
                        && shape.u64(g.upper).is_some_and(|n| n <= u64::from(u16::MAX))
                        && cycle.required(0, step.at, *g)
                })?;
                if middle.replace(checked).is_some() {
                    return None;
                }
            } else if to == 0 && from == last {
                let &[next, reduced] = shape.pack(value, write)? else {
                    return None;
                };
                let [rank, one] = binary(shape, reduced, Op::U64WrappingSub, write)?;
                if !cycle.field(from, 1, rank, write) || shape.u64(one) != Some(1) {
                    return None;
                }
                let decrement = shape.site(reduced)?;
                let guard = self.guards.within(Some(id)).find(|g| {
                    cycle.field(from, 1, g.upper, g.comparison)
                        && g.minimum(shape, g.upper).is_some_and(|n| n >= 2)
                        && cycle.required(from, decrement, *g)
                })?;
                if done == 1
                    && (self.guards.ceiling(self.rows, origin, start)? > u64::from(u16::MAX)
                        || self.guards.ceiling(self.rows, next, write)? > u64::from(u16::MAX))
                {
                    return None;
                }
                if progress.replace((rank, decrement, guard)).is_some() {
                    return None;
                }
            } else {
                return None;
            }
        }
        let (rank, decrement, guard) = progress?;
        if returns.is_empty() || (done == 2) != middle.is_some() {
            return None;
        }
        Some((
            counter,
            Walk {
                rank,
                decrement,
                guard,
                returns,
                transitions: done.into(),
                middle,
            },
        ))
    }
}
