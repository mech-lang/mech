//! Independent checked clients, ordinary source comparison and cross-host observations.
use super::*;
use mech_engine::{
    ProgramArtifact,
    draft16::{Optimizations, Program},
    resident::GraphNumericBackend,
};
use mech_runtime::{ResolvedSource, SourceDocument, SourceRequest, SourceResolver};
use mech_syntax::document::{ParseConfig, Revision};
use serde_json::{Value as Record, json};
use std::{
    cell::Cell,
    fs,
    io::Write,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

const MODULE: &str = r#"measure(n<u64>, xs<[cm_f64]:1,n>) => <m_f64> := xs[2].
<+ measure"#;
const CLIENT: &str = r#"+> meter/measure
@queue := feed://system/queue{:consume(next<u64>)}
same(x<u64>) => <u64> := x.
increment(x<u64>) => <u64> := x + 1u64.
<ticket!> ::= <{serial<u64>, distance<m_f64>}>
advance(v<ticket!>, d<m_f64>) => <ticket> :=
  ticket({serial: v.serial + 1u64, distance: v.distance + d}).
total(v<ticket>) => <m_f64> := v.distance.
serial(v<ticket>) => <u64> := v.serial.
<+ same
<+ increment
~adjust<u64 => u64> := same
~owner<ticket> := ticket({serial: 0u64, distance: 0<m>})
~last<u64> := 0
~distance<m_f64> := 0
~steps<u64> := 0
~> tick {
  width := adjust(@queue/next)
  word<u32> := 5
  last += word / 2
  owner = advance(owner, measure(xs: [50<cm> 125<cm>], n: width))
  distance = total(owner)
  steps = serial(owner)
}
last"#;

fn opt_name(opt: Optimizations) -> &'static str {
    if opt.lanes { "on" } else { "off" }
}

fn evidence() -> Option<PathBuf> {
    std::env::var_os("MECH_QUEUE_EVIDENCE").map(PathBuf::from)
}

fn append(file: &str, record: &Record) {
    if let Some(dir) = evidence() {
        let mut out = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join(file))
            .unwrap();
        writeln!(out, "{record}").unwrap();
    }
}

fn source_host(q: &Queue) -> RuntimeBuilder {
    builder(q).source_resolver(
        mech_runtime::InMemorySourceResolver::new().with_string("./meter.mec", MODULE),
    )
}

#[derive(Debug, Clone, Default)]
struct NoSource(Arc<AtomicUsize>);
impl SourceResolver for NoSource {
    fn resolve(&self, request: &SourceRequest) -> MResult<Option<ResolvedSource>> {
        self.0.fetch_add(1, Ordering::Relaxed);
        panic!("loading a closed product requested {request:?}")
    }
}

struct Product {
    family: &'static str,
    graph: ProgramArtifact,
    bytes: Vec<u8>,
    evidence: Record,
}

impl Product {
    fn new(family: &'static str, opt: Optimizations, graph: ProgramArtifact, link: Record) -> Self {
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&graph).unwrap();
        let opt = opt_name(opt);
        let file = format!("{family}-{opt}.mech");
        let log = format!("{family}-{opt}.build");
        let guard = input_guard(&graph);
        let record = json!({
            "input_guard":guard,
            "family":family, "opt":opt, "compiler":std::env::var("MECH_TESTED_COMPILER").ok(),
            "program_revision":graph.revision(), "bytecode_sha256":hash(&bytes),
            "bytecode_file":file, "build_log":log, "link":link
        });
        eprintln!("queue build {record}");
        if let Some(dir) = evidence() {
            assert!(record["compiler"].as_str().is_some_and(|s| s.len() == 40));
            fs::write(dir.join(file), &bytes).unwrap();
            fs::write(dir.join(log), format!("{record}\n{:#?}", graph.nodes())).unwrap();
            append("products.jsonl", &record);
        }
        Self {
            family,
            graph,
            bytes,
            evidence: record,
        }
    }
}

fn retained(name: &str, text: &str) -> SourceDocument {
    SourceDocument::parse_resolved(
        &format!("queue://fixture/{name}.mec"),
        Revision(0),
        text,
        ParseConfig::default(),
    )
    .unwrap()
    .with_standalone_nominal_origin()
}

