//! Bind source row transfers to typed field paths in the compact layout.
//! The selected recipe must preserve each whole descriptor. The owner
//! flow separately decides which transfers retain, move or release it.
use super::{
    Action, Bounds, Branch, CompactPortKind, Loop, Place, Primitive, RowExtent, RowFact,
    RowVersion, Scalar, Shape, Site, SourceValue as Value, Term, admission, scan_rows,
    scan_values::Transport,
};
use crate::native_artifact::program::compact::{
    checked_entry::invalid,
    layout::{ARRAY_OWNER, ARRAY_WORDS, Layout, LayoutKind},
    recipes::Recipe,
};
use crate::native_artifact::NativeCompileError;
use mech_core::SchemaBody;
use mech_engine::native_artifact::{
    NativeAggregateWord as Word, NativeMatchOrigin, NativeScalarAggregateAction as Aggregate,
    NativeStructuralStep,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub(in crate::native_artifact::program::compact::checked_entry) enum Transfer {
    Pack,
    Copy,
    Projection,
    RowView,
    Seed,
    Backedge,
    Return,
    Publish,
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Ledger {
    pub transfers: Vec<At>,
    pub retirements: Vec<Retirement>,
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Projection {
    source: RowVersion,
    ordinal: usize,
    result: RowVersion,
    rows: usize,
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Retirement {
    pub site: Site,
    pub owner_slot: Value,
    pub fields: Vec<Field>,
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct At {
    pub site: Site,
    pub source: NativeMatchOrigin,
    pub role: Transfer,
    pub requested_source: Option<Field>,
    pub destination: Field,
    pub descriptor_offsets: Option<[usize; 2]>,
    pub from: Option<Proof>,
    pub unresolved: Option<Missing>,
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Field {
    pub current: RowVersion,
    pub path: Vec<usize>,
    pub element_bytes: u64,
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Proof {
    pub extent: RowExtent,
    pub alternatives: Vec<RowVersion>,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::native_artifact::program::compact::checked_entry) enum Missing {
    FrameLayout,
    TailGeometry,
    ReturnTransport,
    CurrentPublicResult,
    UnsupportedProjection,
    CurrentRowExtent,
    StaleRowAfterUpdate,
    RowLineage,
}

struct Collector<'a, 's, 'p> {
    layout: Option<Layout>,
    values: Transport<'s, 'p>,
    bounds: Option<&'a mut Bounds>,
    known: &'a BTreeMap<u32, RowFact>,
    transfers: Vec<At>,
    retirements: Vec<Retirement>,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    bounds: Option<&mut Bounds>,
    known: &BTreeMap<u32, RowFact>,
    publication: &BTreeSet<Site>,
) -> Ledger {
    let plan = shape.plan();
    let tail_exits: BTreeMap<_, _> = plan
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, loop_)| {
            let Loop::Tail(tail) = loop_ else { return None };
            Some((tail.exit(), (id as u32, tail)))
        })
        .collect();
    let mut collector = Collector {
        layout: Layout::derive(plan).ok(),
        values: Transport::new(shape),
        bounds,
        known,
        transfers: Vec::new(),
        retirements: Vec::new(),
    };
    for (site, block) in plan.blocks().iter().enumerate() {
        let site = site as Site;
        if shape.facts.is_reachable(site) != Ok(true) {
            continue;
        }
        match block.action() {
            Action::LibraryCall {
                template,
                operands,
                output,
            } if matches!(template.primitive(), Primitive::CompositePack(_)) => {
                for (field, kind) in fields(shape, *output) {
                    let Some((&ordinal, remaining)) = field.split_first() else {
                        continue;
                    };
                    let source = operands
                        .get(ordinal)
                        .map(|&value| place(value, remaining, site));
                    collector.transfer(site, Transfer::Pack, source, *output, field, kind, None);
                }
            }
            Action::Scalar(Scalar::Copy { source, output }) => {
                if let Some(&(id, tail)) = tail_exits.get(&site) {
                    let matched = *source == tail.returned()
                        && *output == tail.result()
                        && shape.tail_geometry(id, tail).is_some();
                    collector.copy_from(
                        site,
                        tail.finish(),
                        Transfer::Copy,
                        *source,
                        *output,
                        &[],
                        (!matched).then_some(Missing::ReturnTransport),
                    );
                } else {
                    collector.copy(site, Transfer::Copy, *source, *output, &[], None);
                }
            }
            Action::Structural {
                source,
                path,
                output,
                ..
            } => {
                let prefix = path
                    .iter()
                    .map(|step| match step {
                        NativeStructuralStep::TupleItem { ordinal } => Some(*ordinal as usize),
                        _ => None,
                    })
                    .collect::<Option<Vec<_>>>();
                if let Some(prefix) = prefix {
                    collector.copy(site, Transfer::Projection, *source, *output, &prefix, None);
                } else {
                    for (field, kind) in fields(shape, *output) {
                        collector.transfer(
                            site,
                            Transfer::Projection,
                            None,
                            *output,
                            field,
                            kind,
                            Some(Missing::UnsupportedProjection),
                        );
                    }
                }
            }
            Action::LibraryCall {
                template, output, ..
            } if template.primitive() == Primitive::MatrixConversion => {
                if let Some(input) = shape.row_view(*output, site) {
                    collector.copy(site, Transfer::RowView, input, *output, &[], None);
                }
            }
            Action::LibraryCall {
                template, output, ..
            } if template.primitive() == Primitive::RecordFieldAccess => {
                if let Some((frame, ordinal)) = shape.data_projection(*output) {
                    collector.copy(site, Transfer::Projection, frame, *output, &[ordinal], None);
                } else {
                    for (field, kind) in fields(shape, *output) {
                        collector.transfer(
                            site,
                            Transfer::Projection,
                            None,
                            *output,
                            field,
                            kind,
                            None,
                        );
                    }
                }
            }
            _ => (),
        }
        if let Term::Scalar(Branch::Complete) = block.terminator() {
            for output in plan.outputs() {
                collector.copy(
                    site,
                    Transfer::Publish,
                    output.value(),
                    output.value(),
                    &[],
                    (!publication.contains(&site)).then_some(Missing::CurrentPublicResult),
                );
            }
        }
        if let Some(action) = shape.frames.and_then(|frames| frames.action(site as usize)) {
            for &owner in action.retire() {
                let fields = fields(shape, owner)
                    .into_iter()
                    .map(|(field, kind)| coordinate(owner, site, field, kind))
                    .collect();
                collector.retirements.push(Retirement {
                    site,
                    owner_slot: owner,
                    fields,
                });
            }
        }
    }

    for (id, loop_) in plan.iterations().iter().enumerate() {
        let Loop::Tail(tail) = loop_ else { continue };
        if shape.facts.is_reachable(tail.header()) != Ok(true) {
            continue;
        }
        let checked = shape.tail_geometry(id as u32, tail).is_some();
        for (site, role, source, destination) in [
            (
                tail.initialize(),
                Transfer::Seed,
                tail.seed(),
                tail.carrier(),
            ),
            (
                tail.latch(),
                Transfer::Backedge,
                tail.next(),
                tail.carrier(),
            ),
            (
                tail.finish(),
                Transfer::Return,
                tail.returned(),
                tail.result(),
            ),
        ] {
            collector.copy(
                site,
                role,
                source,
                destination,
                &[],
                (!checked).then_some(Missing::TailGeometry),
            );
        }
    }
    Ledger {
        transfers: collector.transfers,
        retirements: collector.retirements,
    }
}

impl Ledger {
    pub(super) fn row_view(&self, shape: &Shape<'_, '_>, site: Site) -> Option<(RowVersion, RowFact)> {
        let transfer = self.transfers.iter().find(|entry| {
            entry.site == site && matches!(entry.role, Transfer::RowView)
        })?;
        let source = transfer.requested_source.as_ref()?;
        let target = &transfer.destination;
        if !source.path.is_empty() || !target.path.is_empty()
            || source.element_bytes != target.element_bytes
            || transfer.unresolved.is_some()
        {
            return None;
        }
        let proof = transfer.from.as_ref()?;
        Some((source.current, RowFact {
            row: target.current,
            kind: scan_rows::kind(shape, target.current.value)?,
            extent: proof.extent,
        }))
    }

    pub(super) fn projection(
        &self,
        shape: &Shape<'_, '_>,
        site: Site,
        output: Value,
    ) -> Option<Projection> {
        let (frame, ordinal) = shape.data_projection(output)?;
        let source = RowVersion { value: frame, at: site };
        let result = RowVersion { value: output, at: site };
        let rows = fields(shape, output).len();
        if rows == 0 {
            return None;
        }
        let transfers = self.transfers.iter().filter(|entry| {
            entry.site == site && matches!(entry.role, Transfer::Projection)
        });
        let mut paths = BTreeSet::new();
        for transfer in transfers {
            let requested = transfer.requested_source.as_ref()?;
            let (&prefix, rest) = requested.path.split_first()?;
            if transfer.destination.current != result
                || requested.current != source
                || requested.element_bytes != transfer.destination.element_bytes
                || prefix != ordinal
                || rest != transfer.destination.path
                || transfer.unresolved.is_some()
                || transfer.from.is_none()
                || !paths.insert(rest)
            {
                return None;
            }
        }
        (paths.len() == rows).then_some(Projection { source, ordinal, result, rows })
    }

    pub(in crate::native_artifact::program::compact::checked_entry) fn verify_selected(
        &self,
        layout: &Layout,
        actions: &[Recipe],
    ) -> Result<(), NativeCompileError> {
        for transfer in &self.transfers {
            if transfer.from.is_none() || transfer.unresolved.is_some() {
                return Err(invalid("checked row transfer has no current extent"));
            }
            transfer.verify_descriptor(layout, actions)?;
        }
        Ok(())
    }

    pub(super) fn unresolved_sites(&self) -> impl Iterator<Item = Site> + '_ {
        self.transfers
            .iter()
            .filter_map(|entry| entry.unresolved.as_ref().map(|_| entry.site))
    }
}

impl At {
    fn verify_descriptor(
        &self,
        layout: &Layout,
        actions: &[Recipe],
    ) -> Result<(), NativeCompileError> {
        let source = self
            .requested_source
            .as_ref()
            .ok_or_else(|| invalid("checked row transfer has no source"))?;
        let destination = &self.destination;
        let offsets = descriptor_offsets(layout, source, destination)
            .ok_or_else(|| invalid("selected row transfer has no typed descriptor"))?;
        if Some(offsets) != self.descriptor_offsets {
            return Err(invalid(
                "selected row descriptor differs from the checked field",
            ));
        }
        let [from, to] = offsets;
        let (input, result) = (source.current.value, destination.current.value);
        let recipe = actions
            .get(self.site as usize)
            .ok_or_else(|| invalid("checked row transfer has no selected operation"))?;
        let matches = match (self.role, recipe) {
            (Transfer::Pack, Recipe::Aggregate(Aggregate::Pack { output, words })) => {
                *output == result
                    && (0..ARRAY_WORDS).all(|i| {
                        matches!(words.get(to + i), Some(Word::Field(v, offset))
                        if *v == input && *offset == from + i)
                    })
            }
            (
                Transfer::Projection,
                Recipe::Aggregate(Aggregate::Project {
                    source,
                    offset,
                    output,
                    guards,
                }),
            ) => {
                (*source, *output) == (input, result)
                    && guards.is_empty()
                    && offset.checked_add(to) == Some(from)
            }
            (Transfer::Copy, Recipe::Aggregate(Aggregate::Copy { source, output })) => {
                (*source, *output) == (input, result) && from == to
            }
            (
                Transfer::RowView,
                Recipe::Buffer {
                    operation: Primitive::MatrixConversion,
                    operands,
                    output,
                },
            ) => operands.as_ref() == [input] && *output == result && from == to,
            // Tail geometry fixes the seed, backedge and return. The
            // separate exit copy is checked above like any other copy.
            (Transfer::Seed | Transfer::Backedge | Transfer::Return, Recipe::None) => from == to,
            (Transfer::Publish, _) => input == result && from == to,
            _ => false,
        };
        if !matches {
            return Err(invalid("selected operation changes a checked row transfer"));
        }
        Ok(())
    }
}

// Row extents can be widened at a join. The compact descriptor still
// carries both dimensions. Require an exact element and owner lane at
// both field paths rather than inferring an owner from the word count.
fn descriptor_offsets(layout: &Layout, source: &Field, destination: &Field) -> Option<[usize; 2]> {
    let offset = |field: &Field| {
        let root = layout.types.get(field.current.value.get() as usize)?;
        let (at, row) = root.at_path(&field.path).ok()?;
        let LayoutKind::Array { element } = &row.kind else { return None };
        let LayoutKind::Scalar { bytes, signed: false, float: false } = element.kind else {
            return None;
        };
        (u64::from(bytes) == field.element_bytes
            && row.words == ARRAY_WORDS
            && row.owners == [ARRAY_OWNER]
            && root.owners.contains(&at.checked_add(ARRAY_OWNER)?)
            && at.checked_add(ARRAY_WORDS)? <= root.words)
            .then_some(at)
    };
    (source.element_bytes == destination.element_bytes)
        .then_some([offset(source)?, offset(destination)?])
}

fn place(value: Value, fields: &[usize], at: Site) -> Place {
    Place {
        value,
        fields: fields.to_vec(),
        at,
    }
}

fn coordinate(value: Value, at: Site, path: Vec<usize>, kind: CompactPortKind) -> Field {
    Field {
        current: RowVersion { value, at },
        path,
        element_bytes: kind.element_bytes().expect("unsigned row"),
    }
}

impl Collector<'_, '_, '_> {
    fn copy(
        &mut self,
        site: Site,
        role: Transfer,
        source: Value,
        result: Value,
        prefix: &[usize],
        missing: Option<Missing>,
    ) {
        self.copy_from(site, site, role, source, result, prefix, missing)
    }

    fn copy_from(
        &mut self,
        site: Site,
        use_site: Site,
        role: Transfer,
        source: Value,
        result: Value,
        prefix: &[usize],
        missing: Option<Missing>,
    ) {
        for (field, kind) in fields(self.values.shape, result) {
            let mut source_field = prefix.to_vec();
            source_field.extend_from_slice(&field);
            self.transfer(
                site,
                role,
                Some(place(source, &source_field, use_site)),
                result,
                field,
                kind,
                missing,
            );
        }
    }

    fn transfer(
        &mut self,
        site: Site,
        role: Transfer,
        source: Option<Place>,
        result: Value,
        field: Vec<usize>,
        kind: CompactPortKind,
        missing: Option<Missing>,
    ) {
        let shape = self.values.shape;
        let destination = coordinate(result, site, field, kind);
        let requested_source = source
            .as_ref()
            .map(|place| coordinate(place.value, place.at, place.fields.clone(), kind));
        let offsets = self.layout.as_ref().and_then(|layout| {
            descriptor_offsets(layout, requested_source.as_ref()?, &destination)
        });
        let proof = if let Some(reason) = missing {
            Err(reason)
        } else if let (Some(source), Some(_)) = (source, offsets) {
            self.prove(kind, source)
        } else {
            Err(Missing::FrameLayout)
        };
        let (from, unresolved) = match proof {
            Ok(proof) => (Some(proof), None),
            Err(reason) => (None, Some(reason)),
        };
        self.transfers.push(At {
            site,
            source: shape.plan().blocks()[site as usize].origin(),
            role,
            requested_source,
            destination,
            descriptor_offsets: offsets,
            from,
            unresolved,
        });
    }

    fn prove(&mut self, kind: CompactPortKind, source: Place) -> Result<Proof, Missing> {
        let shape = self.values.shape;
        let bounds = self
            .bounds
            .as_deref_mut()
            .ok_or(Missing::CurrentRowExtent)?;
        let proof = scan_rows::derive_field(
            &mut bounds.graph,
            &self.values,
            kind,
            source.clone(),
            self.known,
        )
        .ok_or(Missing::CurrentRowExtent)?;
        match kind {
            CompactPortKind::U16Row
                if shape
                    .facts
                    .lexical_ancestor(Some(bounds.scan), shape.scope(source.at)) =>
            {
                scan_rows::current(&self.values, source, &bounds.table_updates)
                    .ok_or(Missing::StaleRowAfterUpdate)?;
            }
            CompactPortKind::U32Row => {
                let origin = scan_rows::derive_field(
                    &mut bounds.graph,
                    &self.values,
                    kind,
                    source.clone(),
                    &bounds.known_rows,
                )
                .ok_or(Missing::RowLineage)?;
                bounds.current_counter(&self.values, &origin.alternatives, source)
                    .ok_or(Missing::StaleRowAfterUpdate)?;
            }
            _ => (),
        }
        Ok(Proof {
            extent: proof.extent,
            alternatives: proof.alternatives,
        })
    }
}

fn fields(shape: &Shape<'_, '_>, value: Value) -> Vec<(Vec<usize>, CompactPortKind)> {
    fn rows(
        body: &SchemaBody,
        fields: &mut Vec<(Vec<usize>, CompactPortKind)>,
        path: &mut Vec<usize>,
    ) {
        if let Some(kind) = admission::LayoutDomain::UnsignedRows.row(body) {
            fields.push((path.clone(), kind));
            return;
        }
        match body {
            SchemaBody::Tuple(parts) => {
                for (ordinal, part) in parts.iter().enumerate() {
                    path.push(ordinal);
                    rows(part, fields, path);
                    path.pop();
                }
            }
            SchemaBody::Record(parts) => {
                for (ordinal, part) in parts.iter().enumerate() {
                    path.push(ordinal);
                    rows(&part.schema, fields, path);
                    path.pop();
                }
            }
            _ => (),
        }
    }
    let mut result = Vec::new();
    rows(
        shape.plan().values()[value.get() as usize]
            .definition()
            .body(),
        &mut result,
        &mut Vec::new(),
    );
    result
}

#[cfg(test)]
#[path = "scan_frame_owners_tests.rs"]
mod tests;
