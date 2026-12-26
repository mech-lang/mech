//! Exercise the ordinary resolver, capability kernel, runtime and CLI.
//! Kernel-level comparison of raw floating bits lives in mech-gpu.
#![cfg(all(feature = "run", not(feature = "no_std")))]

use std::process::{Command, Output};
fn reference(args: &[&str]) -> Output {
    run(&[&["--draft16-reference"][..], args].concat())
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mech"))
        .args(["run", "--quiet"])
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}
fn success(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}
fn rejected(output: Output, why: &str) {
    assert!(!output.status.success());
    assert!(
        output.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(why), "{stderr}");
}

const CLIENT: &str = "examples/draft16/client.mec";
#[test]
fn reference_run_resolves_relay_and_uses_runtime_authority() {
    assert_eq!(success(reference(&[CLIENT])), "hello\naudit\nx\n");
    rejected(
        reference(&["--deny-default-capabilities", CLIENT]),
        "AuthorizationDenied",
    );
    rejected(
        reference(&["+> @out := cli/stdout\n@out/line <- \"hidden\"\nx := 1.0 / 0.0"]),
        "division by zero",
    );
    rejected(reference(&["ab_cd := 3"]), "ab-cd");
    rejected(
        reference(&[
            "+> @args := cli/args\n@one := @args{:read(1)}\nx := @one/2",
            "--capabilities",
            ":cli/args",
            "--",
            "yes",
            "no",
        ]),
        "does not permit",
    );
}
#[test]
fn reference_routes_both_modes_to_requested_executors() {
    let source = "~a<m_f64> := 0.5\nb<ft_f64> := 1\ny<cm_f64> := a + b";
    let invalid = "<logger> := <@{:write(line<string>)}>\n<writer> := <(logger,string) => string>\n<limited> := <writes-at-most(writer,1)>\ntwice(@o<logger>, s<string>) => (y<string>) :=\n  @o/line <- s\n  @o/line <- s\n  y := s.\nf<limited> := twice";
    for flags in [&["--draft16"][..], &["--draft16", "--no-opt"]] {
        rejected(run(&[flags, &[invalid]].concat()), "limit");
        rejected(
            run(&[flags, &[source]].concat()),
            "unsupported-checked-call",
        );
    }
    for backend in [
        "resident",
        "interpreter",
        #[cfg(feature = "draft16-native")]
        "native",
        #[cfg(feature = "draft16-gpu")]
        "gpu",
    ] {
        for optimized in [false, true] {
            let mut args = vec!["--backend", backend];
            if !optimized {
                args.push("--no-opt");
            }
            let mut trial = args.clone();
            trial.extend(["--runtime-info", source]);
            let output = reference(&trial);
            if backend == "gpu"
                && !output.status.success()
                && std::env::var("MECH_REQUIRE_GPU").as_deref() != Ok("1")
                && String::from_utf8_lossy(&output.stderr)
                    .contains("no hardware wgpu adapter is available")
            {
                continue;
            }
            let info = success(output);
            let stats: serde_json::Value =
                serde_json::from_str(info.trim().strip_prefix("MECH_RUNTIME_INFO ").unwrap())
                    .unwrap();
            assert_eq!(stats["route"], "draft16-reference");
            assert_eq!(stats["routing_policy"], "draft16-reference");
            assert!(stats["program_revision"].is_null());
            assert_eq!(stats["backend"], backend);
            assert_eq!(stats["optimized"], optimized);
            assert_eq!(
                stats["dispatched_lanes"],
                usize::from(backend != "interpreter")
            );
            assert_eq!(stats["host_lanes"], usize::from(backend == "interpreter"));
            assert_eq!(stats["folded_initializers"], usize::from(optimized));
            assert_eq!(
                success(reference(&[args.as_slice(), &[CLIENT]].concat())),
                "hello\naudit\nx\n"
            );
            rejected(reference(&[args.as_slice(), &[invalid]].concat()), "limit");
        }
    }
}

#[test]
fn checked_slot_controls_reservation_and_grants_independently() {
    let source = r#"+> @out := cli/stdout
<logger> := <@{:write(line<string>)}>
<writer> := <(logger,string) => string>
<slot> := <writes-at-most(writer,1)>
echo(@o<logger>, x<string>) => <string> := x.
log(@o<logger>, x<string>) => (y<string>) :=
  @o/line <- x
  y := x.
observe(f<slot>, @dest<logger>, s<string>) => <string> := f(@dest,s).
observe(echo,@out,"x")"#;
    let quiet = source.replace("writes-at-most(writer,1)", "no-writes(writer)");
    assert!(success(reference(&["--deny-default-capabilities", &quiet])).is_empty());
    rejected(
        reference(&["--deny-default-capabilities", source]),
        "AuthorizationDenied",
    );
    let send = source.replace("observe(echo,", "observe(log,");
    for (code, slots) in [
        (&send, 1),
        (&send.replace("writes-at-most(writer,1)", "writer"), 0),
    ] {
        for optimized in [false, true] {
            let mut args = vec!["--runtime-info", code.as_str()];
            if !optimized {
                args.push("--no-opt");
            }
            let output = success(reference(&args));
            let info: serde_json::Value =
                serde_json::from_str(output.trim().strip_prefix("x\nMECH_RUNTIME_INFO ").unwrap())
                    .unwrap();
            assert_eq!(info["staged_actions"], 1);
            let reserved = if optimized { slots } else { 0 };
            assert_eq!(info["reserved_slots"], reserved);
            assert_eq!(info["commit_moves"], 1 - reserved);
        }
    }
}

