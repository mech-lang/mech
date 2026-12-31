//! A suspended root owns a logical argument and its frozen lexical values.
//! Rebuild locations from the activated plan. Neither the locations nor a
//! current-sample proof or external publication authority crosses the journal.
use super::super::super::{
    ActivatedMatchNode, ActivatedNodeIndex, ActivatedTurnStep, OwnedResidentValue,
    ResidentContinuation, ResidentReadLocation, ResidentRegion,
};
use super::super::{bit_is_set, set_bit};
use super::{InstanceEpoch, MResult, ReactiveInstance, ResidentValueKind, ValueDraft, invalid};
use mech_core::{ResidentValueMut, SchemaId};
use std::collections::BTreeMap;

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Root {
    node: u32,
    published: bool,
    completed: bool,
    pending: Option<Frame>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Frame {
    order: usize,
    epoch: InstanceEpoch,
    argument: ValueDraft,
    captures: Vec<ValueDraft>,
}

fn frozen(
    control: &ActivatedMatchNode,
) -> impl Iterator<Item = (ResidentReadLocation, SchemaId)> + '_ {
    control
        .capture_sources
        .iter()
        .copied()
        .zip(control.capture_schemas.iter().copied())
        .filter(|(location, _)| !matches!(location, ResidentReadLocation::Input(_)))
}

impl ReactiveInstance {
    fn save_frame_value(
        &self,
        value: &OwnedResidentValue,
        schema: SchemaId,
        region: ResidentRegion,
    ) -> MResult<ValueDraft> {
        let declaration = self
            .plan
            .schemas
            .get(schema)
            .ok_or_else(|| invalid("unknown frame schema"))?;
        // Dense control values have fixed dimensions. A snapshot carries
        // its own geometry and the adapter retains it by value.
        let shape = mech_core::shape_for_declared_lower_bounds(declaration).map_err(invalid)?;
        let value = crate::resident_value_adapter::materialize_resident_value(
            &self.plan.schemas,
            schema,
            &shape,
            region,
            value.as_ref(),
            self.memory_budget().as_ref(),
        )?;
        Ok(ValueDraft {
            schema,
            shape_values: value.shape().parameter_values().into(),
            data: value.canonical_data_draft().map_err(invalid)?,
        })
    }

    pub(super) fn checkpoint_roots(&self, epoch: InstanceEpoch) -> MResult<Vec<Root>> {
        if !self.plan.has_suspending_matches {
            return Ok(Vec::new());
        }
        let working = epoch != self.published_epoch();
        let completed = |i| working && bit_is_set(&self.workspace.completed_continuations, i);
        let replacement = |i: usize| {
            self.workspace.continuation_candidates[i]
                .as_ref()
                .filter(|_| working)
        };
        // Publication keeps the order of untouched frames, removes completed
        // roots and appends new yields in execution-plan order.
        let retained = self
            .ready_continuations
            .iter()
            .filter_map(|&(node, generation)| {
                let i = node.get() as usize;
                (!completed(i) && replacement(i).is_none()).then_some((i, generation))
            });
        let queued = (0..self.plan.steps.len()).filter_map(|i| replacement(i).map(|_| (i, epoch)));
        let mut order = retained
            .chain(queued)
            .enumerate()
            .map(|(rank, (i, generation))| (i, (rank, generation)))
            .collect::<BTreeMap<_, _>>();
        let mut roots = Vec::new();
        for (i, step) in self.plan.steps.iter().enumerate() {
            let ActivatedTurnStep::Match(control) = step else {
                continue;
            };
            if !control.continuation {
                continue;
            }
            let saved =
                replacement(i).or_else(|| self.continuations[i].as_ref().filter(|_| !completed(i)));
            let pending = match (saved, order.remove(&i)) {
                (None, None) => None,
                (Some(frame), Some((order, epoch))) => {
                    let argument = self.save_frame_value(
                        &frame.state,
                        control.scrutinee_schema,
                        control.scrutinee.region(),
                    )?;
                    let mut captures = Vec::new();
                    let mut saved = frame.captures.iter();
                    for (source, schema) in frozen(control) {
                        let (bound, value) = saved
                            .next()
                            .ok_or_else(|| invalid("missing frozen input"))?;
                        if *bound != source {
                            return Err(invalid("incorrect frozen input"));
                        }
                        captures.push(self.save_frame_value(value, schema, source.region())?);
                    }
                    if saved.next().is_some() {
                        return Err(invalid("extra frozen input"));
                    }
                    Some(Frame {
                        order,
                        epoch,
                        argument,
                        captures,
                    })
                }
                _ => return Err(invalid("unpaired continuation and wakeup")),
            };
            roots.push(Root {
                node: control.artifact_node.get(),
                published: bit_is_set(&self.published_continuations, i)
                    || (working && bit_is_set(&self.workspace.continuation_publications, i)),
                completed: pending.is_none()
                    && (bit_is_set(&self.completed_continuation_roots, i) || completed(i)),
                pending,
            });
        }
        if !order.is_empty() {
            return Err(invalid("wakeup without a control root"));
        }
        Ok(roots)
    }

