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
    emitting: bool,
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
    TRACE.take();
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
