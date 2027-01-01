//! Compare a checked occurrence and its concrete specialization to the exact
//! graph consumer. No trace exists unless a test enables it on this thread.
use super::instruction::Site;
use super::*;
use crate::{CanonicalSourceFrontend, SourceSemanticAnchor as Anchor};
use mech_syntax::document::SyntaxNode;
use std::cell::RefCell;

#[derive(Debug, PartialEq)]
enum Evidence {
    Operation(CheckedBinary),
    Receiver(CheckedValue),
    Call(CheckedCall),
}

#[derive(Debug, PartialEq)]
struct Decision(Anchor, Evidence);

#[derive(Debug, PartialEq)]
struct Instance {
    root: Anchor,
    name: String,
    signature: Signature,
    summary: Summary,
    captures: BTreeSet<ConstantSource>,
}

impl Instance {
    fn new(module: &Module, f: &Function, summary: &Summary) -> Self {
        Self {
            root: Anchor::for_node(&module.source),
            name: format!("{}/{}", module.name, f.name),
            signature: f.signature.clone(),
            summary: summary.clone(),
            captures: f.module_inputs.clone(),
        }
    }
}

#[derive(Default)]
struct Trace {
    collections: BTreeMap<String, usize>,
    emitting: bool,
    selectors_bound: bool,
    late_selectors: usize,
    trap_selector: bool,
    declarations: Vec<(Anchor, String, Anchor)>,
    specializations: Vec<Instance>,
    checked: Vec<Decision>,
    bodies: Vec<usize>,
    uses: Vec<(usize, Option<u32>)>,
}

thread_local! {
    static TRACE: RefCell<Option<Trace>> = const { RefCell::new(None) };
}

fn tracing(f: impl FnOnce(&mut Trace)) {
    TRACE.with_borrow_mut(|trace| {
        if let Some(trace) = trace {
            f(trace);
        }
    });
}

pub(super) fn collecting(module: &Module) {
    tracing(|t| *t.collections.entry(module.name.clone()).or_default() += 1);
}

pub(crate) fn selectors_bound() {
    tracing(|trace| trace.selectors_bound = true);
}

pub(super) fn selector_lookup(name: &str) {
    tracing(|trace| {
        if trace.selectors_bound {
            trace.late_selectors += 1;
            if trace.trap_selector {
                panic!("late mutable selector resolution for {name}");
            }
        }
    });
}

pub(crate) struct Guard;
pub(crate) fn lowering() -> Guard {
    tracing(|t| t.emitting = true);
    Guard
}

impl Drop for Guard {
    fn drop(&mut self) {
        tracing(|t| t.emitting = false);
    }
}

pub(super) fn declared(module: &Module, node: &SyntaxNode, f: &Function) {
    tracing(|t| {
        let key = (
            Anchor::for_node(&module.source),
            format!("{}/{}", module.name, f.name),
            Anchor::for_node(node),
        );
        assert!(
            !t.emitting || !t.declarations.contains(&key),
            "late declaration {key:?}"
        );
        t.declarations.push(key);
    });
}

pub(super) fn checking(module: &Module, f: &Function, signature: &Signature) {
    tracing(|t| {
        if t.emitting {
            let root = Anchor::for_node(&module.source);
            let name = format!("{}/{}", module.name, f.name);
            assert!(
                !t.specializations
                    .iter()
                    .any(|s| s.root == root && s.name == name && s.signature == *signature),
                "late specialization {name} {signature:?}"
            );
        }
    });
}

pub(super) fn specialized(module: &Module, f: &Function, summary: &Summary) {
    tracing(|t| t.specializations.push(Instance::new(module, f, summary)));
}

pub(crate) fn inlined(module: &Module, f: &Function, summary: &Summary) {
    tracing(|t| {
        let instance = Instance::new(module, f, summary);
        assert!(
            t.declarations
                .iter()
                .any(|(root, name, _)| *root == instance.root && *name == instance.name)
        );
        t.bodies.push(
            t.specializations
                .iter()
                .position(|s| *s == instance)
                .expect("inlining without the original definition, specialization and obligations"),
        );
    });
}

