//! Host-supplied operations have ordinary graph inputs and outputs. Their
//! provider effects must still pass the slot, grant and transaction checks.
use super::*;
use mech_core::{
    BoundResidentKernel, FunctionCatalogBuilder, ImplementationMemoryClass,
    ResidentKernelBindError, ResidentKernelBindRequest, ResidentKernelError, ResidentKernelInputs,
    ResidentValueMut, ResidentValueRef,
};
use mech_engine::draft16::{Bound, HostPayload, HostSend, Interface, Module};

fn prefix(
    _: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let Some(ResidentValueRef::String([s])) = inputs.get(0) else {
        return Err(ResidentKernelError::InvalidInput);
    };
    let ResidentValueMut::String([out]) = output else {
        return Err(ResidentKernelError::InvalidOutput);
    };
    *out = format!("host-{s}");
    Ok(true)
}

fn bind_prefix(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    if request.inputs.len() != 1 {
        return Err(ResidentKernelBindError::InvalidParameters);
    }
    Ok(BoundResidentKernel::new(prefix, Box::new([])))
}

fn declarations() -> Interface {
    let module = Module::compile(
        "foreign",
        r#"
<logger> := <@{:write(line<string>)}>
echo(@o<logger>, s<string>) => <string> := s.
log(@o<logger>, s<string>) => (r<string>) :=
  @o/line <- s
  r := s.
twice(@o<logger>, s<string>) => (r<string>) :=
  @o/line <- s
  @o/line <- s
  r := s.
<+ echo
<+ log
<+ twice"#,
        &[],
    )
    .unwrap();
    Interface::decode(&module.interface().encode().unwrap()).unwrap()
}

const OUTPUT: HostSend = HostSend {
    requirement: 0,
    payload: HostPayload::Result,
};
const MESSAGE: HostSend = HostSend {
    requirement: 0,
    payload: HostPayload::Argument(1),
};
const MEMORY: ImplementationMemoryClass = ImplementationMemoryClass::NoAdditionalScratch;

fn catalog(log_send: HostSend) -> Arc<mech_core::FunctionCatalog> {
    let declarations = declarations();
    let mut catalog = FunctionCatalogBuilder::from_catalog(&mech_stdlib::source_catalog());
    for (name, sends) in [
        ("echo", vec![]),
        ("log", vec![log_send]),
        ("twice", vec![MESSAGE, OUTPUT]),
    ] {
        let target = declarations.function(name).unwrap();
        assert_eq!(target.summary.writes, Bound::Finite(sends.len() as u64));
        target
            .clone()
            .register_host_callback(&mut catalog, "slot", sends, MEMORY, bind_prefix)
            .unwrap();
    }
    let mut open = declarations.function("log").unwrap().clone();
    open.origin = "foreign/open".into();
    open.summary.writes = Bound::Unknown;
    open.signature.writes = None;
    open.register_host_callback(&mut catalog, "slot", [OUTPUT], MEMORY, bind_prefix)
        .unwrap();
    // A real, well-typed kernel with a different authority requirement.
    let mut other = declarations.function("log").unwrap().clone();
    other.origin = "foreign/other".into();
    let mech_engine::draft16::Kind::Context(view) = &mut other.signature.inputs[0].kind else {
        unreachable!()
    };
    view[0].path = "other".into();
    other.summary.requires[0].access = view[0].clone();
    other
        .register_host_callback(&mut catalog, "slot", [OUTPUT], MEMORY, bind_prefix)
        .unwrap();
    catalog
        .insert_resident_factory(["foreign"], "unverified", MEMORY, bind_prefix)
        .unwrap();
    Arc::new(catalog.build().unwrap())
}

fn scale(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let (Some(ResidentValueRef::String([_])), Some(ResidentValueRef::F64([x]))) =
        (inputs.get(0), inputs.get(1))
    else {
        return Err(ResidentKernelError::InvalidInput);
    };
    let ResidentValueMut::F64([out]) = output else {
        return Err(ResidentKernelError::InvalidOutput);
    };
    *out = *x * f64::from_bits(kernel.parameters()[0]);
    Ok(true)
}

