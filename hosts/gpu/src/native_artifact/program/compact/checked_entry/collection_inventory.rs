//! Canonical collection obligations at each proof layer.
use super::{
    super::{layout::Layout, recipes::Recipe},
    admission, collection, extent,
};
use crate::native_artifact::program::prepare::collection_progress::CollectionProgress;
use mech_engine::{
    ComprehensionKind,
    native_artifact::{
        NativeCollectionLoop, NativeCollectionResult as ResultKind,
        NativeCollectionSource as Source, NativeIterationAction as Action,
        NativeProgramArtifactPlan as Plan, NativeProgramFacts as Facts, NativeScalarKind,
    },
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
            .and_then(|recipe| collection::body_operation(plan, site, recipe));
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
        (Ok(cursor), Some(layout)) => match extent::resolve(facts, layout, cursor) {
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
                    2 => json!({"public_u8_length_port":payload}),
                    _ => unreachable!("checked atom vocabulary"),
                };
                json!({"status":"established", "domain":domain,
                    "first":atom(first_tag, first_value), "second":atom(second_tag, second_value),
                    "range_maximum":maximum})
            }
            Err(error) => unresolved(plan, error),
        },
        (Err(_), _) => json!({"status":"not assessed","dependency":"local cursor progression"}),
        (_, None) => json!({"status":"not assessed","dependency":"shared layout derivation"}),
    };
    let site = &plan.blocks()[builder.push() as usize];
    let (yield_schema, yields_byte) = if let Action::CollectionPush { value, .. } = site.action() {
        let ty = &plan.values()[value.get() as usize];
        (
            Some(ty.definition()),
            ty.scalar_kind() == Some(NativeScalarKind::U8),
        )
    } else {
        (None, false)
    };
    let output = plan.values()[builder.output().get() as usize].definition();
    let byte_builder = yields_byte
        && admission::port(output).is_ok_and(|p| p.admits_byte_row())
        && builder.kind() == ComprehensionKind::Matrix
        && matches!(builder.result(), ResultKind::Materialized);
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
    json!({
        "symbolic_extent":symbolic, "local_cursor":local, "entry_extent":entry,
        "body":body_analysis, "yield":{"push":builder.push(),"source":site.origin(),
            "schema":yield_schema,"u8_scalar":yields_byte,"result_schema":output,"byte_builder":byte_builder},
        "ownership":{"begin":builder.begin(),"finish":builder.finish(),"collection":generator.collection(),
            "parent_collection":builder.parent_collection(),"strategy":format!("{:?}",builder.kind()),
            "generators":builder.generators(),"materialized":matches!(builder.result(),ResultKind::Materialized),
            "status":"not assessed","dependency":"one private U8 builder with exact finish-to-publication identity"},
        "composition":if nested {
            json!({"status":"unresolved","dependency":"bound repeated activations and compose the enclosing loops"})
        } else {
            json!({"status":"not needed for this activation","dependency":"whole entry still requires one collection"})
        },
        "whole_entry":{"status":"not assessed per loop","dependency":"one reachable loop, checked body and owned publication"},
        "selected_code":{"status":"not assessed","dependency":"checked entry must reach native selection"}
    })
}