pub(crate) enum Phase {
    Check,
    Emit(Option<u32>),
}

fn visit<T>(site: &Site<T>, phase: Phase, evidence: impl FnOnce(&T) -> Evidence) {
    tracing(|t| {
        let Some(node) = &site.source else { return };
        let at = Anchor::for_node(node);
        let decision = Decision(at, evidence(site.get().expect("missing evidence")));
        match phase {
            Phase::Check => t.checked.push(decision),
            Phase::Emit(edge) => {
                assert!(t.emitting);
                let key = t
                    .checked
                    .iter()
                    .position(|d| *d == decision)
                    .unwrap_or_else(|| panic!("changed decision {decision:?}"));
                t.uses.push((key, edge));
            }
        }
    });
}

pub(crate) fn operation(site: &Site<CheckedBinary>, phase: Phase) {
    visit(site, phase, |plan| Evidence::Operation(plan.clone()));
}
pub(crate) fn called(site: &Site<CheckedCall>, phase: Phase) {
    visit(site, phase, |plan| Evidence::Call(plan.clone()));
}
pub(crate) fn received(site: &Site<CheckedValue>, phase: Phase) {
    visit(site, phase, |plan| Evidence::Receiver(plan.clone()));
}

pub(super) fn request_call(site: &Site<CheckedCall>) {
    request(site, "call", |plan| Evidence::Call(plan.clone()));
}
pub(super) fn request_receiver(site: &Site<CheckedValue>) {
    request(site, "receiver", |plan| Evidence::Receiver(plan.clone()));
}
pub(super) fn request_write(site: &Site<CheckedValue>) {
    request(site, "provider write", |plan| {
        Evidence::Receiver(plan.clone())
    });
}
pub(super) fn request_operation(site: &Site<CheckedBinary>) {
    request(site, "operation", |plan| Evidence::Operation(plan.clone()));
}
fn request<T>(site: &Site<T>, kind: &str, make: impl FnOnce(&T) -> Evidence) {
    tracing(|t| {
        if t.emitting
            && let Some(node) = &site.source
        {
            let at = Anchor::for_node(node);
            let present = site.get().map(|p| make(p));
            if t.checked.iter().any(|decision| {
                decision.0 == at && present.as_ref().is_none_or(|p| *p == decision.1)
            }) {
                panic!("late {kind} resolution {at:?}");
            }
        }
    });
}

const LIB: &str = "plus(x<*T>) => <T> := x + 1.\n<+ plus";
const BODY: &str = r#"~x<f64> := 2.0
~> tick { x += 1.0 }
direct := x + 1.0
first := plus(x)
second := plus(first)
(direct, first, second)"#;