fn arithmetic_result(executor: &GraphNumericBackend, options: Optimizations) {
    let module = Module::compile(
        "foreign",
        r#"
<logger> := <@{:write(line<string>)}>
report(@o<logger>, label<string>, x<m>) => (r<m>) :=
  @o/line <- label
  r := x.
<+ report"#,
        &[],
    )
    .unwrap();
    let mut catalog = FunctionCatalogBuilder::from_catalog(&mech_stdlib::source_catalog());
    for (name, bind) in [
        (
            "double",
            (|_| Ok(BoundResidentKernel::new(scale, Box::new([2f64.to_bits()]))))
                as mech_core::ResidentKernelFactory,
        ),
        ("half", |_| {
            Ok(BoundResidentKernel::new(
                scale,
                Box::new([0.5f64.to_bits()]),
            ))
        }),
    ] {
        let mut f = module.interface().function("report").unwrap().clone();
        f.origin = format!("foreign/{name}");
        f.register_host_callback(&mut catalog, "slot", [MESSAGE], MEMORY, bind)
            .unwrap();
    }
    let program = r#"+> relay/{<logger>}
+> @out := cli/stdout
<reporter> := <(logger, string, m) => m>
<single> := <writes-at-most(reporter, 1)>
silent(@dest<logger>, label<string>, x<m>) => <m> := x.
~slot<single> := silent
~d<m> := 1e308
~> tick { d = slot(@out, "scaled", d) }
d"#;
    writer_routes_with_catalog(
        executor,
        options,
        program,
        true,
        Arc::new(catalog.build().unwrap()),
        |_| {},
        |rt, sink, _| {
            let state = |rt: &mech_runtime::MechRuntime, expected: f64| {
                let sample = rt.root_symbol_value("d").unwrap();
                assert!(
                    matches!(sample.value().data(), mech_core::ValueData::F64(n) if n.to_f64().to_bits() == expected.to_bits())
                );
            };
            rt.step_active_program().unwrap();
            state(rt, 1e308);
            rt.select_callback("slot", "foreign", "double").unwrap();
            for _ in 0..2 {
                let err = rt.step_active_program().expect_err("nonfinite host result");
                assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
                // Even sending an independent argument must wait for kernel success.
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
                assert!(sink.0.lock().unwrap().is_empty());
                state(rt, 1e308);
            }
            rt.select_callback("slot", "foreign", "half").unwrap();
            rt.step_active_program().unwrap();
            state(rt, 5e307);
            rt.select_callback("slot", "foreign", "double").unwrap();
            rt.step_active_program().unwrap();
            state(rt, 1e308);
            assert_eq!(sink.0.lock().unwrap().concat(), "scaled\nscaled\n");
        },
    );
}

