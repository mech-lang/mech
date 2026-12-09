//! Match the stored bypass's certified writes to its actual entry branch.

use super::super::{
    latest_write::{Place, Resolver},
    writer_resources::{JoinedPublication, standalone::StandaloneStored},
};
use super::{
    ActionProof, Backing, CompactPortKind, Missing, Primitive, Region, RowFact, RowVersion, Shape,
    Site, WorkDag, WriterScope, backing_requests, cover_actions, exact, length, operation, record,
    version,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    guard: Site,
    input: RowFact,
    selected_return: RowVersion,
    publication: RowFact,
    pub(in super::super) scopes: [WriterScope; 1],
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    stored: &StandaloneStored,
    joined: &JoinedPublication,
) -> Result<Certificate, Missing> {
    let missing = (
        joined.returned.row.at,
        "stored bypass must select the actual stored writer's public field",
    );
    if joined.stored != stored.returned
        || !matches!(shape.plan().outputs(), [out] if out.value() == joined.returned.row.value)
    {
        return Err(missing);
    }
    let resolver = Resolver::new(shape);
    let result = joined.returned.row;
    let (guard, selected_return) = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as Site;
            if block.iteration().is_some() {
                return None;
            }
            let (test, _, _) = shape.branch(site)?;
            let (branch, [(stored_value, stored_at), _]) =
                shape.values_selected_by(result.value, test, result.at)?;
            let source = resolver.resolve(Place::value(stored_value, stored_at));
            (site == branch
                && version(source.value, source.at) == stored.returned.frame
                && source.fields == [stored.returned.field])
            .then_some((branch, version(stored_value, stored_at)))
        })
        .ok_or(missing)?;
    let roots = [stored.scope.source];
    let region = Region {
        roots: &roots,
        edge: Some(guard),
    };
    let scopes = [stored.scope];
    let public = shape
        .plan()
        .inputs()
        .get(stored.input_port)
        .ok_or(missing)?
        .value();
    let length_bound = dag
        .row_length(stored.input_port, CompactPortKind::U8)
        .ok_or(missing)?;
    let extent = exact(length_bound, 0, None);
    let mut actions = BTreeMap::new();
    let mut measured = None;
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as Site;
        if block.iteration().is_none()
            && region.edge_precedes(shape, site)
            && let Some(([loan], output)) = operation(shape, site, Primitive::SequenceLength)
            && shape.borrowed_row(loan, site) == Some(public)
        {
            if measured.replace(site).is_some() {
                return Err((
                    site,
                    "stored branch has more than one input length measurement",
                ));
            }
            record(
                &mut actions,
                site,
                length(loan, output, site, CompactPortKind::U8, extent),
            )?;
        }
    }
    let input = RowFact {
        row: version(public, measured.ok_or(missing)?),
        kind: CompactPortKind::U8,
        extent,
    };
    for effect in &stored.effects {
        if !region.site(shape, effect.site) {
            return Err((
                effect.site,
                "stored write is outside its selected source branch",
            ));
        }
        record(&mut actions, effect.site, ActionProof::Writer)?;
    }
    cover_actions(shape, &scopes, &[], Some(region), &mut actions)
        .map_err(|(site, _)| (site, "stored bypass has an uncovered action or scope"))?;
    let backing = backing_requests(shape, &stored.effects, &actions)?;
    let publication = RowFact {
        row: selected_return,
        kind: CompactPortKind::U8,
        extent: stored.extent,
    };
    Ok(Certificate {
        guard,
        input,
        selected_return,
        publication,
        scopes,
        actions,
        backing,
    })
}

/// The short-input guard also funds the borrowed read that starts the
/// screening route. Its exact Bool alternatives feed the stored decision.
#[derive(Serialize)]
pub(in super::super) struct Prelude {
    length: RowVersion,
    guard: Site,
    decision: RowVersion,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
}

pub(in super::super) fn derive_prelude(
    shape: &Shape<'_, '_>,
    stored: &Certificate,
) -> Result<Prelude, Missing> {
    let missing = (
        stored.guard,
        "stored decision needs the short-input check over the measured public row",
    );
    let (decision, _, _) = shape.branch(stored.guard).ok_or(missing)?;
    let (small, length_at, measured, loan) = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as Site;
            if block.iteration().is_some() {
                return None;
            }
            let (test, _, _) = shape.branch(site)?;
            let [measured, threshold] = super::binary(shape, test, super::Op::U64Le, site)?;
            let (length_at, [loan]) =
                super::operands_for(shape, measured, Primitive::SequenceLength, site)?;
            if shape.u64(threshold)? < 7
                || shape.borrowed_row(loan, length_at) != Some(stored.input.row.value)
            {
                return None;
            }
            let (actual, [(short, _), _]) =
                shape.values_selected_by(decision, test, stored.guard)?;
            (actual == site && shape.boolean(short) == Some(true))
                .then_some((site, length_at, measured, loan))
        })
        .ok_or(missing)?;

    let mut actions = BTreeMap::new();
    record(
        &mut actions,
        length_at,
        length(
            loan,
            measured,
            length_at,
            CompactPortKind::U8,
            stored.input.extent,
        ),
    )?;
    let mut offsets = std::collections::BTreeSet::new();
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as Site;
        if block.iteration().is_some() || !shape.branch_edge_precedes(small, false, site) {
            continue;
        }
        let Some(([row, selector], result)) = operation(shape, site, Primitive::MatrixScalarAccess)
        else {
            continue;
        };
        let missing = (
            site,
            "screening prelude must read its guarded public eight-byte word",
        );
        let (base, offset) = constant_read(shape, selector, site).ok_or(missing)?;
        if (1..=8).contains(&offset)
            && offsets.insert(offset)
            && shape.kind(result) == Some(super::super::Kind::U8)
            && shape.borrowed_row(row, site) == Some(stored.input.row.value)
        {
            record(
                &mut actions,
                site,
                ActionProof::SpanRead {
                    row: super::row_fact(row, site, CompactPortKind::U8, stored.input.extent),
                    result: version(result, site),
                    selector,
                    word: base,
                    one_based_offset: offset,
                    guard: small,
                    guard_taken: false,
                },
            )?;
        } else {
            return Err(missing);
        }
    }
    if offsets.len() != 8 {
        return Err((small, "screening prelude needs one complete guarded word"));
    }
    Ok(Prelude {
        length: version(measured, length_at),
        guard: small,
        decision: version(decision, stored.guard),
        actions,
    })
}

fn constant_read(
    shape: &Shape<'_, '_>,
    mut value: super::Value,
    mut site: Site,
) -> Option<(super::Value, u64)> {
    let mut offset = 0_u64;
    loop {
        if let Some(base) = shape.u64(value) {
            return (base == 0).then_some((value, offset));
        }
        let [base, amount] = super::binary(shape, value, super::Op::U64Add, site)?;
        offset = offset.checked_add(shape.u64(amount)?)?;
        site = shape.site(value)?;
        value = base;
    }
}