#[test]
fn checked_entry_points_consume_the_same_declarations_calls_and_operators() {
    for mode in ["local", "imported", "ordered", "interactive"] {
        TRACE.set(Some(Trace::default()));
        let mut program = Program::default();
        let mut roots = Vec::new();
        let mut imports = Vec::new();
        let mut frontend = CanonicalSourceFrontend;
        let declaration = if mode == "imported" {
            let lib = syntax::parse_document(LIB).unwrap();
            let module = frontend.check_module(&lib, "lib", &[], None).unwrap();
            let public = module.interface().clone();
            #[cfg(feature = "artifact-codec")]
            let public = Interface::decode(&public.encode().unwrap()).unwrap();
            imports.push(public);
            program.link(module).unwrap();
            roots.push((1, "lib", lib));
            "+> lib/plus"
        } else {
            LIB.split_once('\n').unwrap().0
        };
        let document = syntax::parse_document(&format!("{declaration}\n{BODY}")).unwrap();
        if mode == "interactive" {
            frontend = frontend.with_interactive_bindings();
        }
        let module = if mode == "ordered" {
            frontend
                .check_ordered_module_with_read_schemas(
                    &document,
                    "main",
                    &imports,
                    None,
                    None,
                    |_, _| Ok(None),
                )
                .unwrap()
        } else {
            frontend
                .check_module(&document, "main", &imports, None)
                .unwrap()
        };
        roots.push((0, "main", document));
        program.link(module).unwrap();
        let artifact = frontend
            .compile_resolved_sources(
                &roots,
                1,
                &program,
                Arc::new(mech_core::FunctionCatalog::empty()),
                Default::default(),
            )
            .unwrap()
            .compile_artifact()
            .unwrap();
        assert!(!artifact.nodes().is_empty());
        let trace = TRACE.take().unwrap();
        assert_eq!(trace.declarations.len(), 1);
        let (_, origin, at) = &trace.declarations[0];
        assert_eq!(
            origin,
            if mode == "imported" {
                "lib/plus"
            } else {
                "main/plus"
            }
        );
        assert_eq!(trace.specializations.len(), 1);
        assert_eq!(trace.bodies, [0, 0]);
        assert!(trace.specializations[0].summary.requires.is_empty());
        let mut calls = 0;
        let mut operations = 0;
        let mut receivers = 0;
        for (i, edge) in &trace.uses {
            let Decision(source, decision) = &trace.checked[*i];
            let action = match decision {
                Evidence::Call(call) => {
                    assert!(matches!(&call.target, Dispatch::Linked(id) if id == origin));
                    assert_eq!(call.signature, trace.specializations[0].signature);
                    calls += 1;
                    "inline"
                }
                Evidence::Operation(op) => {
                    assert!(op.operation.is_some());
                    operations += 1;
                    "numeric"
                }
                Evidence::Receiver(receiver) => {
                    assert_eq!(receiver.site, Destination::Initializer);
                    receivers += 1;
                    "store"
                }
            };
            eprintln!(
                "{mode} {origin} definition={at:?} occurrence={source:?} decision={i} edge={edge:?} action={action}"
            );
        }
        assert_eq!(calls, 2);
        assert_eq!(operations, 4);
        assert!(receivers >= 3);
        assert!(trace.uses.iter().any(|(_, edge)| edge.is_some()));
    }
}

#[test]
fn incomplete_entry_points_fail_before_graph_emission() {
    for damage in [
        "capture",
        "receiver",
        "binary",
        "call",
        "compound",
        "specialization",
    ] {
        TRACE.set(Some(Trace::default()));
        let document = syntax::parse_document("bias := 1.0\nplus(x<f64>) => <f64> := x + bias.\n~x<f64> := 2.0\n~> tick { x += 1.0 }\ndirect := x + 1.0\nfirst := plus(x)\nfirst").unwrap();
        let mut module = CanonicalSourceFrontend
            .check_module(&document, "main", &[], None)
            .unwrap();
        let mut first = |name: &str| {
            module
                .globals
                .iter_mut()
                .position(|s| matches!(&s.form,Form::Define{name:key,..} if name == key))
                .unwrap()
        };
        let direct = first("direct");
        let call = first("first");
        fn remove<T>(site: &mut Site<T>) -> Anchor {
            let node = site.source.as_ref().unwrap().clone();
            assert!(site.get().is_some());
            *site = Site::at(&node);
            Anchor::for_node(&node)
        }
        let (anchor, reason) = match damage {
            "capture" => {
                let mut instances = module.instances.write().unwrap();
                let instance = Arc::make_mut(&mut instances.get_mut("plus").unwrap().bodies[0]);
                let mut capture = instance.body.module_inputs.pop_first().unwrap();
                capture.index = usize::MAX;
                instance.body.module_inputs.insert(capture);
                (None, "invalid constant source")
            }
            "receiver" => (
                Some(remove(&mut module.globals[direct].checked)),
                "missing checked receiver",
            ),
            "binary" => {
                let Form::Define {
                    value: Expr::Binary(_, _, _, site),
                    ..
                } = &mut module.globals[direct].form
                else {
                    panic!()
                };
                (Some(remove(site)), "missing checked binary operation")
            }
            "compound" => {
                let Form::Update { checked, .. } = &mut module.handlers[0].body[0].form else {
                    panic!()
                };
                (Some(remove(checked)), "missing checked compound")
            }
            _ => {
                let Form::Define {
                    value: Expr::Call(_, _, _, site),
                    ..
                } = &mut module.globals[call].form
                else {
                    panic!()
                };
                if damage == "call" {
                    (Some(remove(site)), "missing checked call")
                } else {
                    module
                        .instances
                        .write()
                        .unwrap()
                        .get_mut("plus")
                        .unwrap()
                        .bodies
                        .clear();
                    (
                        Some(Anchor::for_node(site.source.as_ref().unwrap())),
                        "missing checked specialization",
                    )
                }
            }
        };
        let mut program = Program::default();
        program.link(module).unwrap();
        let before = crate::source_semantics::TEST_EMISSIONS.get();
        let err = CanonicalSourceFrontend
            .compile_resolved_sources(
                &[(0, "main", document)],
                1,
                &program,
                Arc::new(mech_core::FunctionCatalog::empty()),
                Default::default(),
            )
            .err()
            .expect("unverified entry point");
        assert!(err.message.contains(reason), "{damage}: {err:?}");
        if let Some(at) = anchor {
            assert_eq!(err.anchor, at, "{damage}");
        }
        let trace = TRACE.take().unwrap();
        assert_eq!(crate::source_semantics::TEST_EMISSIONS.get(), before);
        assert!(trace.uses.is_empty() && trace.bodies.is_empty());
    }
}

