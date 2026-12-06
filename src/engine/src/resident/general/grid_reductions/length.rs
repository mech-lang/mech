//! An alternative resident call with the proved length output and actual grid
//! input. The two private collection slots are never read on this path.
use super::super::{
    ActivatedKernelNode, ActivatedNodeIndex, ActivatedTurnStep, LayoutBuild, ReactiveInstance,
    ResidentActivationError, ResidentExecutionError, ResidentReadLocation, ResidentStorageClass,
    comprehension, resolve_read, slot_port_layout,
};
use super::{ArtifactSource, BTreeMap, GridReductions, NodeId, ProgramArtifact};
use crate::memory_planner::CallSiteMemoryTemplate;
use crate::resident::{budget, collection_reductions::strings, pure_text::publish_u64};
use mech_core::{
    BoundResidentKernel, CallMemoryPlan, ChangeDetectionPolicy, InstanceEpoch, IntegerWidth,
    ResidentKernelError, ResidentKernelInputs, ResidentKernelWorkAccounting,
    ResidentSnapshotOutput, ResidentValueKind, ResidentValueMut, ResidentValueRef, SchemaBody,
    selector::PORTABLE_SELECTOR_INDEX_MAX,
};
use std::sync::Arc;

mod packed;

#[derive(Clone, Copy, Debug)]
pub(in crate::resident::general) struct LengthRoute {
    rows: ResidentReadLocation,
    node: NodeId,
    kernel: Option<ActivatedNodeIndex>,
}

impl LengthRoute {
    pub(in crate::resident::general) fn kernel(self) -> Option<ActivatedNodeIndex> {
        self.kernel
    }

    pub(in crate::resident::general) fn supports(
        self,
        instance: &ReactiveInstance,
        epoch: InstanceEpoch,
    ) -> Result<bool, ResidentExecutionError> {
        let Some(ResidentValueRef::Snapshot([Some(value)])) =
            instance.read_location(self.rows, epoch)
        else {
            return Ok(false);
        };
        let Some(rows) = strings(value) else {
            return Ok(false);
        };
        let limit = PORTABLE_SELECTOR_INDEX_MAX.min(u64::from(u32::MAX - 1));
        if rows.len() as u64 > limit {
            return Ok(false);
        }
        budget::with_control_work_budget(|| {
            let _scope = budget::ControlWorkScopeGuard::enter();
            budget::observe_control_work(mech_core::ResourceDemand {
                work: mech_core::WorkDemand {
                    compute: rows.len() as u64,
                    ..mech_core::WorkDemand::default()
                },
                ..mech_core::ResourceDemand::default()
            })
            .map_err(|error| ResidentExecutionError::Kernel {
                node: self.node,
                error,
            })?;
            // The UTF-8 byte width bounds its grapheme width. Leave wider
            // inputs to the original representation and checked selectors.
            Ok(rows.iter().all(|row| row.len() as u64 <= limit))
        })
    }
}