fn check(doc: &SourceDocument, name: &str, api: &[Interface]) -> Module {
    doc.canonical_frontend()
        .with_provider_bases([BASE])
        .check_module(
            &doc.document(),
            name,
            api,
            Some(mech_stdlib::source_catalog()),
        )
        .unwrap()
}

fn link(modules: impl IntoIterator<Item = Module>) -> Program {
    let mut linked = Program::default();
    for module in modules {
        linked.link(module).unwrap();
    }
    linked
}

fn emit_client(
    compiler: &mech_runtime::ProgramCompiler,
    roots: &[(usize, &str, &SourceDocument)],
    modules: impl IntoIterator<Item = Module>,
) -> ProgramArtifact {
    compiler
        .compile_linked_artifact(roots, 1, &link(modules))
        .unwrap()
        .into_artifact()
}

fn build(opt: Optimizations) -> Vec<Product> {
    let dir = std::env::temp_dir().join(format!(
        "mech-checked-client-{}-{}",
        std::process::id(),
        opt_name(opt)
    ));
    fs::create_dir(&dir).unwrap();
    let document = |name: &str, text: &str| {
        let path = dir.join(format!("{name}.mec"));
        fs::write(&path, text).unwrap();
        retained(name, &fs::read_to_string(&path).unwrap())
    };
    let meter = document("meter", MODULE);
    let main = document("main", CLIENT);
    let producer = check(&meter, "meter", &[]);
    let encoded = producer.interface().encode().unwrap();
    let wire = Interface::decode(&encoded).unwrap();
    assert_eq!(&wire, producer.interface());
    let checks = Cell::new(0);
    let client = |api: &Interface| {
        checks.set(checks.get() + 1);
        check(&main, "main", std::slice::from_ref(api))
    };
    // No implementation or resolver enters either client checker.
    let clients = [
        ("direct", client(producer.interface())),
        ("wire", client(&wire)),
    ];
    let checked = checks.get();
    assert_eq!(checked, 2);
    let mut products = Vec::new();
    let q = Queue::default();
    let compiler = builder(&q)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt);
    let roots = [(1, "meter", &meter), (0, "main", &main)];
    for (family, client) in clients {
        let graph = emit_client(&compiler, &roots, [producer.clone(), client]);
        let recompiles = checks.get() - checked;
        assert_eq!(recompiles, 0);
        let link = json!({
            "interface":family, "interface_hash":hash(&encoded), "client_checks":checked,
            "producer_sha256":hash(MODULE.as_bytes()),"client_sha256":hash(CLIENT.as_bytes()),
            "producer":format!("{:?}",meter.source().document()), "client":format!("{:?}",main.source().document()),
            "origin":wire.function("measure").unwrap().origin, "client_recompiles":recompiles,
            "linked":["meter","main"], "requested":[0], "emitted":graph.revision()
        });
        products.push(Product::new(family, opt, graph, link));
    }
    let ordinary = source_host(&q)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt)
        .compile_source_artifact(CLIENT)
        .unwrap();
    products.push(Product::new(
        "ordinary",
        opt,
        ordinary.artifact().clone(),
        Record::Null,
    ));
    assert!(q.state.lock().unwrap().prepared.is_empty());
    for name in ["meter.mec", "main.mec"] {
        fs::remove_file(dir.join(name)).unwrap();
    }
    fs::remove_dir(&dir).unwrap();
    assert!(!dir.exists());
    products
}