#[test]
fn recorded_sites_refuse_late_resolution_inside_lowering() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let trap = |expected: &str, action: &dyn Fn()| {
        let error =
            catch_unwind(AssertUnwindSafe(action)).expect_err("late resolution went unobserved");
        assert!(
            error
                .downcast_ref::<String>()
                .is_some_and(|e| e.contains(expected)),
            "{expected}"
        );
    };
    TRACE.set(Some(Trace::default()));
    let document = syntax::parse_document(
        "plus(x<f64>) => <f64> := x + 1.0.\ndirect := 3.0 + 1.0\nfirst := plus(direct)",
    )
    .unwrap();
    let module = CanonicalSourceFrontend
        .check_module(&document, "main", &[], None)
        .unwrap();
    let _guard = lowering();
    trap("late declaration", &|| {
        let _ = CanonicalSourceFrontend.check_module(&document, "main", &[], None);
    });
    let f = &module.functions["plus"];
    trap("late specialization", &|| {
        let _ = Frame::new(&module, 1).check_instance(f, &f.signature);
    });
    let Form::Define {
        value: Expr::Binary(x, op, y, site),
        ..
    } = &module.globals[0].form
    else {
        panic!()
    };
    trap("late operation resolution", &|| {
        let _ = Frame::new(&module, 0).check_binary(
            site,
            &Value::bool(false),
            op,
            &Value::bool(false),
            None,
            [x, y],
        );
    });
    let Form::Define {
        value: Expr::Call(name, args, layout, site),
        ..
    } = &module.globals[1].form
    else {
        panic!()
    };
    trap("late call resolution", &|| {
        let _ =
            Frame::new(&module, 0).call_with_receiver(name, args, layout, Some(site), None, None);
    });
    selectors_bound();
    tracing(|trace| trace.trap_selector = true);
    trap("late mutable selector", &|| {
        let _ = module.callable("plus");
    });
    TRACE.take();
}

