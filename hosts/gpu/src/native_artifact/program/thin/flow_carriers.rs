//! Preserve word buffers across tail edges using two private banks.
//! Incoming lanes can borrow the active bank until the next state is complete.
use super::lifetime::BufferKind;
use super::{
    Flow, Helper, Id, IntCC, Loop, Result, S, Value, backend, flat_buffer, lines, shapes, types,
    width,
};
use cranelift_codegen::ir::InstBuilder;
use cranelift_frontend::Variable;
use std::collections::{BTreeMap, BTreeSet};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeMatchAction as Scalar, NativeProgramFacts,
    NativeScalarKind, NativeStructuralObservation as Observation, NativeStructuralStep as Step,
};

#[derive(Clone, Copy)]
struct Tag {
    lane: usize,
    ordinal: i64,
}

#[derive(Clone)]
struct Lane {
    index: usize,
    kind: BufferKind,
    active: Vec<Vec<Tag>>,
    banks: [Value; 2],
}

#[derive(Clone)]
pub(super) struct Storage {
    phase: Variable,
    lanes: Vec<Lane>,
}

fn uncopy(facts: &NativeProgramFacts<'_>, mut value: Id) -> Option<Id> {
    let mut seen = BTreeSet::new();
    while seen.insert(value.get()) {
        let [definition] = facts.definition_sites(value.get()).ok()? else { return None };
        let Some(site) = definition.site() else { return Some(value) };
        if let Action::Scalar(Scalar::Copy { source, .. }) =
            facts.plan().blocks()[site as usize].action()
        {
            value = *source;
        } else {
            return Some(value);
        }
    }
    None
}

fn unchanged_field(facts: &NativeProgramFacts<'_>, carrier: Id, field: usize, argument: Id) -> bool {
    let Some(value) = uncopy(facts, argument) else { return false };
    let Ok([definition]) = facts.definition_sites(value.get()) else { return false };
    let Some(site) = definition.site() else { return false };
    matches!(facts.plan().blocks()[site as usize].action(),
        Action::Structural { source, path, observation: Observation::U64 | Observation::CanonicalValue, .. }
        if *source == carrier && matches!(path.as_ref(), [Step::TupleItem { ordinal }] if *ordinal as usize == field))
}

/// A scalar transported from its own carrier projection has a single native
/// definition at entry. This also preserves constants in a loop called with
/// fixed scalar parameters.
pub(super) fn invariant_lanes(plan: &super::Plan) -> Vec<Vec<usize>> {
    let facts = plan.facts();
    plan.iterations().iter().map(|iteration| {
        let Loop::Tail(tail) = iteration else { return Vec::new() };
        let body = plan.values()[tail.carrier().get() as usize].definition().body();
        let S::Tuple(fields) = body else { return Vec::new() };
        let Some(state) = uncopy(&facts, tail.next()) else { return Vec::new() };
        let Ok([definition]) = facts.definition_sites(state.get()) else { return Vec::new() };
        let Some(site) = definition.site() else { return Vec::new() };
        let Action::LibraryCall { template, operands, .. } = plan.blocks()[site as usize].action()
        else { return Vec::new() };
        if !matches!(template.primitive(), super::P::CompositePack(_)) || operands.len() != fields.len() {
            return Vec::new();
        }
        let mut lanes = Vec::new();
        let mut offset = 0;
        for (index, (field, &argument)) in fields.iter().zip(operands).enumerate() {
            let Ok(words) = width(field) else { return Vec::new() };
            if words == 1 && NativeScalarKind::from_schema_body(field).is_some()
                && unchanged_field(&facts, tail.carrier(), index, argument)
            {
                lanes.push(offset);
            }
            offset += words;
        }
        lanes
    }).collect()
}

fn buffer_lanes(
    shape: &S,
    offset: usize,
    kinds: [bool; 2],
    tags: &mut Vec<Tag>,
    lanes: &mut BTreeMap<(usize, BufferKind), Vec<Vec<Tag>>>,
) -> Result<()> {
    match shape {
        body if kinds[0] && flat_buffer(body) => {
            if matches!(body, S::Matrix { element, .. } if BufferKind::Words.carries_buffer(element))
            {
                return Err(backend("thin carrier cannot retain nested word buffers"));
            }
            lanes
                .entry((offset, BufferKind::Words))
                .or_default()
                .push(tags.clone());
        }
        body if kinds[1] && (body == &S::String || lines(body)) => {
            lanes
                .entry((offset, BufferKind::Text))
                .or_default()
                .push(tags.clone());
        }
        S::Tuple(items) => {
            let mut next = offset;
            for item in items {
                buffer_lanes(item, next, kinds, tags, lanes)?;
                next += width(item)?;
            }
        }
        S::Option(payload) => {
            tags.push(Tag { lane: offset, ordinal: 1 });
            buffer_lanes(payload, offset + 1, kinds, tags, lanes)?;
            tags.pop();
        }
        S::Enum { variants, .. } => {
            for (ordinal, variant) in variants.iter().enumerate() {
                let Some(payload) = &variant.payload else {
                    continue;
                };
                let tagged = variants.len() > 1;
                if tagged {
                    tags.push(Tag {
                        lane: offset,
                        ordinal: ordinal as i64,
                    });
                }
                buffer_lanes(payload, offset + 1, kinds, tags, lanes)?;
                if tagged {
                    tags.pop();
                }
            }
        }
        _ => {}
    }
    Ok(())
}