// Derive the expected failure address from the emitted graph, independently
// of the diagnostic. The width equality must guard the first scalar access.
fn input_guard(graph: &ProgramArtifact) -> String {
    use mech_engine::{ControlOperationBody as Op, ControlValue, ExecutableNodeBody};
    use sha2::{Digest, Sha256};
    let mut key = Sha256::new();
    key.update(b"mech-state-unit-v1");
    key.update(1u64.to_le_bytes());
    key.update(6u64.to_le_bytes());
    key.update(b"length");
    key.update(1i32.to_le_bytes());
    for _ in 0..2 {
        key.update(1u64.to_le_bytes());
        key.update([1]);
    }
    let metres: [u8; 32] = key.finalize().into();
    let distance = graph
        .outputs()
        .iter()
        .find(|out| {
            out.name == "distance"
                || out
                    .interactive_binding
                    .as_ref()
                    .is_some_and(|b| b.lexical_name == "distance")
        })
        .unwrap();
    assert_eq!(
        graph.slot_unit_key(distance.source),
        Some(metres),
        "{distance:?}"
    );
    let states: Vec<_> = graph
        .slots()
        .iter()
        .filter(|s| s.role == mech_engine::SlotRole::State)
        .map(|s| graph.schemas().get(s.schema).unwrap().body())
        .collect();
    let owners = states
        .iter()
        .filter(|body| {
            matches!(
                body,
                mech_core::SchemaBody::Record(_) | mech_core::SchemaBody::Tuple(_)
            )
        })
        .count();
    assert_eq!(owners, 1, "one committed ticket: {states:?}");
    let mut guards = Vec::new();
    for node in graph.nodes() {
        let ExecutableNodeBody::Activation(control) = &node.body else {
            continue;
        };
        for arm in &control.arms {
            let block = &arm.body;
            let ops = &block.operations;
            for (i, op) in ops.iter().enumerate() {
                if !matches!(op.body, Op::Assert) {
                    continue;
                }
                let is = |index: usize, name: &str| {
                    matches!(&ops[index].body,
                    Op::Operation { operation, .. } if operation.operation_name==name)
                };
                let [
                    ControlValue::Local {
                        block: id,
                        node: eq,
                    },
                ] = op.inputs.as_ref()
                else {
                    panic!("missing input condition")
                };
                assert_eq!(*id, block.id);
                let eq = ops.iter().position(|other| other.node == *eq).unwrap();
                assert!(eq < i && is(eq, "eq"));
                let [
                    ControlValue::Local {
                        block: scope,
                        node: width,
                    },
                    ControlValue::Constant(_),
                ] = ops[eq].inputs.as_ref()
                else {
                    panic!("expected measured width and fixed row length")
                };
                assert_eq!(*scope, block.id);
                assert!(
                    ops[..eq]
                        .iter()
                        .any(|v| v.node == *width && matches!(v.body, Op::Match(_)))
                );
                assert!((0..eq).any(|j| is(j, "add")));
                assert!(!(0..i).any(|j| is(j, "scalar")));
                assert!(is(i + 1, "scalar") && is(i + 2, "rescale-f64"));
                guards.push(format!(
                    "LexicalIntegrity {{ node: {:?}, block: {:?}, local: {} }}",
                    node.node, block.id, op.node
                ));
            }
        }
    }
    assert_eq!(guards.len(), 1);
    guards.pop().unwrap()
}

fn execute(
    executor: &GraphNumericBackend,
    opt: Optimizations,
    product: &Product,
    load: &str,
    metres: f64,
) {
    let source = load == "source";
    let bytes = load.ends_with("-bytes") || load == "decoded";
    let resolver = NoSource::default();
    let activate = |mode: &str| {
        executor.reset_stats();
        let q = Queue::default();
        q.state.lock().unwrap().items = VecDeque::from([2, 1]);
        let host = if source {
            source_host(&q)
        } else {
            builder(&q).source_resolver(resolver.clone())
        };
        let mut rt = host.build().unwrap();
        rt.set_graph_optimizations(opt);
        grant(&mut rt, mode);
        let result = if source {
            rt.load_source_program(CLIENT, Retained)
        } else if bytes {
            rt.load_bytecode_program(&product.bytes, Retained)
        } else {
            rt.load_compiled_program(product.graph.clone(), Retained)
        };
        (rt, q, result)
    };
    let (denied, q, refused) = activate("read");
    let mut row = assert_denied(&denied, &q, refused.unwrap_err());
    let denied = executor.stats();
    assert_eq!(denied, Default::default());
    row["denied_dispatches"] = json!(denied.dispatched_kernels);
    let (mut rt, q, loaded) = activate("consume");
    let revision = loaded.unwrap().info.program_revision.unwrap();
    assert_eq!(revision, product.graph.revision());
    let backend = executor.name();
    let options = opt_name(opt);
    eprintln!("load={load} backend={backend} opt={options} revision={revision:?}");
    row["compiler"] = product.evidence["compiler"].clone();
    row["program_revision"] = json!(revision);
    row["backend"] = json!(backend);
    row["opt"] = json!(options);
    row["load"] = json!(load);
    row["log"] = json!("queue.log");
    if bytes {
        row["bytecode_sha256"] = json!(hash(&product.bytes));
    }
    if product.family != "ordinary" {
        row["link_log"] = product.evidence["build_log"].clone();
        row["client_recompiles"] = product.evidence["link"]["client_recompiles"].clone();
    }
    assert_eq!(executor.stats().calls, [0; 4]);
    let guard = input_guard(&product.graph);
    // One private state record, independently advanced and read on each commit.
    row["owner_cells"] = json!(1);
    turns(&mut rt, &q, metres, &guard, |_| executor.stats(), &mut row);
    let work = executor.stats();
    assert_eq!(work.calls, [2, 0, 0, 0]);
    let lanes = if backend == "interpreter" {
        (2, 0)
    } else {
        (0, 2)
    };
    assert_eq!((work.host_lanes, work.dispatched_lanes), lanes);
    assert!(executor.take_error().is_none());
    row["calls"] = json!(work.calls);
    row["host_lanes"] = json!(work.host_lanes);
    row["dispatched_lanes"] = json!(work.dispatched_lanes);
    row["kernels"] = json!(work.dispatched_kernels);
    row["readbacks"] = json!(work.device_readbacks);
    row["resolver_calls"] = json!(resolver.0.load(Ordering::Relaxed));
    if backend == "gpu" {
        assert!(work.dispatched_kernels > 0 && work.device_readbacks > 0);
        row["adapter"] = json!(ADAPTER.with_borrow(|a| a.clone().expect("identified hardware")));
        row["hardware"] = json!(true);
        row["fallback"] = json!(work.host_lanes != 0);
    }
    eprintln!("queue result {row}");
    if product.family != "relink" {
        append("in-process.jsonl", &row);
    }
}