#[test]
fn selector_evidence_cannot_be_erased_duplicated_or_redirected() {
    let source = r#"inc(x<f64>) => <f64> := x + 1.0.
two(x<f64>) => <f64> := x * 2.0.
~slot<f64 => f64> := inc
~value := 3.0
~> tick {
  value = slot(value)
  slot = two
}
value"#;
    for damage in [
        "definition", "missing", "root", "slot", "occurrence", "signature",
        "target", "transfer", "duplicate", "budget",
    ] {
        let document = syntax::parse_document(source).unwrap();
        let mut m = CanonicalSourceFrontend.check_module(&document, "main", &[], None).unwrap();
        let declaration = m.globals[0].checked.source.as_ref().unwrap().id();
        let site = if damage == "definition" {
            &mut m.globals[0].checked
        } else {
            &mut m.handlers[0].body[1].checked
        };
        let anchor = Anchor::for_node(site.source.as_ref().unwrap());
        let mut record = site.get().unwrap().clone();
        *site = Site::at(site.source.as_ref().unwrap());
        if !matches!(damage, "definition" | "missing") {
            let proof = record.selector.as_mut().unwrap();
            match damage {
                "root" => Arc::make_mut(&mut proof.slot).module = "other".into(),
                "slot" => Arc::make_mut(&mut proof.slot).name = "other".into(),
                "occurrence" => proof.occurrence = declaration,
                "signature" => proof.signature.result = Box::new(Kind::Bool),
                "target" => Arc::make_mut(&mut proof.target).origin = "main/inc".into(),
                "transfer" => Arc::make_mut(&mut proof.target).signature.inputs[0].consume = true,
                "budget" => proof.signature.writes = Some(99),
                "duplicate" => (),
                _ => unreachable!(),
            }
            site.set(record).unwrap();
        }
        if damage == "duplicate" {
            let body = &mut m.handlers[0].body;
            body.push(body[1].clone());
        }
        let mut program = Program::default();
        program.link(m).unwrap();
        let before = crate::source_semantics::TEST_EMISSIONS.get();
        let err = CanonicalSourceFrontend.compile_resolved_sources(
            &[(0, "main", document)], 1, &program,
            Arc::new(mech_core::FunctionCatalog::empty()), Default::default(),
        ).err().expect("invalid selector reached graph creation");
        assert!(err.message.contains("selector"), "{damage}: {err:?}");
        assert_eq!(err.anchor, anchor, "{damage}");
        assert_eq!(crate::source_semantics::TEST_EMISSIONS.get(), before);
    }
}

#[test]
fn mutable_replacements_are_bound_before_emission_and_stay_private() {
    let document = syntax::parse_document(
        r#"inc(x<f64>) => <f64> := x + 1.0.
twice(x<f64>) => <f64> := x * 2.0.
unused(x<f64>) => <f64> := x + 7.0.
<+ inc
~slot<f64 => f64> := inc
~value := 2.0
~> tick {
  value = slot(value)
  slot = twice
}
value"#,
    )
    .unwrap();
    TRACE.set(Some(Trace { trap_selector: true, ..Trace::default() }));
    let module = CanonicalSourceFrontend
        .check_module(&document, "main", &[], None)
        .unwrap();
    let mut program = Program::default();
    program.link(module).unwrap();
    let artifact = CanonicalSourceFrontend
        .compile_resolved_sources(
            &[(0, "main", document)],
            1,
            &program,
            Arc::new(mech_core::FunctionCatalog::empty()),
            Default::default(),
        )
        .unwrap()
        .compile_artifact()
        .unwrap();
    let trace = TRACE.take().unwrap();
    let slots = artifact.callback_selectors();
    assert_eq!(slots.len(), 1);
    let slot = slots.values().next().unwrap();
    assert_eq!(
        slot.targets.as_ref(),
        &[Some(("main".into(), "inc".into())), None]
    );
    eprintln!("late mutable selector lookups {}", trace.late_selectors);
    assert!(trace.selectors_bound);
    assert_eq!(trace.late_selectors, 0);
}

