//! Bind observations to the product named by the load, including the decoded graph.
use super::*;
use mech_core::ProgramRevision;
use mech_engine::ProgramArtifact;
use serde_json::{Value, json};

pub(crate) fn qualify(source: &str, edits: &[(&str, &str)]) -> String {
    let mut result = source.to_owned();
    for &(from, to) in edits {
        assert_eq!(
            source.matches(from).count(),
            1,
            "expected one occurrence of {from:?}"
        );
        assert_eq!(result.matches(from).count(), 1, "overlapping edit {from:?}");
        result = result.replacen(from, to, 1);
    }
    for &(_, to) in edits {
        assert_eq!(
            result.matches(to).count(),
            1,
            "missing qualified position {to:?}"
        );
    }
    result
}

pub(crate) struct Loaded<'a> {
    pub route: Route,
    pub graph: &'a ProgramArtifact,
    revision: ProgramRevision,
    plan_nodes: usize,
    demand: mech_core::ResourceDemand,
}

impl<'a> Loaded<'a> {
    pub(crate) fn new(
        route: Route,
        graph: &'a ProgramArtifact,
        revision: Option<ProgramRevision>,
        rt: &mech_runtime::MechRuntime,
    ) -> Self {
        let revision = revision.expect("resident program identity");
        assert_eq!(graph.revision(), revision, "wrong product for {route:?}");
        Self {
            route,
            graph,
            revision,
            plan_nodes: rt.root_plan_len(),
            demand: rt.resident_plan_demand().expect("loaded plan"),
        }
    }

    pub(crate) fn record(
        &self,
        ex: &GraphNumericBackend,
        opt: Optimizations,
        program: &str,
        variant: &str,
        mut facts: Value,
    ) {
        let gpu = ex.name() == "gpu";
        let adapter =
            gpu.then(|| crate::queue::ADAPTER.with_borrow(|a| a.clone().expect("GPU identity")));
        let backend = adapter
            .as_deref()
            .map(|s| {
                s.rsplit_once('(')
                    .unwrap()
                    .1
                    .trim_end_matches(')')
                    .to_ascii_lowercase()
            })
            .unwrap_or_else(|| ex.name().to_owned());
        let id = |v: ProgramRevision| {
            v.as_bytes()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        };
        let route = match self.route {
            Route::Source => "source",
            Route::Artifact => "artifact",
            Route::Bytecode => "bytecode",
        };
        let graph = self.graph;
        let d = self.demand;
        let row = json!({
            "program":program,"variant":variant,"route":route,"executor":ex.name(),
            "opt":if opt.lanes {"on"}else{"off"},"backend":backend,"adapter":adapter,"hardware":gpu,
            "candidate":std::env::var("MECH_TESTED_COMPILER").ok(),
            "expected_revision":id(graph.revision()),"loaded_revision":id(self.revision),
            "nodes":graph.nodes().len(),"slots":graph.slots().len(),"constants":graph.constants().len(),
            "storage":{"persistent":d.persistent_bytes,"activation":d.activation_bytes,
                "turn":d.turn_peak_bytes,"transaction":d.transaction_peak_bytes,"cloned":d.cloned_bytes,
                "transfer":d.transfer_bytes,"bindings":d.storage_bindings,"retained":d.retained_nodes,
                "work":format!("{:?}",d.work)},
            "plan_nodes":self.plan_nodes,"schemas":graph.schemas().len(),"passed":true,
        });
        facts
            .as_object_mut()
            .unwrap()
            .extend(row.as_object().unwrap().clone());
        facts["device_lanes"] = if gpu {
            facts["dispatched"].clone()
        } else {
            json!(0)
        };
        facts["kernels"] = if gpu {
            facts["dispatches"].clone()
        } else {
            json!(0)
        };
        eprintln!("measured-product {facts}");
    }
}

#[test]
fn product_observations_require_the_actual_revision_and_each_position() {
    for source in ["", "x x"] {
        assert!(std::panic::catch_unwind(|| qualify(source, &[("x", "y")])).is_err());
    }
    let mut compiler = builder().build_compiler().unwrap();
    let other = compiler.compile_source_artifact("x := 42u64").unwrap();
    let ex = GraphNumericBackend::new(None, false, false);
    let seen = std::cell::RefCell::new(Vec::new());
    on_products(
        &ex,
        Optimizations::NONE,
        "x := 41u64",
        Default::default(),
        builder,
        None,
        None,
        |rt, load| {
            assert_ne!(load.revision, other.artifact().revision());
            assert!(
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    Loaded::new(load.route, other.artifact(), Some(load.revision), rt);
                }))
                .is_err()
            );
            seen.borrow_mut().push(load.route);
        },
    );
    assert_eq!(
        seen.into_inner(),
        [Route::Bytecode, Route::Source, Route::Artifact]
    );
}