pub(in crate::resident::general) fn prepare_lengths(
    grids: &GridReductions,
    artifact: &ProgramArtifact,
    layout: &LayoutBuild,
    roots: &[Option<ActivatedNodeIndex>],
    steps: &mut Vec<ActivatedTurnStep>,
    reads: &mut Vec<ResidentReadLocation>,
    calls: &mut Vec<(NodeId, CallSiteMemoryTemplate, CallMemoryPlan)>,
) -> Result<BTreeMap<usize, LengthRoute>, ResidentActivationError> {
    let mut routes = BTreeMap::new();
    let root = |node: NodeId| roots[node.get() as usize].map(|i| i.get() as usize);
    for group in &grids.lengths {
        let (Some(coordinates), Some(pairs), Some(length)) = (
            root(group.coordinates),
            root(group.pairs),
            root(group.length),
        ) else {
            continue;
        };
        if [coordinates, pairs, length]
            .iter()
            .any(|i| routes.contains_key(i))
        {
            continue;
        }
        let [
            ActivatedTurnStep::Comprehension(coordinate_step),
            ActivatedTurnStep::Comprehension(pair_step),
            ActivatedTurnStep::Kernel(length_step),
        ] = [&steps[coordinates], &steps[pairs], &steps[length]]
        else {
            continue;
        };
        let write = length_step.write;
        if [coordinate_step.write, pair_step.write, write]
            .iter()
            .any(|write| write.storage != ResidentStorageClass::Scratch)
        {
            continue;
        }
        let source = ArtifactSource::Slot(group.rows);
        let rows = resolve_read(layout, source)?;
        let input = slot_port_layout(&layout.slots[group.rows.get() as usize]);
        let output = slot_port_layout(&layout.slots[write.slot.get() as usize]);
        if input.kind != ResidentValueKind::Snapshot
            || output.kind != ResidentValueKind::Snapshot
            || artifact
                .schemas()
                .get(output.schema_id)
                .map(|schema| schema.body())
                != Some(&SchemaBody::UnsignedInteger(IntegerWidth::W64))
            || matches!(rows, ResidentReadLocation::Scratch(region) if region == write.region)
        {
            continue;
        }
        let memory_node = calls
            .iter()
            .map(|(_, site, _)| site.node.get())
            .max()
            .unwrap_or(0)
            .max(artifact.nodes().len().saturating_sub(1) as u32)
            .checked_add(1)
            .map(NodeId::new)
            .ok_or(ResidentActivationError::RegionSizeOverflow)?;
        let call = comprehension::control_materialization_memory(
            artifact,
            "rotated-grid-length",
            &[input],
            &output,
        )?;
        let kernel = BoundResidentKernel::new(execute, Box::new([]))
            .with_retained_state(Arc::new(group.needle))
            .with_snapshot_output(ResidentSnapshotOutput {
                schema: output.schema_id,
                schema_key: output.schema_key,
                shape: output.shape_instance,
                exact_cardinality: None,
                maximum_cardinality: None,
            })
            .with_snapshot_schemas(artifact.schemas().clone())
            .with_work_accounting(ResidentKernelWorkAccounting::RuntimeMetered)
            .with_bound_call(call.bound_call.clone());
        let index = ActivatedNodeIndex(
            u32::try_from(steps.len()).map_err(|_| ResidentActivationError::RegionSizeOverflow)?,
        );
        let start =
            u32::try_from(reads.len()).map_err(|_| ResidentActivationError::RegionSizeOverflow)?;
        let end = start
            .checked_add(1)
            .ok_or(ResidentActivationError::RegionSizeOverflow)?;
        reads.push(rows);
        steps.push(ActivatedTurnStep::Kernel(ActivatedKernelNode {
            artifact_node: group.length,
            memory_node,
            reads: start..end,
            write,
            construction: comprehension::materialization_construction(),
            rmw_base: None,
            rmw_previous: None,
            change_detection: ChangeDetectionPolicy::KernelReported,
            reads_state: matches!(rows, ResidentReadLocation::State { .. }),
            scratch_prefix_reads: matches!(rows, ResidentReadLocation::Scratch(region)
                if region.offset + region.len <= write.region.offset),
            kernel,
        }));
        calls.push((
            group.length,
            CallSiteMemoryTemplate {
                node: memory_node,
                input_sources: Box::new([source]),
                output_slots: Box::new([write.slot]),
            },
            call,
        ));
        let route = LengthRoute {
            rows,
            node: group.length,
            kernel: None,
        };
        routes.insert(coordinates, route);
        routes.insert(pairs, route);
        routes.insert(
            length,
            LengthRoute {
                kernel: Some(index),
                ..route
            },
        );
    }
    Ok(routes)
}

fn execute(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let _scope = budget::ControlWorkScopeGuard::enter();
    let Some(ResidentValueRef::Snapshot([Some(value)])) = inputs.get(0) else {
        return Err(ResidentKernelError::InvalidInput);
    };
    let rows = strings(value).ok_or(ResidentKernelError::InvalidInput)?;
    let needle = *kernel
        .retained_state::<u8>()
        .ok_or(ResidentKernelError::InvalidInput)?;
    let (count, work) = packed::count(rows, needle)?;
    publish_u64(kernel, output, count, work)
}