pub(crate) fn check(executor: &GraphNumericBackend, options: Optimizations) {
    arithmetic_result(executor, options);
    let catalog = catalog(OUTPUT);
    for (contract, call) in [
        ("quiet", "slot(@out, \"x\")"),
        ("limited", "slot(@out, \"x\")"),
        ("limited", "emit(slot, @out, \"x\")"),
        ("writer", "emit(slot, @out, \"x\")"),
    ] {
        let live = CLIENT
            .replace("slot<limited>", &format!("slot<{contract}>"))
            .replace("~> tick", "~saved<string> := \"none\"\n~> tick")
            .replace("slot(@out, \"x\")", &format!("saved = {call}"));
        let writer = contract != "quiet";
        let open = contract == "writer";
        writer_routes_with_catalog(
            executor,
            options,
            &live,
            writer,
            catalog.clone(),
            |rt| {
                rt.grant_capability(Arc::new(BasicCapability::from_keys(
                    CapabilityId(72),
                    rt.runtime_context().unwrap().subject().to_owned(),
                    "cli://cli/stdout/other",
                    ["write"],
                )))
                .unwrap();
            },
            |rt, sink, enabled| {
                let mut expected = String::new();
                let mut step = |rt: &mut mech_runtime::MechRuntime, result: &str, text: &str| {
                    rt.step_active_program().unwrap();
                    expected.push_str(text);
                    let sample = rt.root_symbol_value("saved").unwrap();
                    assert_eq!(
                        sample.value().canonical_data_draft().unwrap(),
                        mech_core::ValueDataDraft::String(result.into())
                    );
                    assert_eq!(sink.0.lock().unwrap().concat(), expected);
                };
                step(rt, "x", "");
                rt.select_callback("slot", "foreign", "echo").unwrap();
                step(rt, "host-x", "");
                if writer {
                    rt.select_callback("slot", "relay", "log").unwrap();
                    step(rt, "x", "x\n");
                }
                assert_eq!(rt.select_callback("slot", "foreign", "log").is_ok(), writer);
                step(rt, "host-x", if writer { "host-x\n" } else { "" });
                let twice = rt.select_callback("slot", "foreign", "twice");
                assert_eq!(twice.is_ok(), open);
                let committed = if open {
                    "x\nhost-x\n"
                } else if writer {
                    "host-x\n"
                } else {
                    ""
                };
                step(rt, "host-x", committed);
                // Additional live authority cannot change the slot itself.
                for name in ["other", "unverified"] {
                    assert!(rt.select_callback("slot", "foreign", name).is_err());
                }
                step(rt, "host-x", committed);
                assert_eq!(rt.select_callback("slot", "foreign", "open").is_ok(), open);
                step(rt, "host-x", if writer { "host-x\n" } else { "" });
                if writer {
                    enabled.store(false, Ordering::SeqCst);
                    assert!(rt.select_callback("slot", "foreign", "echo").is_err());
                    assert!(rt.step_active_program().is_err());
                    assert_eq!(sink.0.lock().unwrap().concat(), expected);
                }
            },
        );
    }
}

#[test]
fn host_callback_bound_survives_compilation_and_replacement() {
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let executor = GraphNumericBackend::new(None, options.lanes, options.lanes);
        check(&executor, options);
    }
}

#[test]
fn host_callback_missing_or_conflicting_evidence_is_not_callable() {
    let declarations = declarations();
    let mut catalog = FunctionCatalogBuilder::from_catalog(&mech_stdlib::source_catalog());
    for field in ["writes", "requires", "may_fail"] {
        let mut bytes = serde_json::to_value(&declarations).unwrap();
        bytes["values"]["log"]["Function"]["summary"]
            .as_object_mut()
            .unwrap()
            .remove(field)
            .unwrap();
        let err = Interface::decode(&serde_json::to_vec(&bytes).unwrap()).unwrap_err();
        assert!(err.contains(&format!("missing field `{field}`")), "{err}");
    }
    let log = || declarations.function("log").unwrap().clone();
    let mut unchecked = log();
    unchecked.signature.writes = None;
    let mut mismatched = log();
    mismatched.signature.inputs[1].consume = true;
    let mut protocol = log();
    protocol.summary.requires[0].assignment = true;
    let mut unclassified = log();
    unclassified.summary.requires[0].recovery = mech_engine::draft16::Recovery::Prepared;
    let mut numeric = log();
    let mech_engine::draft16::Kind::Context(view) = &mut numeric.signature.inputs[0].kind else {
        unreachable!()
    };
    view[0].payload = Some(mech_engine::draft16::Kind::Numeric(
        mech_engine::draft16::NumericKind::scalar(mech_engine::draft16::Repr::U64),
    ));
    numeric.summary.requires[0].access = view[0].clone();
    let mut no_payload = log();
    no_payload.summary.requires[0].access.payload = None;
    let mut missing_view = log();
    let mech_engine::draft16::Kind::Context(view) = &mut missing_view.signature.inputs[0].kind
    else {
        unreachable!()
    };
    let mut unknown = view[0].clone();
    unknown.operation = ":unknown".into();
    view.push(unknown);
    for (callable, sends, diagnostic) in [
        (missing_view, vec![OUTPUT], "missing recovery contract"),
        (unchecked, vec![OUTPUT], "write evidence disagrees"),
        (mismatched, vec![OUTPUT], "transfer modes"),
        (protocol, vec![OUTPUT], "send-only"),
        (unclassified, vec![OUTPUT], "invalid access evidence"),
        (no_payload, vec![OUTPUT], "invalid access evidence"),
        (numeric, vec![MESSAGE], "incompatible host payload"),
        (log(), vec![MESSAGE, OUTPUT], "2 sends, contract permits 1"),
        (
            log(),
            vec![HostSend {
                requirement: 1,
                ..OUTPUT
            }],
            "no declared requirement",
        ),
        (
            log(),
            vec![HostSend {
                payload: HostPayload::Argument(0),
                ..OUTPUT
            }],
            "incompatible host payload",
        ),
    ] {
        let error = callable
            .register_host_callback(&mut catalog, "slot", sends, MEMORY, bind_prefix)
            .unwrap_err();
        assert!(error.contains(diagnostic), "{error}");
    }
    // All failures precede registration.
    log()
        .register_host_callback(&mut catalog, "slot", [OUTPUT], MEMORY, bind_prefix)
        .unwrap();
}

