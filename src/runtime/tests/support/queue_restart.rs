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
        use std::io::Write;
        let claim = marker(request.id, &request.idempotency_key);
        // The single-use item belongs to the provider. Independent journals
        // share neither a lock nor a sequence of action IDs.
        match fs::File::create_new(&path) {
            Ok(mut pending) => pending.write_all(claim.as_bytes()).unwrap(),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                assert_ne!(
                    fs::read_to_string(path).unwrap(),
                    claim,
                    "duplicate prepare"
                );
                fs::write(self.root.join("denied"), claim).unwrap();
                return Err(mech_core::MechError::new(
                    mech_core::GenericError {
                        msg: "ticket unavailable".into(),
                    },
                    None,
                ));
            }
            Err(e) => panic!("reservation failed: {e}"),
        }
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
        let owner = match fs::read_to_string(&path) {
            Ok(claim) => Some(claim),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => panic!("cannot read reservation: {e}"),
        };
        if owner.as_deref() != Some(marker(id, key).as_str()) {
            // A denied request never acquired this item. Its cancellation
            // must leave the other client's pending or committed claim intact.
            assert_eq!(decision, RuntimeParticipantDecision::Abort);
            return Ok(());
        }
        let op = match decision {
            RuntimeParticipantDecision::Abort => "abort",
            RuntimeParticipantDecision::Commit => "commit",
        };
        let decision_file = self.root.join(format!("decision-{key}"));
        if decision_file.exists() {
            assert_eq!(fs::read_to_string(&decision_file).unwrap(), op);
        } else {
            fs::write(&decision_file, op).unwrap();
        }
        if self.cut == op {
            std::process::exit(73)
        }
        if decision == RuntimeParticipantDecision::Abort {
            fs::remove_file(path).unwrap();
        }
        fs::write(self.root.join("ack"), op).unwrap();
        Ok(())
    }
}

fn runtime(root: PathBuf, cut: String) -> MechRuntime {
    with_issuer(root, cut, None)
}

fn with_issuer(root: PathBuf, cut: String, issuer: Option<&'static str>) -> MechRuntime {
    let mut builder = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .resource_provider(Box::new(Provider { root, cut }));
    if let Some(issuer) = issuer {
        builder = builder.source_resolver(
            mech_runtime::InMemorySourceResolver::new().with_string("./issuer.mec", issuer),
        );
    }
    let mut rt = builder.build().unwrap();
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
    let root = test_root();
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
            interrupt(&dir, &bytes, cut);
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

fn test_root() -> PathBuf {
    std::env::temp_dir().join(format!(
        "mech-queue-restart-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn interrupt(dir: &std::path::Path, bytes: &[u8], cut: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("program"), bytes).unwrap();
    let stopped = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "queue::restart::resume_without_second_removal",
            "--nocapture",
        ])
        .env(CHILD, dir)
        .env(CUT, cut)
        .status()
        .unwrap();
    assert_eq!(stopped.code(), Some(73));
    assert!(!dir.join("ack").exists());
}

#[test]
fn separate_journals_cannot_redeem_the_same_item_twice() {
    const ISSUER: &str = r#"<ticket!> ::= <{serial<u64>}>
<issuer> := <@{:consume(next<u64>)}>
acquire(@q<issuer>) => <ticket> := ticket({serial: @q/next}).
redeem(t<ticket!>) => <u64> := t.serial.
<+ <ticket>
<+ acquire
<+ redeem"#;
    const CLIENT: &str = r#"+> issuer/{<ticket>, acquire, redeem}
@queue := feed://system/queue{:consume(next<u64>)}
~last<u64> := 0
~> tick {
  item := acquire(@queue)
  last = redeem(item)
}
last"#;
    let root = test_root();
    crate::parity::review_composition::cpu(|_, opt| {
        let mut compiler = builder(&Queue::default())
            .source_resolver(
                mech_runtime::InMemorySourceResolver::new().with_string("./issuer.mec", ISSUER),
            )
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt);
        for (attempt, reason) in [
            (
                CLIENT.replace("acquire(@queue)", "ticket({serial: 7u64})"),
                "inaccessible constructor ticket",
            ),
            (
                CLIENT.replace(
                    "last = redeem(item)",
                    "last = redeem(item)\n  last = redeem(item)",
                ),
                "stale owner item",
            ),
        ] {
            let err = compiler
                .compile_source_artifact(&attempt)
                .err()
                .expect("missing ownership check");
            assert!(format!("{err:?}").contains(reason), "{err:?}");
        }
        let product = compiler.compile_source_artifact(CLIENT).unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for route in ["source", "artifact", "bytecode"] {
            for cut in ["prepare", "commit"] {
                let dir = root.join(format!("{}-{route}-{cut}", opt.lanes));
                interrupt(&dir, &bytes, cut);
                let winner = fs::read_to_string(dir.join("reservation")).unwrap();
                let mut other = with_issuer(
                    dir.clone(),
                    String::new(),
                    (route == "source").then_some(ISSUER),
                );
                other
                    .create_resident_journal(dir.join("other"), LIMIT)
                    .unwrap();
                match route {
                    "source" => other.load_source_program(CLIENT, SynchronousDurable),
                    "artifact" => {
                        other.load_compiled_program(product.artifact().clone(), SynchronousDurable)
                    }
                    _ => other.load_bytecode_program(&bytes, SynchronousDurable),
                }
                .unwrap();
                let denied = |client: &mut MechRuntime| {
                    let err = client.step_active_program().unwrap_err();
                    assert!(format!("{err:?}").contains("ticket unavailable"), "{err:?}");
                    assert_eq!(last(client), 0);
                };
                denied(&mut other);
                let loser = fs::read_to_string(dir.join("denied")).unwrap();
                assert_ne!(
                    winner.split_whitespace().last(),
                    loser.split_whitespace().last()
                );
                assert_eq!(fs::read_to_string(dir.join("reservation")).unwrap(), winner);
                let mut first = runtime(dir.clone(), String::new());
                first
                    .resume_resident_journal(dir.join("journal"), LIMIT)
                    .unwrap();
                first
                    .load_bytecode_program(&bytes, SynchronousDurable)
                    .unwrap();
                first.recover_resident_participants().unwrap();
                if cut == "prepare" {
                    assert_eq!(last(&first), 0);
                    other.step_active_program().unwrap();
                    assert_eq!(last(&other), 7);
                    denied(&mut first);
                } else {
                    assert_eq!(last(&first), 7);
                    denied(&mut other);
                }
                let committed = fs::read_dir(&dir)
                    .unwrap()
                    .flatten()
                    .filter(|f| {
                        f.file_name().to_string_lossy().starts_with("decision-")
                            && fs::read_to_string(f.path()).unwrap() == "commit"
                    })
                    .count();
                assert_eq!(committed, 1);
            }
        }
    });
    fs::remove_dir_all(root).unwrap();
}