fn graph_revision(args: &[&str]) -> String {
    let output = success(run(&[&["--runtime-info"][..], args].concat()));
    let stats: serde_json::Value =
        serde_json::from_str(output.trim().strip_prefix("MECH_RUNTIME_INFO ").unwrap()).unwrap();
    assert_eq!(stats["route"], "resident-pure");
    assert_eq!(stats["routing_policy"], "require-resident");
    assert!(stats.get("backend").is_none());
    assert!(stats.get("optimized").is_none());
    let revision = stats["program_revision"].as_str().unwrap();
    assert_eq!(revision.len(), 64);
    revision.to_owned()
}

#[test]
fn ordinary_source_keeps_its_graph_across_flags_and_annotations() {
    for source in [
        "plain := 1 / 2",
        r#"same := "a" == "a""#,
        "annotated<f64> := 0.5",
        "~state<f64> := 1.0\nstate = state + 1.0\nstate",
    ] {
        let baseline = graph_revision(&[source]);
        for flags in [
            &["--no-opt"][..],
            &["--backend", "resident"],
            &["--draft16"],
            &["--draft16", "--no-opt", "--backend", "resident"],
        ] {
            assert_eq!(
                graph_revision(&[flags, &[source]].concat()),
                baseline,
                "{source}, {flags:?}"
            );
        }
    }
}

#[cfg(feature = "pretty_print")]
#[test]
fn standard_and_opt_in_graphs_preserve_literals_layout_and_catalog_calls() {
    for (expression, expected) in [
        ("1 / 2", "f64\n0.5"),
        ("1/2", "r64\n1/2"),
        (r#""a" == "a""#, "bool\ntrue"),
        ("[8 -11 -3]", "matrix\n[8 -11 -3]"),
        ("[8 - 11 - 3]", "matrix\n[-6]"),
        ("set/union({1, 1, 2}, {2, 3})", "{1, 2, 3}"),
    ] {
        for prefix in ["", "tag<u8> := 1\n"] {
            let source = format!("{prefix}answer := {expression}");
            for flags in [&[][..], &["--draft16", "--no-opt", "--backend", "resident"]] {
                let output = success(
                    Command::new(env!("CARGO_BIN_EXE_mech"))
                        .args(["--no-config", "run"])
                        .args(flags)
                        .arg(&source)
                        .output()
                        .unwrap(),
                );
                assert!(output.trim().ends_with(expected), "{source}: {output:?}");
            }
        }
    }
}

#[test]
fn executor_selection_cannot_opt_into_reference_evaluation() {
    for backend in ["interpreter", "native", "gpu"] {
        for mode in [&[][..], &["--draft16"][..]] {
            rejected(
                run(&[mode, &["--backend", backend, "plain := 1 / 2"]].concat()),
                "cannot execute a resident graph",
            );
        }
    }
    rejected(
        run(&["--draft16", "--draft16-reference", "x := 1"]),
        "--draft16-reference",
    );
    // Unsupported standard syntax must not fall through to either opt-in mode.
    let output = run(&[CLIENT]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}

fn client_revision(args: &[&str]) -> String {
    let output = success(run(&[&["--runtime-info"][..], args].concat()));
    let stats: serde_json::Value = serde_json::from_str(
        output
            .trim()
            .strip_prefix("hello\naudit\nx\nMECH_RUNTIME_INFO ")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(stats["route"], "resident-external");
    assert_eq!(stats["routing_policy"], "require-resident");
    assert!(stats.get("backend").is_none());
    let revision = stats["program_revision"].as_str().unwrap();
    assert_eq!(revision.len(), 64);
    revision.to_owned()
}

#[test]
fn draft16_closed_calls_use_the_resident_external_graph() {
    let revision = client_revision(&["--draft16", CLIENT]);
    assert_eq!(
        revision,
        client_revision(&["--draft16", "--no-opt", CLIENT])
    );
    rejected(
        run(&["--draft16", "--deny-default-capabilities", CLIENT]),
        "AuthorizationDenied",
    );
}

#[cfg(feature = "build")]
#[test]
fn build_uses_the_same_opt_in_graph_and_bytecode_needs_no_source_flags() {
    let directory = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let source = directory.path().join("counter.mec");
    let bytecode = source.with_extension("mecb");
    let source_text = include_str!("../examples/draft16/counter.mec");
    std::fs::write(&source, source_text).unwrap();
    let source = source.to_str().unwrap();
    let bytecode = bytecode.to_str().unwrap();
    let build = |flag: &str, source: &str, bytecode: &str| {
        Command::new(env!("CARGO_BIN_EXE_mech"))
            .args([
                "--no-config",
                "build",
                flag,
                "--emit",
                "bytecode",
                "-o",
                bytecode,
                source,
            ])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap()
    };
    assert!(
        !build("--draft16-reference", source, bytecode)
            .status
            .success()
    );
    success(build("--draft16", source, bytecode));
    let revision = graph_revision(&["--draft16", source]);
    assert_eq!(revision, graph_revision(&[bytecode]));
    rejected(reference(&[bytecode]), "requires a Mech source root");

    let client = directory.path().join("client.mecb");
    let client = client.to_str().unwrap();
    success(build("--draft16", CLIENT, client));
    assert_eq!(
        client_revision(&["--draft16", CLIENT]),
        client_revision(&[client])
    );
}
