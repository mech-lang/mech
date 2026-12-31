//! Materialized, shape-preserving U16 row maps. Footprint follows all
//! actual inputs, including the original seed of a loop-carried rebase.
//! A map result has new backing and the same initialized element count.
use super::super::production_entry::{RowFact, RowVersion};
use super::{
    Action, CompactPortKind, Kind, Loop, Shape, Site, Value, writer_scope_coverage,
    reduced_literal_entry::{ActionProof, Stage},
    scan_rebase,
    scanned_cursor::induction::resources::{scan_rows, scan_values::Transport},
};
use crate::native_artifact::program::compact_invocation::production_work::WorkDag;
use std::collections::BTreeMap;

struct Map {
    collection: u32,
    cursor: u32,
    element: Value,
    source: scan_rows::MapSource,
}

pub(super) fn derive(
    dag: &mut WorkDag,
    rows: &Transport<'_, '_>,
    known: &mut BTreeMap<u32, RowFact>,
    scopes: &mut writer_scope_coverage::Coverage,
) -> BTreeMap<Site, ActionProof> {
    let shape = rows.shape;
    let plan = shape.plan();
    let maps: Vec<_> = (0..plan.collections().len() as u32)
        .filter_map(|id| candidate(shape, id))
        .collect();
    let sources: BTreeMap<_, _> = maps
        .iter()
        .map(|map| {
            let output = plan.collections()[map.collection as usize].output();
            (output.get(), map.source)
        })
        .collect();
    let mut actions = BTreeMap::new();
    let mut results = Vec::new();
    for map in maps {
        let Some(input) = scan_rows::mapped_input(dag, rows, map.source.input, known, &sources)
        else {
            continue;
        };
        let Some(extent) = input.extent.exact else {
            continue;
        };
        let Some(count) = dag.constant_value(extent) else {
            continue;
        };
        let Some(bytes) = count.checked_mul(u64::from(u16::BITS / 8)) else {
            continue;
        };
        let builder = &plan.collections()[map.collection as usize];
        let cursor = plan.iterations()[map.cursor as usize].as_ref();
        let result = RowFact {
            row: RowVersion {
                value: builder.output(),
                at: builder.finish(),
            },
            kind: CompactPortKind::U16Row,
            extent: scan_rows::exact(dag, count, None),
        };
        if known.contains_key(&result.row.value.get()) {
            continue;
        }
        scopes.include_counted(shape, dag, map.cursor, count);
        for (site, stage) in [
            (builder.begin(), Stage::Begin),
            (builder.push(), Stage::Push),
            (builder.finish(), Stage::Finish),
        ] {
            actions.insert(
                site,
                ActionProof::Collection {
                    cursor: map.cursor,
                    collection: map.collection,
                    stage,
                    finished: result,
                    copy_bytes: matches!(stage, Stage::Push).then(|| dag.constant(bytes)),
                },
            );
        }
        actions.insert(
            cursor.body(),
            ActionProof::MappedElement {
                cursor: map.cursor,
                input,
                element: map.element,
            },
        );
        results.push((result.row.value.get(), result));
    }
    known.extend(results);
    actions
}

fn candidate(shape: &Shape<'_, '_>, collection: u32) -> Option<Map> {
    let builder = &shape.plan().collections()[collection as usize];
    let &[cursor] = builder.generators() else {
        return None;
    };
    let Loop::Collection(generator) = &shape.plan().iterations()[cursor as usize] else {
        return None;
    };
    let (progress, source) = scan_rebase::row_map(shape, collection)?;
    let element = generator.element()?;
    if shape.kind(element) != Some(Kind::U16)
        || !matches!(shape.action(builder.begin()), Action::CollectionBegin { collection: id } if *id == collection)
        || !matches!(shape.action(builder.finish()), Action::CollectionFinish { collection: id } if *id == collection)
        || shape.facts.predecessors(progress.exit).ok()? != [progress.header]
        || !shape.current_precedes(&[progress.body], builder.push(), Some(cursor))
    {
        return None;
    }
    Some(Map {
        collection,
        cursor,
        element,
        source: scan_rows::MapSource {
            input: RowVersion {
                value: source,
                at: progress.initialize,
            },
            finish: builder.finish(),
        },
    })
}