    fn restore_frame_value(
        &self,
        draft: ValueDraft,
        schema: SchemaId,
        region: ResidentRegion,
    ) -> MResult<OwnedResidentValue> {
        if draft.schema != schema {
            return Err(invalid("wrong continuation value schema"));
        }
        let mut value = draft
            .finalize(&self.plan.snapshot_validation_context())
            .map_err(invalid)?;
        if let Some(budget) = self.memory_budget() {
            value = value.admit_into_memory_budget(&budget).map_err(invalid)?;
        }
        // The activated region, never the journal, chooses lane kind and
        // allocation size. Use the same checked lane mapping as state slots.
        let mut lanes = match region.kind {
            ResidentValueKind::Bool => {
                OwnedResidentValue::Bool(vec![0; region.len].into_boxed_slice())
            }
            ResidentValueKind::Index => {
                OwnedResidentValue::Index(vec![1; region.len].into_boxed_slice())
            }
            ResidentValueKind::F64 => {
                OwnedResidentValue::F64(vec![0.; region.len].into_boxed_slice())
            }
            ResidentValueKind::String => {
                OwnedResidentValue::String(vec![String::new(); region.len].into_boxed_slice())
            }
            ResidentValueKind::Snapshot => {
                OwnedResidentValue::Snapshot(vec![None; region.len].into_boxed_slice())
            }
        };
        let target = match &mut lanes {
            OwnedResidentValue::Bool(v) => ResidentValueMut::Bool(v),
            OwnedResidentValue::Index(v) => ResidentValueMut::Index(v),
            OwnedResidentValue::F64(v) => ResidentValueMut::F64(v),
            OwnedResidentValue::String(v) => ResidentValueMut::String(v),
            OwnedResidentValue::Snapshot(v) => ResidentValueMut::Snapshot(v),
        };
        crate::resident_value_adapter::write_value_lanes(target, region, &value, &mut None)
            .map_err(invalid)?;
        Ok(lanes)
    }

    pub(super) fn restore_roots(&mut self, epoch: InstanceEpoch, roots: Vec<Root>) -> MResult<()> {
        let mut queue = BTreeMap::new();
        let mut restored = Vec::new();
        let mut roots = roots.into_iter();
        for (i, step) in self.plan.steps.iter().enumerate() {
            let ActivatedTurnStep::Match(control) = step else {
                continue;
            };
            if !control.continuation {
                continue;
            }
            let root = roots
                .next()
                .ok_or_else(|| invalid("missing continuation root"))?;
            if root.node != control.artifact_node.get()
                || (root.completed && root.pending.is_some())
            {
                return Err(invalid("wrong continuation root"));
            }
            let Some(frame) = root.pending else {
                restored.push((i, root.published, root.completed, None));
                continue;
            };
            if frame.epoch == InstanceEpoch::ZERO
                || frame.epoch > epoch
                || queue
                    .insert(frame.order, (ActivatedNodeIndex(i as u32), frame.epoch))
                    .is_some()
                || frame.captures.len() != frozen(control).count()
            {
                return Err(invalid(
                    "invalid continuation order, epoch or capture count",
                ));
            }
            let state = self.restore_frame_value(
                frame.argument,
                control.scrutinee_schema,
                control.scrutinee.region(),
            )?;
            let captures = frozen(control)
                .zip(frame.captures)
                .map(|((location, schema), draft)| {
                    Ok((
                        location,
                        self.restore_frame_value(draft, schema, location.region())?,
                    ))
                })
                .collect::<MResult<Box<[_]>>>()?;
            restored.push((
                i,
                root.published,
                false,
                Some(ResidentContinuation { state, captures }),
            ));
        }
        if roots.next().is_some() || !queue.keys().copied().eq(0..queue.len()) {
            return Err(invalid("wrong continuation root count or queue order"));
        }
        for (i, published, completed, frame) in restored {
            if published {
                set_bit(&mut self.published_continuations, i);
            }
            if completed {
                set_bit(&mut self.completed_continuation_roots, i);
            }
            self.continuations[i] = frame;
        }
        self.ready_continuations = queue.into_values().collect();
        Ok(())
    }
}

#[cfg(all(test, feature = "semantic-compiler"))]
#[test]
fn restored_queue_requires_a_complete_ordered_set_of_owning_frames() {
    use super::super::tests::source_document_instance;
    const PROGRAM: &str = r#"#Chain(value<(f64,f64)>) => <(f64,f64)>
  | :Start
  | :Middle
  | :Done.
#Chain(value) -> :Start
  :Start ~> :Middle
  :Middle ~> :Done
  :Done => value.
left := #Chain((1, 2))
right := #Chain((3, 4))
"#;
    let mut live = source_document_instance(PROGRAM);
    live.turn(&[]).unwrap();
    let first = live.continuation_wakeup().unwrap();
    live.turn(&[]).unwrap();
    let second = live.continuation_wakeup().unwrap();
    assert!(!first.same_root(second));
    let epoch = live.published_epoch();
    // Both logical roots remain ready. The first has yielded again, so
    // its successor goes behind the untouched, older frame.
    let snapshot = || live.checkpoint_roots(epoch).unwrap();
    let mut restored = source_document_instance(PROGRAM);
    restored.restore_roots(epoch, snapshot()).unwrap();
    assert_eq!(restored.ready_continuations, live.ready_continuations);
    let reject = |change: fn(&mut Vec<Root>)| {
        let mut roots = snapshot();
        change(&mut roots);
        let mut target = source_document_instance(PROGRAM);
        assert!(target.restore_roots(epoch, roots).is_err());
        assert!(!target.has_suspended_continuation());
    };
    reject(|roots| {
        roots.pop();
    });
    reject(|roots| roots.swap(0, 1));
    reject(|roots| roots[0].completed = true);
    reject(|roots| roots[0].pending.as_mut().unwrap().order = 0);
    reject(|roots| roots[0].pending.as_mut().unwrap().order = 2);
    reject(|roots| roots[1].pending.as_mut().unwrap().epoch = InstanceEpoch::ZERO);
    reject(|roots| roots[1].pending.as_mut().unwrap().epoch = InstanceEpoch(u64::MAX));
    reject(|roots| {
        roots[0].pending.as_mut().unwrap().captures.pop().unwrap();
    });
    reject(|roots| {
        let pending = roots[0].pending.as_mut().unwrap();
        pending.captures[0].schema = pending.argument.schema;
    });
}