impl Flow<'_, '_, '_> {
    pub(super) fn reserve_owned_carriers(
        &mut self,
        words: Vec<bool>,
        text: Vec<bool>,
    ) -> Result<()> {
        for (index, (words, text)) in words.into_iter().zip(text).enumerate() {
            if !words && !text {
                continue;
            }
            let Loop::Tail(tail) = &self.plan.iterations()[index] else {
                return Err(backend("thin word storage needs a tail carrier"));
            };
            let mut fields = BTreeMap::new();
            buffer_lanes(
                self.schema(tail.carrier()).body(),
                0,
                [words, text],
                &mut Vec::new(),
                &mut fields,
            )?;
            fields.retain(|&(lane, kind), _| {
                kind != BufferKind::Words
                    || !(self.private_rows.owns_lane(index, lane) || self.seen_sets.owns_lane(index, lane))
            });
            if fields.is_empty() {
                continue;
            }
            let lanes = fields
                .into_iter()
                .map(|((index, kind), active)| {
                    Ok(Lane {
                        index,
                        kind,
                        active,
                        banks: [
                            self.reserve_carrier_buffer(kind)?,
                            self.reserve_carrier_buffer(kind)?,
                        ],
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            self.carriers[index] = Some(Storage {
                phase: self.body.b.declare_var(types::I64),
                lanes,
            });
        }
        Ok(())
    }

    fn write_tail(&mut self, iteration: u32, to: Id, words: &[Value], backedge: bool) -> Result<()> {
        let invariant = &self.invariant_lanes[iteration as usize];
        if !backedge || invariant.is_empty() {
            return self.write(to, words);
        }
        let variables = &self.variables[to.get() as usize];
        if words.len() != variables.len() {
            return Err(backend("thin control lane shape differs"));
        }
        for (lane, (&var, &word)) in variables.iter().zip(words).enumerate() {
            if !invariant.contains(&lane) {
                self.body.b.def_var(var, word);
            }
        }
        Ok(())
    }

    fn reserve_carrier_buffer(&mut self, kind: BufferKind) -> Result<Value> {
        match kind {
            BufferKind::Words => {
                let zero = self.iconst(0);
                self.body.handle(Helper::Zeroed, &[zero])
            }
            BufferKind::Text => self.reserve_text_buffer(),
        }
    }

    pub(super) fn transfer_carrier(
        &mut self,
        iteration: u32,
        from: Id,
        to: Id,
        backedge: bool,
    ) -> Result<()> {
        shapes::validate_move(self.schema(from).body(), self.schema(to).body())?;
        let input = self.get(from);
        let mut output = input.clone();
        if !backedge {
            self.initialize_private_rows(iteration, &mut output)?;
            self.seed_membership(iteration, &mut output)?;
        }
        let Some(storage) = self.carriers[iteration as usize].clone() else {
            return self.write_tail(iteration, to, &output, backedge);
        };
        let phase = if backedge {
            let current = self.body.b.use_var(storage.phase);
            self.body.b.ins().bxor_imm(current, 1)
        } else {
            self.iconst(0)
        };
        for lane in storage.lanes {
            let target = if backedge {
                self.body
                    .b
                    .ins()
                    .select(phase, lane.banks[1], lane.banks[0])
            } else {
                lane.banks[0]
            };
            let width = match lane.kind {
                BufferKind::Words => 1,
                BufferKind::Text => 3,
            };
            let span = lane.index..lane.index + width;
            let source = &input[span.clone()];
            let stored = if lane.active.iter().any(Vec::is_empty) {
                self.copy_carrier_buffer(lane.kind, target, source)?
            } else {
                let mut active = self.body.b.ins().iconst(types::I8, 0);
                for tags in lane.active {
                    let mut matches = self.body.b.ins().iconst(types::I8, 1);
                    for tag in tags {
                        let equal =
                            self.body
                                .b
                                .ins()
                                .icmp_imm(IntCC::Equal, input[tag.lane], tag.ordinal);
                        matches = self.body.b.ins().band(matches, equal);
                    }
                    active = self.body.b.ins().bor(active, matches);
                }
                let copy = self.body.b.create_block();
                let done = self.body.b.create_block();
                for _ in 0..width {
                    self.body.b.append_block_param(done, types::I64);
                }
                let previous = output[span.clone()]
                    .iter()
                    .copied()
                    .map(Into::into)
                    .collect::<Vec<_>>();
                self.body.b.ins().brif(active, copy, &[], done, &previous);
                self.body.b.switch_to_block(copy);
                let copied = self.copy_carrier_buffer(lane.kind, target, source)?;
                let arguments = copied.into_iter().map(Into::into).collect::<Vec<_>>();
                self.body.b.ins().jump(done, &arguments);
                self.body.b.switch_to_block(done);
                self.body.b.block_params(done).to_vec()
            };
            output[span].copy_from_slice(&stored);
        }
        self.body.b.def_var(storage.phase, phase);
        self.write_tail(iteration, to, &output, backedge)
    }

    fn copy_carrier_buffer(
        &mut self,
        kind: BufferKind,
        target: Value,
        source: &[Value],
    ) -> Result<Vec<Value>> {
        match kind {
            BufferKind::Words => {
                let status = self.call("mech_thin_flow_copy_words", &[target, source[0]])?;
                self.check_status(status);
                Ok(vec![target])
            }
            BufferKind::Text => {
                let status = self.call(
                    "mech_thin_flow_copy_text",
                    &[target, source[0], source[1], source[2]],
                )?;
                self.check_status(status);
                Ok(vec![target, self.iconst(0), source[2]])
            }
        }
    }
}