pub(super) fn run() {
    // Write all six records before activating even the first product.
    let off = build(Optimizations::NONE);
    let on = build(Optimizations::ALL);
    crate::each_recovery_executor(|executor, opt| {
        executor.with(|| {
            let products = if opt.lanes { &on } else { &off };
            for product in products {
                let loads: &[_] = match product.family {
                    "ordinary" => &["source", "compiled", "decoded"],
                    "direct" => &["direct-artifact", "direct-bytes"],
                    "wire" => &["wire-artifact", "wire-bytes"],
                    _ => unreachable!(),
                };
                for load in loads {
                    execute(executor, opt, product, load, 1.25);
                }
            }
        })
    });
}

#[test]
fn checked_links_refuse_stale_inputs_and_keep_earlier_bytes_independent() {
    let meter = retained("meter", MODULE);
    let main = retained("main", CLIENT);
    let checked = check(&meter, "meter", &[]);
    let api = Interface::decode(&checked.interface().encode().unwrap()).unwrap();
    let original = check(&main, "main", std::slice::from_ref(&api));
    let mut missing = Program::default();
    let failure = missing.link(original.clone()).unwrap_err();
    assert!(
        failure
            .message
            .contains("missing or incompatible implementation"),
        "{failure:?}"
    );
    let mut incompatible = Program::default();
    let mismatch = retained("meter", &MODULE.replace("=> <m_f64>", "=> <cm_f64>"));
    incompatible.link(check(&mismatch, "meter", &[])).unwrap();
    let failure = incompatible.link(original.clone()).unwrap_err();
    assert!(
        failure
            .message
            .contains("missing or incompatible implementation"),
        "{failure:?}"
    );
    let mut wrong_policy = Program::default();
    wrong_policy
        .link(check(
            &meter.clone().with_ieee_intermediates(true),
            "meter",
            &[],
        ))
        .unwrap();
    let failure = wrong_policy.link(original.clone()).unwrap_err();
    assert!(failure.message.contains("float policy"), "{failure:?}");
    let q = Queue::default();
    let compiler = builder(&q)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(Optimizations::NONE);
    let program = link([checked, original.clone()]);
    let stale = retained("main", &CLIENT.replace("125<cm>", "100<cm>"));
    let failure = compiler
        .compile_linked_artifact(&[(1, "meter", &meter), (0, "main", &stale)], 1, &program)
        .err()
        .unwrap();
    assert!(
        format!("{failure:?}").contains("stale-module"),
        "{failure:?}"
    );
    assert_eq!(q.state.lock().unwrap().preflights, 0);
    let product = |program: &Program, doc: &SourceDocument| {
        let graph = compiler
            .compile_linked_artifact(&[(1, "meter", doc), (0, "main", &main)], 1, program)
            .unwrap()
            .artifact()
            .clone();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&graph).unwrap();
        Product {
            family: "relink",
            graph,
            bytes,
            evidence: Record::Null,
        }
    };
    let before = product(&program, &meter);
    let changed = retained("meter", &MODULE.replace("xs[2]", "xs[1]"));
    let replacement = check(&changed, "meter", &[]);
    let client = if replacement.interface() == &api {
        eprintln!("same interface, relinking original client");
        original
    } else {
        let mut stale = Program::default();
        stale.link(replacement.clone()).unwrap();
        assert!(stale.link(original).is_err());
        eprintln!("changed interface, old client rejected");
        check(&main, "main", std::slice::from_ref(replacement.interface()))
    };
    let after = product(&link([replacement, client]), &changed);
    assert_ne!(before.bytes, after.bytes);
    let executor = GraphNumericBackend::new(None, false, false);
    executor.with(|| {
        execute(
            &executor,
            Optimizations::NONE,
            &after,
            "changed-bytes",
            0.50,
        );
        execute(
            &executor,
            Optimizations::NONE,
            &before,
            "original-bytes",
            1.25,
        );
    });
}

