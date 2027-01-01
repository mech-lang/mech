use super::{
    super::{flow::successors, layout::Layout, recipes},
    bounded, collection_inventory, countdown,
};
use crate::native_artifact::program::prepare::numeric_phase::clipped_progress::ClippedProgress;
use mech_engine::native_artifact::{
    NativeControlLoop as Loop, NativeIterationAction as Action, NativeMatchAction as Scalar,
    NativeProgramFacts as Facts, NativeProgramReadRole as Role,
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
fn components(
    edges: &[Vec<usize>],
    roots: impl IntoIterator<Item = usize>,
) -> (BTreeSet<usize>, Vec<Vec<usize>>) {
    let mut incoming = vec![Vec::new(); edges.len()];
    for (s, destinations) in edges.iter().enumerate() {
        for &d in destinations {
            incoming[d].push(s)
        }
    }
    let mut seen = BTreeSet::new();
    let mut post = Vec::new();
    let mut stack: Vec<_> = roots.into_iter().map(|site| (site, false)).collect();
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
fn layout_family(body: &mech_core::SchemaBody) -> String {
    use mech_core::SchemaBody as B;
    match body {
        B::Matrix { element, .. } => format!("Matrix<{}>", layout_family(element)),
        B::Record(_) => "Record".into(),
        B::Tuple(_) => "Tuple".into(),
        B::Enum { .. } => "Enum".into(),
        B::UnsignedInteger(width) => format!("U{}", format!("{width:?}").trim_start_matches('W')),
        other => format!("{other:?}"),
    }
}

pub(super) fn operation_label(action: &Action) -> String {
    match action {
        Action::LibraryCall { template, .. } => format!("{:?}", template.primitive()),
        Action::Scalar(Scalar::Primitive { op, .. }) => format!("{op:?}"),
        Action::Scalar(Scalar::Copy { .. }) => "Copy".into(),
        Action::Scalar(Scalar::None) => "None".into(),
        a => format!("{a:?}")
            .split([' ', '{', '('])
            .next()
            .unwrap()
            .to_owned(),
    }
}

pub(in crate::native_artifact::program) fn inspect(
    facts: &Facts<'_>,
    frames: &super::BufferFrames,
) -> Value {
    let plan = facts.plan();
    let edges: Vec<_> = plan
        .blocks()
        .iter()
        .map(|b| successors(b.terminator()))
        .collect();
    let (reachable, scc) = components(&edges, [plan.entry() as usize]);
    let total_scc = if reachable.len() == edges.len() {
        scc.len()
    } else {
        components(&edges, 0..edges.len()).1.len()
    };
    let frames = super::buffer_frames(facts, frames);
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
    let external_values: BTreeMap<_, _> = plan
        .inputs()
        .iter()
        .map(|p| p.value())
        .chain(plan.constants().iter().map(|c| c.value()))
        .map(|value| (value.get(), value))
        .collect();
    let mut value_layouts = BTreeMap::new();
    for id in &values {
        let schema = plan.values()[*id as usize].definition();
        let body = schema.body();
        let supported = bounded::supported_layout(body);
        let family = layout_family(body);
        let producers: Vec<_> = facts
            .definition_sites(*id)
            .unwrap_or(&[])
            .iter()
            .filter_map(|d| d.site())
            .filter(|s| reachable.contains(&(*s as usize)))
            .take(2)
            .collect();
        let origin = producers
            .first()
            .map(|&site| (site, "producer"))
            .or_else(|| {
                facts
                    .read_roles(*external_values.get(id)?)
                    .ok()?
                    .iter()
                    .find_map(|role| {
                        let site = match *role {
                            Role::Action(s) | Role::Terminator(s) => s,
                            Role::CollectionSource(i)
                            | Role::LoopSeed(i)
                            | Role::LoopNext(i)
                            | Role::LoopReturned(i) => {
                                plan.iterations().get(i as usize)?.as_ref().header()
                            }
                            _ => return None,
                        };
                        reachable
                            .contains(&(site as usize))
                            .then_some((site, "use"))
                    })
            });
        count(
            &mut value_layouts,
            format!("{family} (supported={supported})"),
            json!({"value":id, "schema":schema, "producer_sites":producers,
                "origin":origin.map(|(s,_)|plan.blocks()[s as usize].origin()),"origin_kind":origin.map(|(_,k)|k),
                "public_port":plan.inputs().iter().position(|p|p.value().get()==*id)}),
        )
    }
    let mut families = BTreeMap::new();
    let mut operation_counts = BTreeMap::new();
    let mut total_operations = BTreeMap::new();
    for block in plan.blocks() {
        *total_operations
            .entry(operation_label(block.action()))
            .or_insert(0u64) += 1;
    }
    let mut layout_counts = BTreeMap::new();
    let mut buffer_transitions = BTreeMap::new();
    let mut unsupported_transitions = BTreeMap::new();
    let mut collection_bodies = BTreeMap::<u32, collection_inventory::Body>::new();
    let ports = plan.inputs().iter().enumerate().map(|(index, port)| {
        json!({"port":index, "value":port.value().get(), "name":port.name(), "entry_fact":if super::admission::bytes(port.ty().definition().body()) {"borrowed byte row"} else {"input"}})
    }).collect::<Vec<_>>();
    for &site in &reachable {
        let b = &plan.blocks()[site];
        let origin = json!({"site":site,"source":b.origin()});
        let label = operation_label(b.action());
        *operation_counts.entry(label.clone()).or_insert(0u64) += 1;
        if let Action::LibraryCall {
            template,
            operands,
            output,
        } = b.action()
            && recipes::uses_buffer_recipe(template.primitive())
        {
            count(
                &mut buffer_transitions,
                label.clone(),
                json!({"site":site, "source":b.origin(),
                "iteration":b.iteration(),"operands":operands.iter().map(|v|v.get()).collect::<Vec<_>>(),"output":output.get()}),
            );
        }
        let Ok(layout) = &layout else { continue };
        let recipe = recipes::derive(plan, layout, site);
        if let Some(id) = b.iteration()
            && matches!(plan.iterations()[id as usize], Loop::Collection(_))
        {
            collection_bodies
                .entry(id)
                .or_default()
                .observe(plan, site, recipe.as_ref());
        }
        let result = recipe.map_err(|e| e.to_string()).and_then(|recipe| {
            let class = bounded::classify(plan, site, &recipe);
            if let recipes::Recipe::Buffer { operation, .. } = &recipe
                && class.is_err()
            {
                count(
                    &mut unsupported_transitions,
                    format!("{operation:?}"),
                    origin.clone(),
                );
            }
            class.map_err(str::to_owned)
        });
        match result {
            Ok(class) => count(&mut layout_counts, format!("{class:?}"), origin),
            Err(reason) => count(&mut families, format!("{label}: {reason}"), origin),
        }
    }
    let maps = std::cell::OnceCell::new();
    let mut loops = Vec::new();
    let mut loop_gaps = BTreeMap::new();
    let mut nested = 0;
    let mut collection_layers = BTreeMap::<&str, BTreeMap<String, u64>>::new();
    let mut collection_builders = BTreeMap::new();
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
        let proof = match (frames, l) {
            (Ok(frames), Loop::Tail(_)) => {
                maps.get_or_init(|| crate::native_artifact::program::prepare::numeric_maps::Layout::derive_with_facts(facts))
                    .as_ref().map_err(|why| (h, *why))
                    .and_then(|layout| ClippedProgress::derive_roles(facts, layout, frames, facts.scalar_aggregates(), id as u32))
                    .map(|p| json!({
                        "status":"established", "input_port":p.input_port, "K":p.chunk, "cursor_field":p.cursor_field, "guard":p.guard
                    }))
            }
            (_, Loop::Collection(_)) => Err((h, "local cursor, entry extent and composition are reported separately")),
            (Err(_), _) => Err((h, "semantic buffer frames unavailable")),
            _ => Err((h, "counted iteration requires another bound")),
        }.unwrap_or_else(|(site, reason)| {
            let origin = json!({"site":site, "source":plan.blocks()[site].origin()});
            count(&mut loop_gaps, reason.into(), origin.clone());
            json!({"status":"unresolved", "obligation":reason, "at":origin})
        });
        let collection = if let Loop::Collection(generator) = l {
            let id = id as u32;
            let report = collection_inventory::inspect(
                facts,
                layout.as_ref().ok(),
                id,
                generator,
                collection_bodies.get(&id),
            );
            for layer in [
                "local_cursor",
                "entry_extent",
                "body",
                "composition",
                "collection_only_composition",
                "enclosing_tail_composition",
                "ownership",
                "whole_entry",
                "selected_code",
            ] {
                let status = report[layer]["status"]
                    .as_str()
                    .expect("collection layer status");
                *collection_layers
                    .entry(layer)
                    .or_default()
                    .entry(status.to_owned())
                    .or_insert(0) += 1;
            }
            let result = if report["yield"]["byte_builder"] == true {
                "U8 builder"
            } else {
                "requires another builder or layout"
            };
            *collection_layers
                .entry("yield")
                .or_default()
                .entry(result.into())
                .or_insert(0) += 1;
            let y = &report["yield"];
            let builder = report["ownership"]["strategy"]
                .as_str()
                .expect("collection strategy");
            let kind = y["unsigned_scalar_kind"].as_str().unwrap_or("other");
            let bytes = y["element_bytes"].as_u64();
            let key = format!("{builder} {kind}");
            let measured = collection_builders.entry(key).or_insert_with(|| {
                (0u64, json!({"strategy":builder,"kind":kind,"element_bytes":bytes,"typed_builder":y["typed_builder"]}))
            });
            measured.0 += 1;
            let status = if y["typed_builder"] == true {
                "eligible layout and yield"
            } else {
                "requires another builder or layout"
            };
            *collection_layers
                .entry("typed_builder")
                .or_default()
                .entry(status.into())
                .or_insert(0) += 1;
            Some(report)
        } else {
            None
        };
        loops.push(json!({
            "id":id, "kind":kind, "depth":depth, "parent":common.parent(), "header":h,
            "backedges":[[common.latch(),h]], "origin":common.origin(), "canonical_values":l, "proof":proof, "collection_analysis":collection
        }));
    }
    let collection_builders: BTreeMap<_, _> = collection_builders
        .into_iter()
        .map(|(key, (count, mut facts))| {
            facts["count"] = count.into();
            (key, facts)
        })
        .collect();
    let cycles: Vec<_> = scc
        .iter()
        .filter(|c| c.len() > 1 || edges[c[0]].contains(&c[0]))
        .map(|c| json!({"blocks":c.len(),"representative":c.iter().min()}))
        .collect();
    json!({"total_blocks":plan.blocks().len(),"reachable_blocks":reachable.len(),"total_scc":total_scc,"reachable_scc":scc.len(),"cyclic_scc":cycles,
        "total_values":plan.values().len(),
        "recipe_analysis":match &layout { Ok(_) => json!({"status":"assessed"}), Err(e) => json!({"status":"not assessed","dependency":e.to_string()}) },
        "reachable_value_layouts":value_layouts,"reachable_values":values.len(),"total_operations":total_operations,"reachable_operations":operation_counts,"layout_and_action_counts":layout_counts,"unsupported_action_families":families,
        "total_loops":plan.iterations().len(),"reachable_loops":loops.len(),"loops":loops,"nested_loops":nested,"loop_bound_families":loop_gaps,"collection_proof_layers":collection_layers,"collection_builders":collection_builders,
        "ownership":{"public_inputs":ports,"buffer_transition_sites":buffer_transitions,"unsupported_transition_families":unsupported_transitions,
            "whole_program_lineage":"not assessed","dependency":"checked layouts, certified control flow and consistent ownership are required for whole-program lineage"},
        "tail_collections":countdown_inventory(facts, &reachable, &edges, layout.as_ref().ok()),
        "work_resources":{"status":"not assessed","dependency":"source extent and accumulator lineage must be certified before collecting selected code"},
        "generated_helpers":{"status":"not assessed","dependency":"checked source admission refused before physical selection"}})
}

fn countdown_inventory(
    facts: &Facts<'_>,
    reachable: &BTreeSet<usize>,
    edges: &[Vec<usize>],
    layout: Option<&Layout>,
) -> Value {
    let plan = facts.plan();
    let mut parents = BTreeMap::<u32, usize>::new();
    let mut tails = BTreeMap::new();
    let mut cuts = BTreeSet::new();
    for (id, control) in plan.iterations().iter().enumerate() {
        let common = control.as_ref();
        if !reachable.contains(&(common.header() as usize)) {
            continue;
        }
        cuts.insert((common.latch(), common.header()));
        match control {
            Loop::Tail(tail) => {
                tails.insert(id as u32, tail);
            }
            Loop::Collection(cursor) => {
                let parent = std::iter::successors(cursor.parent(), |&id| {
                    plan.iterations()[id as usize].as_ref().parent()
                })
                .find(|&id| matches!(plan.iterations()[id as usize], Loop::Tail(_)));
                if let Some(parent) = parent {
                    *parents.entry(parent).or_default() += 1;
                }
            }
            _ => {}
        }
    }
    let Some(layout) = layout else {
        return json!({"status":"missing compact layouts","occurrences":parents});
    };
    let graph = reachable
        .iter()
        .map(|&site| {
            (
                site as u32,
                edges[site].iter().map(|&next| next as u32).collect(),
            )
        })
        .collect();
    let actions: Vec<_> = (0..plan.blocks().len())
        .map(|site| recipes::derive(plan, layout, site).unwrap_or(recipes::Recipe::None))
        .collect();
    let mut literal_seeds = Vec::new();
    for (&id, tail) in &tails {
        let seeds: Vec<_> = countdown::seed_lanes(facts, layout, tail).into_iter().filter_map(|(lane, atom)| {
            match atom {
                Some(crate::native_artifact::program::compact_invocation::collection_work::Atom::Literal(n)) => Some([lane as u64, n]),
                _ => None,
            }
        }).collect();
        if !seeds.is_empty() {
            literal_seeds.push(
                json!({"iteration":id,"origin":tail.origin(),"header":tail.header(),
                "initialize":tail.initialize(),"latch":tail.latch(),"seed_value":tail.seed().get(),
                "next_value":tail.next().get(),"lanes":seeds}),
            );
        }
    }
    let assessments: Vec<_> = parents.into_iter().map(|(id, occurrences)| {
        let tail = tails[&id];
        let countdown = match countdown::Pass::new(facts, layout, &actions, id, &graph, &cuts) {
            Ok(pass) => pass.inventory(),
            Err((site, reason)) => json!({"local_progress":false,"first_missing":{"site":site,"reason":reason}}),
        };
        let ancestors: Vec<_> = std::iter::successors(tail.parent(), |&id| plan.iterations()[id as usize].as_ref().parent()).collect();
        json!({"iteration":id,"origin":tail.origin(),"header":tail.header(),"latch":tail.latch(),
            "ancestors":ancestors,"collection_occurrences":occurrences,"countdown":countdown})
    }).collect();
    json!({"parents":assessments,"literal_seed_lanes":literal_seeds})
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
