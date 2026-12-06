//! Canonical collection obligations at each proof layer.
use super::{
    super::{layout::Layout, recipes::Recipe},
    admission::{self, LayoutDomain},
    collection, extent,
};
use crate::native_artifact::program::prepare::collection_progress::CollectionProgress;
use mech_engine::native_artifact::{
    NativeCollectionLoop, NativeCollectionResult as ResultKind, NativeCollectionSource as Source,
    NativeIterationAction as Action, NativeProgramArtifactPlan as Plan,
    NativeProgramFacts as Facts, NativeScalarKind,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Body {
    sites: u64,
    obligations: BTreeMap<&'static str, (u64, Value)>,
}
impl Body {
    pub fn observe(
        &mut self,
        plan: &Plan,
        site: usize,
        recipe: Result<&Recipe, &crate::native_artifact::NativeCompileError>,
    ) {
        let block = &plan.blocks()[site];
        if matches!(
            block.action(),
            Action::CollectionElement { .. } | Action::CollectionPush { .. } | Action::Latch { .. }
        ) {
            return;
        }
        self.sites += 1;
        let result = recipe
            .map_err(|_| "canonical recipe has no compact implementation")
            .and_then(|recipe| {
                collection::body_operation(plan, site, recipe, LayoutDomain::UnsignedRows)
            });
        if let Err(reason) = result {
            let entry = self.obligations.entry(reason).or_insert_with(|| {
                (0, json!({"site":site, "source":block.origin(), "action":super::inventory::operation_label(block.action())}))
            });
            entry.0 += 1;
        }
    }
}

fn unresolved(plan: &Plan, (site, reason): extent::Refusal) -> Value {
    json!({"status":"unresolved", "obligation":reason, "at":{"site":site,"source":plan.blocks()[site as usize].origin()}})
}

pub(super) fn inspect(
    facts: &Facts<'_>,
    layout: Option<&Layout>,
    id: u32,
    generator: &NativeCollectionLoop,
    body: Option<&Body>,
) -> Value {
    let plan = facts.plan();
    let builder = &plan.collections()[generator.collection() as usize];
    let cursor = CollectionProgress::derive(facts, id);
    let symbolic = match generator.source() {
        Source::Value(value) => json!({
            "source":"materialized value", "value":value.get(),
            "count":"length of captured source",
            "schema":plan.values()[value.get() as usize].definition()
        }),
        Source::U64Range(range) => json!({
            "source":"selected range", "prepare":range.prepare(),
            "origin":plan.blocks()[range.prepare() as usize].origin(),
            "kind":format!("{:?}",range.template().primitive()),
            "endpoints":range.operands().map(|value| value.get()),
            "before_begin":range.before_collection_begin()
        }),
    };
    let local = match cursor {
        Ok(c) => json!({
            "status":"established", "initial_index":0, "latch_increment":1,
            "initialize":c.initialize,"header":c.header,"element":c.body,
            "latch":c.latch,"exit":c.exit
        }),
        Err(error) => unresolved(plan, error),
    };
    let entry = match (cursor, layout) {
        (Ok(cursor), Some(layout)) => {
            match extent::resolve(facts, layout, cursor, LayoutDomain::UnsignedRows, None) {
                Ok(extent) => {
                    let [
                        domain,
                        first_tag,
                        first_value,
                        second_tag,
                        second_value,
                        maximum,
                    ] = extent.words();
                    let atom = |tag, payload| match tag {
                        0 => json!({"literal":payload}),
                        1 => json!({"public_u64_port":payload}),
                        2 => {
                            let body = plan.inputs()[payload as usize].ty().definition().body();
                            let kind = LayoutDomain::UnsignedRows
                                .row(body)
                                .expect("proved row atom");
                            if kind == crate::native_artifact::CompactPortKind::U8 {
                                json!({"public_u8_length_port":payload})
                            } else {
                                json!({"public_row_length_port":payload,"row_kind":format!("{kind:?}"),
                                "element_bytes":kind.element_bytes()})
                            }
                        }
                        _ => unreachable!("checked atom vocabulary"),
                    };
                    json!({"status":"established", "domain":domain,
                    "first":atom(first_tag, first_value), "second":atom(second_tag, second_value),
                    "range_maximum":maximum})
                }
                Err(error) => unresolved(plan, error),
            }
        }
        (Err(_), _) => json!({"status":"not assessed","dependency":"local cursor progression"}),
        (_, None) => json!({"status":"not assessed","dependency":"shared layout derivation"}),
    };
    let site = &plan.blocks()[builder.push() as usize];
    let (yield_schema, yielded) = if let Action::CollectionPush { value, .. } = site.action() {
        let ty = &plan.values()[value.get() as usize];
        (Some(ty.definition()), ty.scalar_kind())
    } else {
        (None, None)
    };
    let output = plan.values()[builder.output().get() as usize].definition();
    let materialized = matches!(builder.result(), ResultKind::Materialized);
    let typed = collection::builder_element(builder.kind(), materialized, output, yielded);
    let yields_byte = yielded == Some(NativeScalarKind::U8);
    let byte_builder = yields_byte && typed.is_ok();
    let row = |body| LayoutDomain::UnsignedRows.row(body);
    let result = row(output.body());
    let (source_kind, source_bytes) = match generator.source() {
        Source::Value(value) => {
            let kind = row(plan.values()[value.get() as usize].definition().body());
            (
                kind.and_then(admission::element),
                kind.and_then(|k| k.element_bytes()),
            )
        }
        Source::U64Range(_) => (Some(NativeScalarKind::U64), Some(8)),
    };
    let unsigned = yielded.filter(|kind| {
        matches!(
            kind,
            NativeScalarKind::U8
                | NativeScalarKind::U16
                | NativeScalarKind::U32
                | NativeScalarKind::U64
        )
    });
    let element_bytes = match unsigned {
        Some(NativeScalarKind::U8) => Some(1),
        Some(NativeScalarKind::U16) => Some(2),
        Some(NativeScalarKind::U32) => Some(4),
        Some(NativeScalarKind::U64) => Some(8),
        _ => None,
    };
    let body_analysis = match (layout, body) {
        (None, _) => json!({"status":"not assessed","dependency":"shared layout derivation"}),
        (Some(_), None) => json!({"status":"assessed","sites":0,"obligations":{}}),
        (Some(_), Some(body)) => {
            json!({"status":"assessed","sites":body.sites,"obligations":body.obligations})
        }
    };
    let nested = generator.parent().is_some()
        || builder.parent_collection().is_some()
        || builder.generators().len() != 1;
    let enclosing_tail = std::iter::successors(generator.parent(), |&id| {
        plan.iterations()[id as usize].as_ref().parent()
    })
    .find(|&id| {
        matches!(
            plan.iterations()[id as usize],
            mech_engine::native_artifact::NativeControlLoop::Tail(_)
        )
    });
    json!({
        "symbolic_extent":symbolic, "local_cursor":local, "entry_extent":entry,
        "source_element_kind":source_kind.map(|k| format!("{k:?}")),
        "source_element_bytes":source_bytes,
        "body":body_analysis, "yield":{"push":builder.push(),"source":site.origin(),
            "schema":yield_schema,"u8_scalar":yields_byte,"result_schema":output,"byte_builder":byte_builder,
            "unsigned_scalar_kind":unsigned.map(|k| format!("{k:?}")),"element_bytes":element_bytes,
            "result_element_kind":result.and_then(admission::element).map(|kind| format!("{kind:?}")),
            "result_element_bytes":result.and_then(|kind| kind.element_bytes()),
            "typed_builder":typed.is_ok(),"obligation":typed.err()},
        "ownership":{"begin":builder.begin(),"finish":builder.finish(),"collection":generator.collection(),
            "parent_collection":builder.parent_collection(),"strategy":format!("{:?}",builder.kind()),
            "generators":builder.generators(),"materialized":matches!(builder.result(),ResultKind::Materialized),
            "status":"not assessed","dependency":"scoped ownership for each unsigned row builder and exact identity for the published builder"},
        "composition":if nested {
            json!({"status":"unresolved","dependency":"bound repeated activations and compose the enclosing loops"})
        } else {
            json!({"status":"not needed for this activation","dependency":"whole-entry collection forest and one owned publication"})
        },
        "collection_only_composition": if enclosing_tail.is_some() {
            json!({"status":"blocked by enclosing Tail"})
        } else if nested {
            json!({"status":"not assessed per occurrence","dependency":"whole-entry collection forest and scoped ownership"})
        } else {
            json!({"status":"not needed for this activation"})
        },
        "enclosing_tail_composition": if let Some(tail) = enclosing_tail {
            json!({"status":"unresolved","tail":tail,"dependency":"enclosing Tail progress and repeated activation bounds"})
        } else {
            json!({"status":"no enclosing Tail"})
        },
        "whole_entry":{"status":"not assessed per loop","dependency":"checked collection forest, scoped ownership and one owned entry-level publication"},
        "selected_code":{"status":"not assessed","dependency":"checked entry must reach native selection"}
    })
}
