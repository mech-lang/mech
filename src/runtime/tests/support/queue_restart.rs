//! The provider and coordinator own separate durable state. Terminate inside
//! prepare, cancellation or commitment, so no Rust cleanup can run.
use super::*;
use mech_runtime::ResidentDurabilityPolicy::SynchronousDurable;
use std::{fs, path::PathBuf, process::Command};
const CHILD: &str = "MECH_CONSUME_TEST_ROOT";
const CUT: &str = "MECH_CONSUME_TEST_CUT";
const LIMIT: usize = 4 * 1024 * 1024;

#[derive(Debug)]
struct Provider {
    root: PathBuf,
    cut: String,
}
impl RuntimeResourceProvider for Provider {
    fn scheme(&self) -> &str {
        "feed"
    }
    fn base_uris(&self) -> Vec<String> {
        vec![BASE.into()]
    }
    fn read(&self, _: RuntimeResourceReadRequest) -> MResult<Value> {
        panic!("not an observation")
    }
    fn resident_consumer(&self) -> Option<&dyn RuntimeConsumingParticipant> {
        Some(self)
    }
    fn preflight_write(&self, req: RuntimeResourceWritePreflightRequest) -> MResult<()> {
        assert_eq!(req.intent, RuntimeResourceWriteIntent::Consume);
        Ok(())
    }
}
fn marker(id: RuntimeEffectId, key: &str) -> String {
    format!("{} {} {key}", id.transaction.0, id.sequence)
}

impl RuntimeConsumingParticipant for Provider {
    fn prepare_consume(&self, request: RuntimeConsumeRequest) -> MResult<Value> {
        let path = self.root.join("reservation");
        assert!(!path.exists(), "a restart must not prepare again");
        fs::write(&path, marker(request.id, &request.idempotency_key)).unwrap();
        if self.cut == "prepare" {
            std::process::exit(73)
        }
        let value = if self.cut == "abort" { 0u64 } else { 7u64 };
        ValueCell::from_exact(value)?.snapshot()
    }
}

impl RuntimeParticipantRecovery for Provider {
    fn supports_durable_decisions(&self) -> bool {
        true
    }
    fn resolve(
        &self,
        id: RuntimeEffectId,
        key: &str,
        decision: RuntimeParticipantDecision,
    ) -> MResult<()> {
        let path = self.root.join("reservation");
        if !path.exists() && decision == RuntimeParticipantDecision::Abort {
            return Ok(());
        }
        assert_eq!(fs::read_to_string(path).unwrap(), marker(id, key));
        let op = match decision {
            RuntimeParticipantDecision::Abort => "abort",
            RuntimeParticipantDecision::Commit => "commit",
        };
        let path = self.root.join("decision");
        if path.exists() {
            assert_eq!(fs::read_to_string(&path).unwrap(), op);
        } else {
            fs::write(path, op).unwrap();
        }
        if self.cut == op {
            std::process::exit(73)
        }
        fs::write(self.root.join("ack"), op).unwrap();
        Ok(())
    }
}

fn runtime(root: PathBuf, cut: String) -> MechRuntime {
    let mut rt = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .resource_provider(Box::new(Provider { root, cut }))
        .build()
        .unwrap();
    grant(&mut rt, "consume");
    rt
}

#[test]
fn resume_without_second_removal() {
    if let Some(dir) = std::env::var_os(CHILD) {
        let dir = PathBuf::from(dir);
        let mut rt = runtime(dir.clone(), std::env::var(CUT).unwrap());
        rt.create_resident_journal(dir.join("journal"), LIMIT)
            .unwrap();
        rt.load_bytecode_program(&fs::read(dir.join("program")).unwrap(), SynchronousDurable)
            .unwrap();
        rt.step_active_program().unwrap();
        panic!("provider did not receive the expected operation");
    }
    let root = std::env::temp_dir().join(format!(
        "mech-queue-restart-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    crate::parity::review_composition::cpu(|_, opt| {
        let product = builder(&Queue::default())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(PROGRAM)
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for cut in ["prepare", "abort", "commit"] {
            let dir = root.join(format!("{}-{cut}", opt.lanes));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("program"), &bytes).unwrap();
            let stopped = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "queue::restart::resume_without_second_removal",
                    "--nocapture",
                ])
                .env(CHILD, &dir)
                .env(CUT, cut)
                .status()
                .unwrap();
            assert_eq!(stopped.code(), Some(73));
            assert!(!dir.join("ack").exists());
            let mut rt = runtime(dir.clone(), String::new());
            rt.resume_resident_journal(dir.join("journal"), LIMIT)
                .unwrap();
            rt.load_bytecode_program(&bytes, SynchronousDurable)
                .unwrap();
            rt.recover_resident_participants().unwrap();
            assert_eq!(
                fs::read_to_string(dir.join("ack")).unwrap(),
                if cut == "commit" { "commit" } else { "abort" }
            );
            assert_eq!(last(&rt), if cut == "commit" { 7 } else { 0 });
        }
    });
    fs::remove_dir_all(&root).unwrap();
}
