use super::*;
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};

fn each_plan(source: &str, check: impl Fn(&NativeProgramFacts<'_>)) {
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0x50415448), Revision(1), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.is_strictly_clean(), "{:?}", parsed.diagnostics);
    let catalog = mech_stdlib::source_catalog();
    let original = mech_engine::CanonicalSourceFrontend
        .compile_document_with_catalog(
            &DocumentSyntax::cast(parsed.syntax()).unwrap(),
            catalog.clone(),
        )
        .unwrap()
        .compile_artifact()
        .unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    for artifact in [original, decoded] {
        let plan = mech_engine::native_artifact::lower_native_program_artifact(&artifact, &catalog)
            .unwrap();
        let facts = plan.facts();
        check(&facts);
    }
}

fn assert_schedules(source: &str, expected: usize) {
    each_plan(source, |facts| {
        let count = facts
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .filter(
                |(i, it)| matches!(it,Loop::Tail(tail) if prove(facts, *i as u32, tail).is_some()),
            )
            .count();
        assert_eq!(count, expected);
    });
}

fn distance_module() -> String {
    let module =
        include_str!("../../../../../../src/stdlib/source/graph/search/undirected-distances.mec");
    let mut source = String::from("u64-max := 18446744073709551615u64\n");
    for line in module.lines().filter_map(|l| l.strip_prefix("  ")) {
        if !line.starts_with("<+") {
            source.push_str(line);
            source.push('\n');
        }
    }
    source
}

#[test]
fn relaxation_proof_requires_both_transfers_and_exact_stopping_condition() {
    let mut source = distance_module();
    source.push_str("n := size<u64>\ng<weighted-edges> := [(i,1,i) | i <- 1u64..=n]\nresult := distances(g,n,1)\nresult\n");
    assert_schedules(&source, 1);
    assert_schedules(
        &source
            .replace("relax", "update")
            .replace("settle", "converge"),
        1,
    );
    assert_schedules(&source.replace("cost[a] + w", "cost[b] + w"), 0);
    assert_schedules(&source.replace("v < cost[i]", "v > cost[i]"), 0);
    assert_schedules(&source.replace("length > 0", "length > 1"), 0);
}

#[test]
fn symbolic_projection_requires_invariant_topology_and_pair_order() {
    let mut text = distance_module();
    text.push_str(r#"fields := [i | i <- 1u64..=size<u64>]
width := fields[1]
nodes := fields[2]
terminals := [fields[3] fields[4] fields[5]]
fixed<weighted-edges> := [(fields[6],fields[7],fields[8]) | j <- 1u64..=1]
indices := [i | i <- 10u64..=fields_length, (i - 10) % 3 == 0, i <= fields[9] * 3 + 9]
initial := [fields[i] | i <- 10u64..=fields_length, i > fields[9] * 3 + 9]
reduce(depth<u64>, weights<[u64]:1,_>) => output<[u64]:1,_> :=
  output := (depth == 0)?
    | true => weights
    | * => reduce(depth - 1,[d | j <- 1u64..=width,
      variable<weighted-edges> := [(fields[i],fields[i + 1],w) | i <- indices, w := weights[fields[i + 2]], w < infinity],
      net<weighted-edges> := [variable fixed],
      d <- pair-distances(net,nodes,terminals)]).

answer := reduce(4,initial)
answer
"#);
    let source = text.as_str();
    let check = |text: &str, expected: bool| {
        each_plan(text, |facts| {
            let plan = facts.plan();
            let mut found = false;
            for (index, it) in plan.iterations().iter().enumerate() {
                let Loop::Collection(g) = it else { continue };
                let Some(owner) = g.parent() else { continue };
                let Loop::Tail(t) = &plan.iterations()[owner as usize] else {
                    continue;
                };
                // The batch reads the row projected from the enclosing
                // tail carrier. All other captures are immutable roots.
                let inputs = plan
                    .blocks()
                    .iter()
                    .filter_map(|block| {
                        if let Action::Structural { source, output, .. } = block.action()
                            && *source == t.carrier()
                            && matches!(
                                plan.values()[output.get() as usize].definition().body(),
                                S::Matrix { .. }
                            )
                        {
                            Some(*output)
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>();
                found |= certificate::project(facts, index as u32, &inputs).is_some();
            }
            assert_eq!(found, expected);
        });
    };
    check(source, true);
    check(
        &source
            .replace("weights", "prices")
            .replace("reduce", "iterate"),
        true,
    );
    check(
        &source.replace("fields[i],fields[i + 1],w", "w,fields[i + 1],w"),
        false,
    );
    check(&source.replace("w < infinity", "w > 0"), false);
    check(&source.replace("[d | j", "[d + 1 | j"), false);
}