#[cfg(all(feature = "artifact-codec", feature = "resident-artifact"))]
#[test]
fn same_size_live_axes_survive_direct_and_function_arithmetic() {
    use crate::resident::{ActivationFacts, CapturedValueInput, activate};
    use mech_core::{
        DimensionExpr as Dim, FunctionCatalogBuilder, ReactiveInstanceId, SchemaBody,
        ValueDataDraft, snapshot::F64Bits,
    };
    let mut catalog = FunctionCatalogBuilder::new();
    crate::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    for source in [
        "signal<[f64]:_,_> + 1.0",
        "plus(x<f64>) => <f64> := x + 1.0.\nplus(signal<[f64]:_,_>)",
    ] {
        TRACE.set(Some(Trace::default()));
        let document = syntax::parse_document(source).unwrap();
        let compiled = CanonicalSourceFrontend.compile_document(&document).unwrap();
        let output = compiled
            .document_outputs()
            .iter()
            .find(|o| o.kind == crate::SourceDocumentOutputKind::Program)
            .unwrap()
            .output as usize;
        let source_artifact = compiled.compile_artifact().unwrap();
        let trace = TRACE.take().unwrap();
        assert!(
            trace
                .uses
                .iter()
                .any(|(i, _)| matches!(trace.checked[*i].1, Evidence::Operation(_)))
        );
        let bytes = crate::encode_program_artifact_bytecode_v1(&source_artifact).unwrap();
        let decoded = crate::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for program in [&source_artifact, &decoded] {
            let input = &program.inputs()[0];
            let schema = program.schemas().get(input.schema).unwrap();
            let shape = |rows, cols| {
                mech_core::shape_for_schema_components(
                    schema,
                    &[(
                        schema.body(),
                        SchemaBody::Matrix {
                            element: Box::new(SchemaBody::FloatingPoint(
                                mech_core::FloatWidth::W64,
                            )),
                            dimensions: vec![Dim::Constant(rows), Dim::Constant(cols)]
                                .into_boxed_slice(),
                        },
                    )],
                    None,
                )
                .unwrap()
            };
            let mut facts = ActivationFacts::default();
            facts.slot_shape_seeds.insert(input.slot, shape(2, 3));
            let mut instance =
                activate(ReactiveInstanceId::new(0xE0, 0), program, &catalog, &facts).unwrap();
            let lane = |x| ValueDataDraft::F64(F64Bits::from_f64(x as f64));
            for (rows, cols) in [(2, 3), (3, 2), (2, 3)] {
                let value = mech_core::ValueDraft {
                    schema: input.schema,
                    shape_values: shape(rows, cols)
                        .parameter_values()
                        .to_vec()
                        .into_boxed_slice(),
                    data: ValueDataDraft::Matrix((0..6).map(lane).collect()),
                }
                .finalize(&mech_core::snapshot::SnapshotValidationContext::new(
                    program.schemas(),
                ))
                .unwrap();
                instance
                    .prepare_turn_values(&[CapturedValueInput {
                        slot: instance.plan.inputs[0].slot,
                        value: &value,
                    }])
                    .unwrap()
                    .publish()
                    .unwrap();
                let result = instance.copied_output(output).unwrap();
                let SchemaBody::Matrix { dimensions, .. } = result
                    .schemas()
                    .unwrap()
                    .get(result.schema())
                    .unwrap()
                    .closed_body(result.shape())
                    .unwrap()
                else {
                    panic!()
                };
                assert_eq!(
                    dimensions.as_ref(),
                    &[Dim::Constant(rows), Dim::Constant(cols)]
                );
                assert_eq!(
                    result.canonical_data_draft().unwrap(),
                    ValueDataDraft::Matrix((1..7).map(lane).collect())
                );
            }
        }
    }
}

