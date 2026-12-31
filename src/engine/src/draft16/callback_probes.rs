//! Per-test checker, verifier and consumer observations. No process-wide
//! counters or production lookup rules are changed.
use super::instruction::Site;
use super::*;
use crate::{CanonicalSourceFrontend, SourceSemanticAnchor as Anchor};
use std::cell::RefCell;

#[derive(Clone, Debug, PartialEq)]
struct Decision {
    source: Anchor,
    destination: Destination,
    slot: Signature,
    targets: Vec<Arc<SelectedFunction>>,
    timing: Box<Signal>,
}

impl Decision {
    fn at(site: &Site<instruction::CheckedMatch>, plan: &instruction::CheckedMatch) -> Self {
        let Kind::Function(slot) = &plan.result else {
            panic!("expected a callback slot")
        };
        Self {
            source: Anchor::for_node(site.source.as_ref().unwrap()),
            destination: plan.destination,
            slot: slot.clone(),
            targets: plan.callback.as_ref().unwrap().targets.clone(),
            timing: plan.signal.clone(),
        }
    }
}

#[derive(Default)]
struct Trace {
    selections: Vec<Decision>,
    linked: Vec<(Anchor, usize, SelectedFunction, Summary)>,
    in_selection: Option<Anchor>,
    emitted: Vec<(Anchor, u32)>,
}
thread_local! {
    static TRACE: RefCell<Option<Trace>> = const { RefCell::new(None) };
}

pub(super) fn selected(site: &Site<instruction::CheckedMatch>, plan: &instruction::CheckedMatch) {
    TRACE.with_borrow_mut(|trace| {
        if let Some(trace) = trace {
            trace.selections.push(Decision::at(site, plan));
        }
    })
}

pub(super) fn linked(
    site: &Site<instruction::CheckedMatch>,
    arm: usize,
    target: &SelectedFunction,
    summary: &Summary,
) {
    TRACE.with_borrow_mut(|trace| {
        if let Some(trace) = trace {
            trace.linked.push((
                Anchor::for_node(site.source.as_ref().unwrap()),
                arm,
                target.clone(),
                summary.clone(),
            ));
        }
    })
}

pub(crate) struct Consumer(Option<Decision>);

pub(crate) fn consuming(site: &Site<instruction::CheckedMatch>) -> Consumer {
    TRACE.with_borrow_mut(|trace| {
        Consumer(trace.as_mut().map(|trace| {
            let decision = Decision::at(site, site.get().unwrap());
            assert!(trace.selections.contains(&decision));
            assert!(trace.in_selection.replace(decision.source).is_none());
            decision
        }))
    })
}

impl Consumer {
    pub(crate) fn finish_lookup(&self) {
        if let Some(decision) = &self.0 {
            TRACE.with_borrow_mut(|trace| {
                assert_eq!(
                    trace.as_mut().unwrap().in_selection.take(),
                    Some(decision.source)
                )
            });
        }
    }

    pub(crate) fn emitted<'a>(
        &self,
        node: u32,
        observed: impl Iterator<Item = (&'a str, &'a Signature)>,
    ) {
        if let Some(decision) = &self.0 {
            let mut targets = observed;
            for target in &decision.targets {
                let (origin, signature) = targets.next().expect("missing emitted callback target");
                assert_eq!(origin, target.origin);
                assert_eq!(signature, &target.signature);
            }
            assert!(targets.next().is_none());
            TRACE.with_borrow_mut(|trace| {
                trace
                    .as_mut()
                    .unwrap()
                    .emitted
                    .push((decision.source, node))
            });
        }
    }
}

impl Drop for Consumer {
    fn drop(&mut self) {
        if self.0.is_some() {
            TRACE.with_borrow_mut(|trace| {
                if let Some(trace) = trace {
                    trace.in_selection = None;
                }
            });
        }
    }
}

pub(super) fn resolution(request: &str) {
    TRACE.with_borrow(|trace| {
        if let Some(site) = trace.as_ref().and_then(|t| t.in_selection) {
            panic!("late callback resolution {request} for checked site {site:?}");
        }
    })
}

const SOURCE: &str = r#"up(x<f64>) => <f64> := x + 11.0.
down(x<f64>) => <f64> := 22.0 / x.
prior := up
left := up
~flag<bool> := true
~> tick { flag = false }
chosen<f64 => f64> := (flag? | true => left | false => down)
n := chosen(2.0)
n"#;