#[test]
fn temporal_linked_value_and_call_retain_the_defining_producer() {
    use mech_core::ValueDataDraft as Data;
    let sensor = |name: &str, n: u64| {
        retained(
            name,
            &format!(
                "gps<u64> := 1\n~count<u64> := {n}\n~> gps {{ count += 1u64 }}\n\
        next(x<u64>) => <u64> := x + 1u64.\n<+ gps\n<+ count\n<+ next"
            ),
        )
    };
    let north = sensor("north", 7);
    let south = sensor("south", 30);
    let relay = retained(
        "relay",
        "+> fix := north/gps\n+> n := north/count\n+> apply := north/next\n<+ fix\n<+ n\n<+ apply",
    );
    let source = "+> relay\n+> south\nresult<u64 ~ :on(relay/fix)> := relay/apply(relay/n)\n(relay/n,result,south/count)";
    let main = retained("main", source);
    let a = check(&north, "north", &[]);
    let b = check(&south, "south", &[]);
    let roots = [
        (1, "north", &north),
        (2, "south", &south),
        (3, "relay", &relay),
        (0, "main", &main),
    ];
    for wire in [false, true] {
        let api = |m: &Module| {
            if wire {
                Interface::decode(&m.interface().encode().unwrap()).unwrap()
            } else {
                m.interface().clone()
            }
        };
        let bridge = check(&relay, "relay", &[api(&a)]);
        let dependencies = [api(&bridge), api(&b)];
        let wrong = source.replace(":on(relay/fix)", ":on(south/gps)");
        let err = Module::compile("main", &wrong, &dependencies).unwrap_err();
        assert!(err.contains("temporal-contract"), "{err:?}");
        let client = check(&main, "main", &dependencies);
        let stricter = retained(
            "north",
            &north
                .source()
                .to_contiguous_string()
                .replace("next(x<u64>)", "next(x<u64 ~ :fixed>)"),
        );
        let mut stale = link([check(&stricter, "north", &[])]);
        assert!(stale.link(bridge.clone()).is_err());
        crate::each_recovery_executor(|ex, opt| {
            let host = || RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog());
            let compiler = host()
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opt);
            let graph = emit_client(
                &compiler,
                &roots,
                [a.clone(), b.clone(), bridge.clone(), client.clone()],
            );
            let bytes = mech_engine::encode_program_artifact_bytecode_v1(&graph).unwrap();
            for decoded in [false, true] {
                let mut rt = host().build().unwrap();
                rt.set_graph_optimizations(opt);
                ex.with(||{
                    let loaded=if decoded {rt.load_bytecode_program(&bytes,Retained)}
                    else {rt.load_compiled_program(graph.clone(),Retained)}.unwrap();
                    assert_eq!(loaded.info.program_revision,Some(graph.revision()));
                    let result=rt.program_output_value().unwrap().unwrap().value().canonical_data_draft().unwrap();
                    assert_eq!(result,Data::Tuple(Box::new([7,8,30].map(Data::U64))));
                    eprintln!("linked wire={wire} decoded={decoded} {} {opt:?} revision={:?} outputs={result:?}",ex.name(),graph.revision());
                });
            }
        });
    }
}