#[test]
fn host_callback_binding_is_checked_before_provider_admission() {
    let full = catalog(OUTPUT);
    let changed = catalog(MESSAGE);
    let changed_keys = full
        .resident_factories()
        .filter(|(k, _)| {
            changed
                .resident_factory(&k.module_path, &k.operation_name)
                .is_none()
        })
        .count();
    assert_eq!(
        changed_keys, 1,
        "only the ordered send plan for log changed"
    );
    let mut stripped = FunctionCatalogBuilder::from_catalog(&mech_stdlib::source_catalog());
    for (key, entry) in full
        .resident_factories()
        .filter(|(key, _)| key.module_path.as_ref() == ["host-callback"])
    {
        assert_eq!(entry.key(), key);
        // Even the same factory pointer loses its contract on replacement.
        stripped
            .insert_resident_factory_entry(entry.clone().with_factory(entry.factory()))
            .unwrap();
    }
    let stripped = Arc::new(stripped.build().unwrap());
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let product = builder(Sink::default(), true)
            .function_catalog(full.clone())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options)
            .compile_source_artifact(CLIENT)
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for incomplete in [
            mech_stdlib::source_catalog(),
            changed.clone(),
            stripped.clone(),
        ] {
            for decoded in [false, true] {
                // The deliberately missing provider must not be consulted.
                let mut rt = RuntimeBuilder::new()
                    .function_catalog(incomplete.clone())
                    .build()
                    .unwrap();
                let e = if decoded {
                    rt.load_bytecode_program(&bytes, Retained)
                } else {
                    rt.load_compiled_program(product.artifact().clone(), Retained)
                }
                .err()
                .expect("missing host contract");
                assert!(
                    e.display_message()
                        .contains("missing verified host callback"),
                    "{e:?}"
                );
            }
        }
    }
}

#[test]
fn host_factories_cannot_claim_a_foreign_ownership_protocol() {
    let source = r#"<ticket!> ::= <u64>
take(t<ticket!>) => <u64> := 5u64.
observe(t<ticket>) => <u64> := 5u64.
<+ <ticket>
<+ take
<+ observe"#;
    let producer = Module::compile("foreign", source, &[]).unwrap();
    let interface = Interface::decode(&producer.interface().encode().unwrap()).unwrap();
    let mut catalog = FunctionCatalogBuilder::from_catalog(&mech_stdlib::source_catalog());
    for name in ["take", "observe"] {
        let err = interface
            .function(name)
            .unwrap()
            .clone()
            .register_host_callback(&mut catalog, "slot", [], MEMORY, bind_prefix)
            .unwrap_err();
        assert!(err.contains("copyable value ports"), "{err}");
    }
}
