use super::{
    super::{flow::successors, layout::Layout, recipes},
    bounded,
};
use crate::native_artifact::program::prepare::numeric_phase::clipped_progress::ClippedProgress;
use mech_engine::native_artifact::{
    NativeControlLoop as Loop, NativeIterationAction as Action, NativeMatchAction as Scalar,
    NativeProgramArtifactPlan as Plan, NativeProgramReadRole as Role,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn count(map: &mut BTreeMap<String, (u64, Value)>, label: String, origin: Value) {
    map.entry(label).or_insert((0, origin)).0 += 1;
}
fn reachable_read(role: Role, blocks: &BTreeSet<usize>, live_loop: impl Fn(u32) -> bool) -> bool {
    match role {
        Role::Action(site) | Role::Terminator(site) => blocks.contains(&(site as usize)),
        Role::CollectionSource(id)
        | Role::LoopSeed(id)
        | Role::LoopNext(id)
        | Role::LoopReturned(id) => live_loop(id),
        Role::Output(_) | Role::Effect(_) => true,
    }
}

// Two traversals over reachable edges. Store representatives instead of copying
// thousands of block IDs for the large acyclic portion.
fn components(edges: &[Vec<usize>], entry: usize) -> (BTreeSet<usize>, Vec<Vec<usize>>) {
    let mut incoming = vec![Vec::new(); edges.len()];
    for (s, destinations) in edges.iter().enumerate() {
        for &d in destinations {
            incoming[d].push(s)
        }
    }
    let mut seen = BTreeSet::new();
    let mut post = Vec::new();
    let mut stack = vec![(entry, false)];
    while let Some((s, after)) = stack.pop() {
        if after {
            post.push(s)
        } else if seen.insert(s) {
            stack.push((s, true));
            stack.extend(edges[s].iter().map(|&d| (d, false)));
        }
    }
    let mut visited = BTreeSet::new();
    let mut out = Vec::new();
    for &s in post.iter().rev() {
        if visited.contains(&s) {
            continue;
        }
        let mut component = Vec::new();
        let mut stack = vec![s];
        while let Some(d) = stack.pop() {
            if seen.contains(&d) && visited.insert(d) {
                component.push(d);
                stack.extend(incoming[d].iter().copied())
            }
        }
        out.push(component);
    }
    (seen, out)
}
pub(in crate::native_artifact::program) fn inspect(plan: &Plan) -> Value {
    let edges: Vec<_> = plan
        .blocks()
        .iter()
        .map(|b| successors(b.terminator()))
        .collect();
    let (reachable, scc) = components(&edges, plan.entry() as usize);
    let facts = plan.facts();
    let frames = facts.buffer_frame_owner_layouts().map(|p| p.0);
    let layout = Layout::derive(plan);
    let live_loop = |id: u32| {
        plan.iterations()
            .get(id as usize)
            .is_some_and(|l| reachable.contains(&(l.as_ref().header() as usize)))
    };
    let mut values: BTreeSet<u32> = plan
        .inputs()
        .iter()
        .map(|p| p.value().get())
        .chain(plan.outputs().iter().map(|p| p.value().get()))
        .collect();
    for id in 0..plan.values().len() as u32 {
        if facts.definition_sites(id).is_ok_and(|defs| {
            defs.iter()
                .filter_map(|d| d.site())
                .any(|s| reachable.contains(&(s as usize)))
        }) {
            values.insert(id);
        }
    }
    for c in plan.constants() {
        if facts.read_roles(c.value()).is_ok_and(|roles| {
            roles
                .iter()
                .any(|&role| reachable_read(role, &reachable, live_loop))
        }) {
            values.insert(c.value().get());
        }
    }
    for (id, l) in plan.iterations().iter().enumerate() {
        if live_loop(id as u32)
            && let Loop::Tail(t) = l
        {
            values.extend(
                [t.seed(), t.carrier(), t.next(), t.returned(), t.result()].map(|v| v.get()),
            );
        }
    }
    let mut value_layouts = BTreeMap::new();
    for id in &values {
        let body = plan.values()[*id as usize].definition().body();
        let supported = bounded::supported_layout(body);
        let full = format!("{body:?}");
        let family = if matches!(
            body,
            mech_core::SchemaBody::Matrix { .. }
                | mech_core::SchemaBody::Record(_)
                | mech_core::SchemaBody::Tuple(_)
                | mech_core::SchemaBody::Enum { .. }
        ) {
            full.split([' ', '{', '(']).next().unwrap()
        } else {
            &full
        };
        let producers: Vec<_> = facts
            .definition_sites(*id)
            .unwrap_or(&[])
            .iter()
            .filter_map(|d| d.site())
            .filter(|s| reachable.contains(&(*s as usize)))
            .take(2)
            .collect();
        count(
            &mut value_layouts,
            format!("{family} (supported={supported})"),
            json!({"value":id, "producer_sites":producers,
                "origin":producers.first().map(|s| plan.blocks()[*s as usize].origin())}),
        )
    }
    let mut families = BTreeMap::new();
    let mut operation_counts = BTreeMap::new();
    let mut layout_counts = BTreeMap::new();
    let mut buffer_transitions = BTreeMap::new();
    let mut unsupported_transitions = BTreeMap::new();
    let ports = plan.inputs().iter().enumerate().map(|(index, port)| {
        json!({"port":index, "value":port.value().get(), "name":port.name(), "entry_fact":"borrowed"})
    }).collect::<Vec<_>>();
    for &site in &reachable {
        let b = &plan.blocks()[site];
        let origin = json!({"site":site,"source":b.origin()});
        let label = match b.action() {
            Action::LibraryCall { template, .. } => format!("{:?}", template.primitive()),
            Action::Scalar(Scalar::Primitive { op, .. }) => format!("{op:?}"),
            Action::Scalar(Scalar::Copy { .. }) => "Copy".into(),
            Action::Scalar(Scalar::None) => "None".into(),
            a => format!("{a:?}")
                .split([' ', '{', '('])
                .next()
                .unwrap()
                .to_owned(),
        };
        *operation_counts.entry(label.clone()).or_insert(0u64) += 1;
        let result = match &layout {
            Ok(layout) => recipes::derive(plan, layout, site)
                .map_err(|e| e.to_string())
                .and_then(|recipe| {
                    let class = bounded::classify(plan, site, &recipe);
                    if let recipes::Recipe::Buffer { operation, operands, output } = &recipe {
                        let sample = json!({
                            "site":site, "source":b.origin(), "iteration":b.iteration(),
                            "operands":operands.iter().map(|v|v.get()).collect::<Vec<_>>(), "output":output.get()
                        });
                        let family = format!("{operation:?}");
                        count(&mut buffer_transitions, family.clone(), sample.clone());
                        if class.is_err() {
                            count(&mut unsupported_transitions, family, sample);
                        }
                    }
                    class.map_err(str::to_owned)
                }),
            Err(e) => Err(e.to_string()),
        };
        match result {
            Ok(class) => count(&mut layout_counts, format!("{class:?}"), origin),
            Err(reason) => count(&mut families, format!("{label}: {reason}"), origin),
        }
    }
    let mut loops = Vec::new();
    let mut loop_gaps = BTreeMap::new();
    let mut nested = 0;
    for (id, l) in plan.iterations().iter().enumerate() {
        let common = l.as_ref();
        let h = common.header() as usize;
        if !reachable.contains(&h) {
            continue;
        }
        let kind = match l {
            Loop::Tail(_) => "Tail",
            Loop::Iteration(_) => "Iteration",
            Loop::Collection(_) => "Collection",
        };
        let mut depth = 0;
        let mut parent = common.parent();
        while let Some(p) = parent {
            depth += 1;
            parent = plan.iterations()[p as usize].as_ref().parent()
        }
        nested += usize::from(depth > 0);
        let proof = match (&frames, l) {
            (Ok(frames), Loop::Tail(_)) => {
                ClippedProgress::derive(&facts, frames, facts.scalar_aggregates(), id as u32)
                    .map(|p| json!({
                        "status":"established", "K":p.chunk, "cursor_field":p.cursor_field, "guard":p.guard
                    }))
            }
            (Err(_), _) => Err((h, "semantic buffer frames unavailable")),
            _ => Err((h, "counted or collection iteration requires another bound")),
        }.unwrap_or_else(|(site, reason)| {
            let origin = json!({"site":site, "source":plan.blocks()[site].origin()});
            count(&mut loop_gaps, reason.into(), origin.clone());
            json!({"status":"unresolved", "obligation":reason, "at":origin})
        });
        loops.push(json!({
            "id":id, "kind":kind, "depth":depth, "parent":common.parent(), "header":h,
            "backedges":[[common.latch(),h]], "origin":common.origin(), "canonical_values":l, "proof":proof
        }));
    }
    let cycles: Vec<_> = scc
        .iter()
        .filter(|c| c.len() > 1 || edges[c[0]].contains(&c[0]))
        .map(|c| json!({"blocks":c.len(),"representative":c.iter().min()}))
        .collect();
    json!({"total_blocks":plan.blocks().len(),"reachable_blocks":reachable.len(),"total_scc":scc.len(),"cyclic_scc":cycles,
        "reachable_value_layouts":value_layouts,"reachable_values":values.len(),"reachable_operations":operation_counts,"layout_and_action_counts":layout_counts,"unsupported_action_families":families,
        "loops":loops,"nested_loops":nested,"loop_bound_families":loop_gaps,
        "ownership":{"public_inputs":ports,"buffer_transition_sites":buffer_transitions,"unsupported_transition_families":unsupported_transitions,
            "whole_program_lineage":"not assessed","dependency":"single public loan, one certified loop and supported source actions are required for accumulator lineage"},
        "work_resources":{"status":"not assessed","dependency":"source extent and accumulator lineage must be certified before collecting selected code"},
        "generated_helpers":{"status":"not assessed","dependency":"checked source admission refused before physical selection"}})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collection_source_reads_use_iteration_identity() {
        let blocks = BTreeSet::from([2]);
        let live_loop = |id| id == 7;
        assert!(reachable_read(
            Role::CollectionSource(7),
            &blocks,
            live_loop
        ));
        assert!(!reachable_read(
            Role::CollectionSource(2),
            &blocks,
            live_loop
        ));
        assert!(reachable_read(Role::Action(2), &blocks, live_loop));
    }
}