fn checked() -> (mech_syntax::document::DocumentSyntax, Module) {
    let document = mech_syntax::draft16::parse_document(SOURCE).unwrap();
    let module = CanonicalSourceFrontend
        .check_module(&document, "main", &[], None)
        .unwrap();
    (document, module)
}

fn choice(module: &mut Module) -> (&[Arm], &mut Site<instruction::CheckedMatch>) {
    module
        .globals
        .iter_mut()
        .find_map(|s| match &mut s.form {
            Form::Define {
                name,
                value: Expr::Match(_, arms, site),
                ..
            } if name == "chosen" => Some((arms.as_slice(), site)),
            _ => None,
        })
        .unwrap()
}

#[test]
fn checked_callback_records_the_linked_order_before_graph_emission() {
    for damage in ["missing", "swap", "stale", "specialization", "intact"] {
        TRACE.set(Some(Trace::default()));
        let (document, mut module) = checked();
        let prior = module
            .globals
            .iter()
            .find_map(|s| match &s.form {
                Form::Define { name, .. } if name == "prior" => s.checked.get()?.function.clone(),
                _ => None,
            })
            .unwrap();
        let (arms, site) = choice(&mut module);
        let anchor = Anchor::for_node(arms[0].parameters.source.as_ref().unwrap());
        let mut plan = site.get().unwrap().clone();
        let targets = &mut Arc::make_mut(plan.callback.as_mut().unwrap()).targets;
        assert_eq!(targets[0].signature, targets[1].signature);
        assert_eq!(prior.origin, targets[0].origin);
        assert_ne!(prior.binding, targets[0].binding);
        let reason = match damage {
            "missing" => {
                plan.exits[0].function = None;
                "missing checked callback identity"
            }
            "swap" => {
                targets.swap(0, 1);
                "misordered checked callback target"
            }
            "stale" => {
                targets[0] = prior;
                "stale checked callback binding"
            }
            "specialization" => {
                Arc::make_mut(&mut targets[0]).signature.inputs[0].name = Some("other".into());
                "changed checked callback specialization"
            }
            _ => "",
        };
        *site = Site::at(site.source.as_ref().unwrap());
        site.set(plan).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let before = crate::source_semantics::TEST_EMISSIONS.get();
        let result = CanonicalSourceFrontend.compile_resolved_sources(
            &[(0, "main", document)],
            1,
            &program,
            Arc::new(mech_core::FunctionCatalog::empty()),
            Default::default(),
        );
        let trace = TRACE.take().unwrap();
        if damage != "intact" {
            let error = result.err().expect("invalid callback inventory emitted");
            assert_eq!(error.anchor, anchor, "{damage}");
            assert!(error.message.contains(reason), "{damage}: {error:?}");
            assert_eq!(crate::source_semantics::TEST_EMISSIONS.get(), before);
            assert!(trace.emitted.is_empty());
            continue;
        }
        let artifact = result.unwrap().compile_artifact().unwrap();
        assert_eq!(trace.emitted.len(), 1);
        let (source, node) = trace.emitted[0];
        let selection = trace
            .selections
            .iter()
            .find(|d| d.source == source)
            .unwrap();
        assert_eq!(selection.destination, Destination::Initializer);
        assert_eq!(trace.linked.len(), selection.targets.len());
        for (i, (at, ordinal, selected, obligations)) in trace.linked.iter().enumerate() {
            assert_eq!((*at, *ordinal), (source, i));
            assert_eq!(selected, selection.targets[i].as_ref());
            assert_eq!(obligations.writes, Bound::ZERO);
            assert!(obligations.requires.is_empty());
            eprintln!(
                "callback {source:?} {:?} arm={i} target={} binding={:?} signature={:?} writes={:?} graph_node={node} action=select",
                selection.destination,
                selected.origin,
                selected.binding,
                selected.signature,
                obligations.writes
            );
        }
        assert!(artifact.callback_selectors().is_empty());
    }
}

#[test]
#[should_panic(expected = "late callback resolution")]
fn checked_callback_trap_is_scoped_to_the_checked_selection() {
    TRACE.set(Some(Trace::default()));
    let (_, mut module) = checked();
    assert!(module.callable("up").is_some());
    let (_, site) = choice(&mut module);
    let _consumer = consuming(site);
    let _ = module.callable("up");
}