#[test]
fn ordered_provider_writes_use_the_checked_occurrence_and_authority() {
    const SOURCE: &str = "@p := sensor://panel/main{:write(level), :write(other)}\n\
        ~> tick { @p/level <- 1u64 }\n~> tick { @p/other <- true }\ntrue";
    for damage in ["none", "missing", "intent", "operation", "grant", "late"] {
        TRACE.set(Some(Trace::default()));
        let document = syntax::parse_document(SOURCE).unwrap();
        let frontend = CanonicalSourceFrontend;
        let mut module = frontend
            .check_module_with_read_schemas(&document, "app", &[], None, |_, _| Ok(None))
            .unwrap();
        assert_eq!(module.handler_writes("tick"), Some(Bound::Finite(2)));
        let anchors = module
            .handlers
            .iter()
            .map(|h| Anchor::for_node(h.body[0].checked.source.as_ref().unwrap()))
            .collect::<Vec<_>>();
        assert_eq!(anchors.len(), 2);
        assert_ne!(anchors[0], anchors[1]);
        if damage == "late" {
            use std::panic::{AssertUnwindSafe, catch_unwind};
            let _guard = lowering();
            let error = catch_unwind(AssertUnwindSafe(|| {
                let _ = Frame::new(&module, 0).statement(&module.handlers[0].body[0], None);
            }))
            .expect_err("handler write resolved twice");
            assert!(
                error
                    .downcast_ref::<String>()
                    .is_some_and(|e| e.contains("late provider write resolution"))
            );
            TRACE.take();
            continue;
        }
        if damage == "grant" {
            module.handler_contracts.swap(0, 1);
        } else if damage != "none" {
            let site = &mut module.handlers[0].body[0].checked;
            let mut plan = site.get().unwrap().clone();
            *site = Site::at(site.source.as_ref().unwrap());
            if damage != "missing" {
                let write = plan.write.as_mut().unwrap();
                match damage {
                    "intent" => write.intent = mech_core::ResourceIntent::Assign,
                    "operation" => write.operation.push_str("-stale"),
                    _ => unreachable!(),
                }
                site.set(plan).unwrap();
            }
        }
        let mut program = Program::default();
        program.link(module).unwrap();
        let before = crate::source_semantics::TEST_EMISSIONS.get();
        let result = frontend.compile_resolved_sources(
            &[(0, "app", document)],
            1,
            &program,
            Arc::new(mech_core::FunctionCatalog::empty()),
            Default::default(),
        );
        let trace = TRACE.take().unwrap();
        if damage != "none" {
            let err = result.err().expect("unchecked write reached emission");
            let expected = if damage == "missing" {
                "missing checked provider payload"
            } else {
                "inconsistent provider write evidence"
            };
            assert!(err.message.contains(expected), "{damage}: {err:?}");
            assert_eq!(err.anchor, anchors[0]);
            assert_eq!(crate::source_semantics::TEST_EMISSIONS.get(), before);
            assert!(trace.uses.is_empty());
            continue;
        }
        let artifact = result.unwrap().compile_artifact().unwrap();
        let mut paths = Vec::new();
        for (i, edge) in &trace.uses {
            let Decision(source, Evidence::Receiver(checked)) = &trace.checked[*i] else {
                continue;
            };
            let Some(write) = &checked.write else {
                continue;
            };
            assert_eq!(source, &anchors[paths.len()]);
            assert_eq!(checked.site, Destination::Argument);
            assert_eq!(write.intent, mech_core::ResourceIntent::Send);
            let node = &artifact.nodes()[edge.expect("provider write edge") as usize];
            let binding = node
                .as_operation()
                .expect("resource send")
                .requirement
                .unwrap();
            let Some(mech_core::ApplicationRequirement::Resource(request)) =
                artifact.requirements().get(binding)
            else {
                panic!("emitted node lost its resource requirement");
            };
            assert_eq!(request.intent, write.intent);
            assert_eq!(request.path, write.path);
            assert_eq!(write.operation, ":write");
            assert_eq!(request.operation, "write");
            eprintln!("write {source:?} {write:?} {:?} => {edge:?}", checked.kind);
            paths.push(write.path.as_str());
        }
        assert_eq!(paths, ["level", "other"]);
    }
}

#[test]
fn tuple_row_stores_consume_the_checked_column_conversions() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let source = "rows := [(1.5, 3.0) (2.5, 5.0)]\nt<|x<f64> y<u8>|:2> := rows\nt.y";
    for damage in ["intact", "missing", "swapped", "explicit", "late"] {
        TRACE.set(Some(Trace::default()));
        let document = syntax::parse_document(source).unwrap();
        let frontend = CanonicalSourceFrontend;
        let mut module = frontend.check_module(&document, "main", &[], None).unwrap();
        if damage == "late" {
            let _guard = lowering();
            let error = catch_unwind(AssertUnwindSafe(|| {
                let _ = Frame::new(&module, 0).statement(&module.globals[1], None);
            }))
            .expect_err("rechecked a recorded store");
            assert!(
                error
                    .downcast_ref::<String>()
                    .is_some_and(|e| e.contains("late receiver resolution"))
            );
            TRACE.take();
            continue;
        }
        let site = &mut module.globals[1].checked;
        let mut receiver = site.get().unwrap().clone();
        let target = site.source.clone().unwrap();
        let anchor = Anchor::for_node(&target);
        let checked = receiver.conversion.as_deref_mut().unwrap();
        let CastPlan::TupleRows(stores) = &mut checked.plan else {
            panic!("missing table row stores")
        };
        assert_eq!(stores.len(), 2);
        assert!(!stores[0].step.contains_checked_narrowing());
        assert!(stores[1].step.contains_checked_narrowing());
        match damage {
            "missing" => *stores = Box::new([stores[0].clone()]),
            "swapped" => stores.swap(0, 1),
            "explicit" => {
                stores[1] =
                    mech_core::plan_explicit_cast(&stores[1].source, &stores[1].target).unwrap()
            }
            "intact" => {}
            _ => unreachable!(),
        }
        *site = Site::at(&target);
        site.set(receiver).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let before = crate::source_semantics::TEST_EMISSIONS.get();
        let result = frontend.compile_resolved_sources(
            &[(0, "main", document)],
            1,
            &program,
            Arc::new(mech_core::FunctionCatalog::empty()),
            Default::default(),
        );
        let trace = TRACE.take().unwrap();
        if damage != "intact" {
            let error = result
                .err()
                .expect("damaged table receiver reached emission");
            assert_eq!(error.anchor, anchor, "{damage}");
            assert!(
                error.message.contains("inconsistent declared store"),
                "{damage} {error:?}"
            );
            assert_eq!(crate::source_semantics::TEST_EMISSIONS.get(), before);
            assert!(trace.uses.is_empty());
            continue;
        }
        let artifact = result.unwrap().compile_artifact().unwrap();
        let mut found = 0;
        for (index, edge) in &trace.uses {
            let Decision(site, Evidence::Receiver(value)) = &trace.checked[*index] else {
                continue;
            };
            if *site != anchor {
                continue;
            }
            let CastPlan::TupleRows(columns) = &value.conversion.as_ref().unwrap().plan else {
                panic!()
            };
            let node = edge.expect("missing emitted table");
            assert!(artifact.nodes().get(node as usize).is_some());
            eprintln!("table receiver {site:?} columns={columns:?} node={node}");
            found += 1;
        }
        assert_eq!(found, 1);
    }
}

#[test]
fn linked_clients_do_not_reenter_module_collection() {
    let producer = syntax::parse_document(
        "measure(n<u64>, xs<[cm_f64]:1,n>) => <m_f64> := xs[2].\n<+ measure",
    )
    .unwrap();
    let client = syntax::parse_document("+> meter/measure\n~n<u64> := 2\n~> tick { n = 1u64 }\nout := measure(xs: [50<cm> 125<cm>], n: n)\nout").unwrap();
    for wire in [false, true] {
        TRACE.set(Some(Trace::default()));
        let module = CanonicalSourceFrontend
            .check_module(&producer, "meter", &[], None)
            .unwrap();
        let public = module.interface();
        let decoded = Interface::decode(&public.encode().unwrap()).unwrap();
        let api = if wire { &decoded } else { public };
        let checked = CanonicalSourceFrontend
            .check_module(&client, "main", std::slice::from_ref(api), None)
            .unwrap();
        let mut program = Program::default();
        program.link(module.clone()).unwrap();
        program.link(checked).unwrap();
        let counts = || TRACE.with_borrow(|t| t.as_ref().unwrap().collections.clone());
        let linked = counts();
        assert!(linked.get("main").is_some_and(|n| *n > 0));
        CanonicalSourceFrontend
            .compile_resolved_sources(
                &[(1, "meter", producer.clone()), (0, "main", client.clone())],
                1,
                &program,
                Arc::new(mech_core::FunctionCatalog::empty()),
                Default::default(),
            )
            .unwrap();
        assert_eq!(linked, counts(), "post-link module check");
        eprintln!(
            "linked collections wire={wire}, at link={linked:?}, after emission={:?}",
            counts()
        );
        CanonicalSourceFrontend
            .check_module(&client, "main", std::slice::from_ref(api), None)
            .unwrap();
        assert!(
            counts()["main"] > linked["main"],
            "recheck escaped the probe"
        );
        TRACE.take();
    }
}
