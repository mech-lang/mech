//! Exercise the ordinary resolver, capability kernel, runtime and CLI.
//! Kernel-level comparison of raw floating bits lives in mech-gpu.
#![cfg(all(feature = "run", not(feature = "no_std")))]

use std::process::{Command, Output};
fn run(args: &[&str]) -> Output {
    invoke("run", args)
}

fn check(args: &[&str]) -> Output {
    invoke("check", args)
}

fn invoke(command: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mech"))
        .args([command, "--quiet"])
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}
fn unavailable_optional_gpu(backend: &str, output: &Output) -> bool {
    backend == "gpu"
        && !output.status.success()
        && std::env::var("MECH_REQUIRE_GPU").as_deref() != Ok("1")
        && String::from_utf8_lossy(&output.stderr).contains("no hardware wgpu adapter is available")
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

const BACKENDS: &[&str] = &[
    "interpreter",
    "resident",
    #[cfg(feature = "draft16-native")]
    "native",
    #[cfg(feature = "draft16-gpu")]
    "gpu",
];

const CLIENT: &str = "examples/draft16/client.mec";
#[test]
fn check_uses_the_same_product_without_publishing_until_requested() {
    let relay = "examples/draft16/relay.mec";
    assert!(success(check(&[CLIENT])).is_empty());
    assert!(success(check(&[relay, CLIENT])).is_empty());
    rejected(
        check(&["examples/draft16/counter.mec", CLIENT]),
        "not a dependency",
    );
    let output = success(run(&["--runtime-info", CLIENT]));
    assert_eq!(
        success(check(&["--run", "--runtime-info", relay, CLIENT])),
        output
    );
    assert!(output.starts_with("hello\naudit\nx\n"));
    rejected(
        check(&["--run", "--deny-default-capabilities", CLIENT]),
        "AuthorizationDenied",
    );
    rejected(check(&["--backend", "gpu", CLIENT]), "--run");
}

#[test]
fn check_only_does_not_read_live_arguments_and_run_preserves_payload_flags() {
    let echo = "+> @args := cli/args\n+> @out := cli/stdout\n@out/line <- @args/1\n0u64";
    assert!(success(check(&[echo])).is_empty());
    rejected(check(&[echo, "--", "input"]), "--run");
    for payload in ["--legacy-types", "--draft16-reference", "--no-opt"] {
        let arguments = ["--capabilities", ":cli/args", echo, "--", payload];
        let output = success(check(&[&["--run"][..], &arguments].concat()));
        assert_eq!(output, format!("{payload}\n"));
        assert_eq!(output, success(run(&arguments)));
    }
}

#[test]
fn terminal_sends_keep_their_stream_when_an_unrelated_store_has_units() {
    for stream in ["stdout", "stderr"] {
        for base in [format!("cli://{stream}"), format!("cli://cli/{stream}")] {
            for result in ["result := 1", "result<m_u32> := 1"] {
                let source = format!(
                    "@stream := {base}{{:write(line), :write(text)}}\n@sink := @stream{{:write(line)}}\n@sink/line <- \"sent\"\n{result}"
                );
                for flags in [&[][..], &["--no-opt"]] {
                    let args = [flags, &[source.as_str()]].concat();
                    let checked = check(&args);
                    assert!(checked.stderr.is_empty(), "{source}: {checked:?}");
                    assert!(success(checked).is_empty());
                    let sent = run(&args);
                    assert!(sent.status.success(), "{source}: {sent:?}");
                    let (out, err) = if stream == "stdout" {
                        ("sent\n", "")
                    } else {
                        ("", "sent\n")
                    };
                    assert_eq!(sent.stdout, out.as_bytes(), "{source}");
                    assert_eq!(sent.stderr, err.as_bytes(), "{source}");
                }
            }
        }
    }
}

#[test]
fn fixed_optional_rows_check_declared_axes_even_when_absent() {
    for flags in [&[][..], &["--no-opt"]] {
        for rows in ["[1 2]", "_"] {
            let prefix = format!("q<[m]:1,2?> := {rows}\n");
            let ok = format!("{prefix}p<[cm]:1,2?> := q\np");
            assert!(success(check(&[flags, &[&ok]].concat())).is_empty());
            for (unit, width, diagnostic) in [
                ("cm", 3, "shape mismatch"),
                ("s", 2, "incompatible dimensions"),
            ] {
                let input = format!("{prefix}p<[{unit}]:1,{width}?> := q\np");
                let args = [flags, &[&input]].concat();
                rejected(check(&args), diagnostic);
                rejected(run(&args), diagnostic);
            }
        }
    }
}

#[test]
fn recursive_calls_cannot_change_a_kind_or_unit_substitution() {
    // Keep the width fixed to isolate the substitution check. For mutual
    // recursion only the edge back to the active declaration changes it.
    for (kind, input, changed) in [
        ("*T", "[4 5 6]", "[true false true]"),
        (
            "quantity(*L<unit(length)>, f64)",
            "[4<m> 5<m> 6<m>]",
            "[1<ft> 2<ft> 3<ft>]",
        ),
    ] {
        let function = |name: &str, arm: &str| {
            format!(
                "{name}(v<[{kind}]:1,*n>, done<bool>) => <f64>\n  ├ (*, true) => 7.0\n  └ (*, *) => {arm}.\n"
            )
        };
        let control = format!("{}out := step({input}, true)\nout", function("step", "0.0"));
        let recur = format!("step({changed}, true)");
        let direct = function("step", &recur);
        let mutual = function("step", &format!("back({input}, true)")) + &function("back", &recur);
        for flags in [&[][..], &["--no-opt"]] {
            let args = [flags, &[control.as_str()]].concat();
            assert!(success(check(&args)).is_empty());
            let result = success(
                Command::new(env!("CARGO_BIN_EXE_mech"))
                    .args(["--no-config", "run"])
                    .args(&args)
                    .current_dir(env!("CARGO_MANIFEST_DIR"))
                    .output()
                    .unwrap(),
            );
            assert!(result.lines().any(|line| line == "f64"), "{result}");
            if cfg!(feature = "pretty_print") {
                assert_eq!(result.lines().last(), Some("7"));
            }
            for (definitions, line) in [(&direct, 4), (&mutual, 7)] {
                let source = format!("{definitions}out := step({input}, false)\nout");
                let args = [flags, &[source.as_str()]].concat();
                let reason = format!(
                    "line {line}: binding out: changed specialization on recursive entry to step"
                );
                rejected(check(&args), &reason);
                rejected(run(&args), &reason);
            }
        }
    }
}

#[test]
fn check_rejects_signed_division_and_remainder_faults() {
    for flags in [&[][..], &["--no-opt"]] {
        for (prefix, zero_error) in [
            ("", "nonzero divisor"),
            ("tag<m> := 1\n", "division by zero"),
        ] {
            for operator in ["%", "/"] {
                let expr = |d: i8| format!("{prefix}x<i8> := -128\ny := x {operator} {d}\ny");
                assert!(success(check(&[flags, &[&expr(1)]].concat())).is_empty());
                for (divisor, diagnostic) in [(-1, "division overflow"), (0, zero_error)] {
                    let source = expr(divisor);
                    rejected(check(&[flags, &[&source]].concat()), diagnostic);
                }
            }
        }
    }
}

#[test]
fn check_run_and_run_reject_incompatible_contracts_before_effects() {
    let invalid = "<logger> := <@{:write(line<string>)}>\n<writer> := <(logger,string) => string>\n<limited> := <writes-at-most(writer,1)>\ntwice(@o<logger>, s<string>) => (y<string>) :=\n  @o/line <- s\n  @o/line <- s\n  y := s.\nf<limited> := twice";
    for flags in [&[][..], &["--no-opt"]] {
        for (source, reason) in [
            (invalid, "limit"),
            (
                "+> @out := cli/stdout\nbad(x<string>) => <string> :=\n  @out/line <- x\n  x.\nbad(\"hi\")",
                "@out",
            ),
            (
                "@out := cli://cli/stdout{:read(*)}\n@out/line <- \"hidden\"",
                "does not permit",
            ),
            (
                "+> @out := cli/stdout\n@out/line <- \"hidden\"\nx := 1.0 / 0.0",
                "nonzero divisor",
            ),
            ("ab_cd := 3", "ab-cd"),
        ] {
            let args = [flags, &[source]].concat();
            rejected(run(&args), reason);
            rejected(check(&args), reason);
            rejected(check(&[&["--run"][..], &args].concat()), reason);
        }
        for args in [
            "+> @out := cli/stdout\n@out/line = \"invalid\"",
            "+> @args := cli/args\n@one := @args{:read(1)}\nx := @one/2",
        ] {
            for outcome in [run(&[args]), check(&["--run", args])] {
                assert!(!outcome.status.success());
                assert!(outcome.stdout.is_empty());
            }
        }
    }
}

#[test]
fn a_unit_cannot_enable_a_missing_catalog_export() {
    for op in ["math/tan", "math/sin", "math/sqrt"] {
        let ordinary = format!("+> math\ny := {op}(0f64)");
        let linked = format!("+> math\nd<m> := 1\ny := {op}(0f64)");
        let visible = check(&[&ordinary]).status.success();
        for program in [&ordinary, &linked] {
            for result in [check(&[program]), run(&[program])] {
                if visible {
                    success(result);
                } else {
                    rejected(result, "unknown-function");
                }
            }
        }
    }
}

#[test]
fn callback_specialization_must_preserve_grant_obligations() {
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
    assert!(success(run(&["--deny-default-capabilities", &quiet])).is_empty());
    for flags in [&[][..], &["--no-opt"]] {
        let args = [flags, &[source]].concat();
        assert!(success(check(&args)).is_empty());
        assert!(success(run(&args)).is_empty());
        let denied = [&["--deny-default-capabilities"][..], &args].concat();
        rejected(run(&denied), "AuthorizationDenied");
        rejected(
            check(&[&["--run"][..], &denied].concat()),
            "AuthorizationDenied",
        );
    }
    let send = source.replace("observe(echo,", "observe(log,");
    for code in [&send, &send.replace("writes-at-most(writer,1)", "writer")] {
        for flags in [&[][..], &["--no-opt"]] {
            let args = [flags, &["--runtime-info", code.as_str()]].concat();
            let output = success(run(&args));
            assert_eq!(success(check(&[&["--run"][..], &args].concat())), output);
            let info: serde_json::Value =
                serde_json::from_str(output.trim().strip_prefix("x\nMECH_RUNTIME_INFO ").unwrap())
                    .unwrap();
            assert_eq!(info["route"], "resident-external");
            assert_eq!(info["effects"], 1);
        }
    }
}

fn graph_revision(args: &[&str]) -> String {
    let output = success(run(&[&["--runtime-info"][..], args].concat()));
    let stats: serde_json::Value =
        serde_json::from_str(output.trim().strip_prefix("MECH_RUNTIME_INFO ").unwrap()).unwrap();
    assert_eq!(stats["route"], "resident-pure");
    assert_eq!(stats["routing_policy"], "require-resident");
    let selected = args.windows(2).find(|a| a[0] == "--backend").map(|a| a[1]);
    if selected.is_some() || args.contains(&"--no-opt") {
        assert_eq!(stats["backend"], selected.unwrap_or("resident"));
        assert_eq!(stats["optimized"], !args.contains(&"--no-opt"));
    } else {
        assert!(stats.get("backend").is_none());
    }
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
            &["--no-opt", "--backend", "resident"],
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
fn journey_converts_the_literal_column_before_dividing() {
    for flags in [&[][..], &["--no-opt"]] {
        let output = success(
            Command::new(env!("CARGO_BIN_EXE_mech"))
                .args(["--no-config", "run"])
                .args(flags)
                .arg("examples/draft16/journey.mec")
                .current_dir(env!("CARGO_MANIFEST_DIR"))
                .output()
                .unwrap(),
        );
        assert!(output.trim().ends_with("f64\n3.048"), "{output:?}");
    }
}

#[cfg(feature = "pretty_print")]
#[test]
fn graph_policies_preserve_literals_layout_and_catalog_calls() {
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
            for flags in [&[][..], &["--no-opt", "--backend", "resident"]] {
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
    let source = "a<m_f64> := 0.5\nb<ft_f64> := 1\nx<cm_f64> := a + b";
    let expected = graph_revision(&[source]);
    for &backend in BACKENDS {
        for mode in [&[][..], &["--no-opt"][..]] {
            let args = [mode, &["--runtime-info", "--backend", backend, source]].concat();
            let result = run(&args);
            if unavailable_optional_gpu(backend, &result) {
                continue;
            }
            let text = success(result);
            let checked = success(check(&[&["--run"][..], &args].concat()));
            assert_eq!(text, checked, "check --run and run diverged on {backend}");
            let info: serde_json::Value =
                serde_json::from_str(text.trim().strip_prefix("MECH_RUNTIME_INFO ").unwrap())
                    .unwrap();
            assert_eq!(info["route"], "resident-pure");
            assert_eq!(info["program_revision"], expected);
            assert_eq!(info["backend"], backend);
            assert_eq!(info["optimized"], !args.contains(&"--no-opt"));
            let key = if backend == "interpreter" {
                "host_lanes"
            } else {
                "dispatched_lanes"
            };
            assert_eq!(info[key], 1);
        }
    }
    #[cfg(not(feature = "draft16-native"))]
    rejected(
        run(&["--backend", "native", source]),
        "native backend unavailable",
    );
    #[cfg(not(feature = "draft16-gpu"))]
    rejected(
        run(&["--backend", "gpu", source]),
        "GPU backend unavailable",
    );
}

#[test]
fn obsolete_language_switches_fail_and_cannot_disable_checks() {
    for flag in ["--draft16", "--draft16-reference", "--legacy-types"] {
        for command in ["check", "run"] {
            rejected(invoke(command, &[flag, "x := 1"]), flag);
        }
    }
    for source in [
        "x := 1.0 / 0.0",
        "take(x<f64>) => <f64> := x.\nn<u64> := 5\ny := take(n)",
    ] {
        for flags in [&[][..], &["--no-opt"]] {
            assert!(
                !run(&[flags, &[source]].concat()).status.success(),
                "{source}"
            );
        }
    }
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
    assert_eq!(stats.get("backend").is_some(), args.contains(&"--no-opt"));
    let revision = stats["program_revision"].as_str().unwrap();
    assert_eq!(revision.len(), 64);
    revision.to_owned()
}

#[test]
fn draft16_closed_calls_use_the_resident_external_graph() {
    let revision = client_revision(&[CLIENT]);
    assert_eq!(revision, client_revision(&["--no-opt", CLIENT]));
    rejected(
        run(&["--deny-default-capabilities", CLIENT]),
        "AuthorizationDenied",
    );
}

#[test]
fn run_activates_rational_arithmetic_with_the_cli_catalog() {
    for flags in [&[][..], &["--no-opt"]] {
        for (body, expected) in [
            ("x<m_r64> := 5<m> + 10<ft>\nx", "1006/125"),
            ("x<m_r64> := 10<ft> + 5<m>\nx", "1006/125"),
            ("~x<m_r64> := 5\ny<ft_r64> := 10\nx + y", "1006/125"),
            ("a<r64> := 1\nb<r64> := 2\n(a - b) * b / b", "-1/1"),
        ] {
            let output = success(
                Command::new(env!("CARGO_BIN_EXE_mech"))
                    .args(["--no-config", "run"])
                    .args(flags)
                    .arg(body)
                    .current_dir(env!("CARGO_MANIFEST_DIR"))
                    .output()
                    .unwrap(),
            );
            if cfg!(feature = "pretty_print") {
                assert_eq!(output.lines().last(), Some(expected), "{body}\n{output}");
            }
        }
    }
}

#[test]
fn run_activates_checked_complex_operations_with_the_cli_catalog() {
    let source = "voltage<V_cr64> := 3<V> + 4i<V>\n\
                  amperage<A_cr64> := 1<A> + 2i<A>\n\
                  impedance<Ohm_cr64> := voltage / amperage\n\
                  approx<Ohm_c64> := impedance\n\
                  imag(conj(approx))";
    for flags in [&[][..], &["--no-opt"]] {
        success(run(&[flags, &[source]].concat()));
    }
}

#[cfg(feature = "pretty_print")]
#[test]
fn run_does_not_print_private_storage() {
    let directory = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let path = directory.path().join("calendar.mec");
    std::fs::write(&path, "<month> ::= <u8:1..=12>\nm<month> := 6\nm").unwrap();
    for args in [vec![], vec!["--no-opt"]] {
        let printed = success(
            Command::new(env!("CARGO_BIN_EXE_mech"))
                .args(["--no-config", "run"])
                .args(args)
                .arg(&path)
                .current_dir(env!("CARGO_MANIFEST_DIR"))
                .output()
                .unwrap(),
        );
        assert_eq!(printed.lines().last(), Some("<opaque>"), "{printed}");
    }
}

#[cfg(feature = "pretty_print")]
#[test]
fn run_prints_the_program_result_before_named_tick_bindings() {
    let counter = include_str!("../examples/draft16/counter.mec");
    let directory = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let path = directory.path().join("counter.mec");
    for prefix in ["", "distance<m> := 1\n"] {
        std::fs::write(&path, format!("{prefix}{counter}")).unwrap();
        for args in [
            vec![path.to_str().unwrap()],
            vec!["--no-opt", path.to_str().unwrap()],
        ] {
            let printed = success(
                Command::new(env!("CARGO_BIN_EXE_mech"))
                    .args(["--no-config", "run"])
                    .args(args)
                    .current_dir(env!("CARGO_MANIFEST_DIR"))
                    .output()
                    .unwrap(),
            );
            assert!(printed.trim_end().ends_with("[0 0]"), "{printed}");
        }
    }
}

#[cfg(feature = "build")]
#[test]
fn configured_float_intermediates_apply_only_when_compiling_source() {
    let directory = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let config = directory.path().join("mech.mcfg");
    let source = directory.path().join("activation.mec");
    let bytecode = source.with_extension("mecb");
    let set = |mode: &str| {
        std::fs::write(
            &config,
            format!("config := {{compiler: {{float-intermediates: \"{mode}\"}}}}\n"),
        )
        .unwrap();
    };
    let program = "1.0 / (1.0 / 0.0)";
    std::fs::write(&source, program).unwrap();
    let invoke = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_mech"))
            .args(args)
            .current_dir(directory.path())
            .output()
            .unwrap()
    };
    set("ieee");
    success(invoke(&["check", "--quiet", "activation.mec"]));
    success(invoke(&["check", "--quiet", "--run", "activation.mec"]));
    let result = success(invoke(&["run", "activation.mec"]));
    assert_eq!(result, success(invoke(&["run", program])));
    assert_eq!(
        result,
        success(invoke(&[
            "--config",
            "mech.mcfg",
            "run",
            "--no-opt",
            "activation.mec"
        ]))
    );
    rejected(
        invoke(&[
            "build",
            "--float-intermediates",
            "checked",
            "--emit",
            "bytecode",
            "-o",
            "activation.mecb",
            "activation.mec",
        ]),
        "division by zero",
    );
    assert!(!bytecode.exists());
    rejected(
        invoke(&[
            "run",
            "--quiet",
            "--float-intermediates",
            "checked",
            "activation.mec",
        ]),
        "division by zero",
    );
    rejected(
        invoke(&["--no-config", "check", "--quiet", "activation.mec"]),
        "division by zero",
    );
    success(invoke(&[
        "build",
        "--emit",
        "bytecode",
        "-o",
        "activation.mecb",
        "activation.mec",
    ]));
    assert!(bytecode.is_file());
    set("checked");
    rejected(
        invoke(&["run", "--quiet", "activation.mec"]),
        "division by zero",
    );
    assert_eq!(
        result,
        success(invoke(&[
            "run",
            "--float-intermediates",
            "ieee",
            "activation.mec"
        ]))
    );
    assert_eq!(result, success(invoke(&["run", "activation.mecb"])));
    rejected(
        invoke(&[
            "run",
            "--quiet",
            "--float-intermediates",
            "ieee",
            "activation.mecb",
        ]),
        "fixed in bytecode",
    );
    set("fast");
    rejected(
        invoke(&[
            "--config",
            "mech.mcfg",
            "check",
            "--quiet",
            "activation.mec",
        ]),
        "compiler.float-intermediates",
    );
}

#[cfg(feature = "build")]
#[test]
fn ieee_intermediates_are_a_source_choice_preserved_by_build() {
    let directory = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let source = directory.path().join("activation.mec");
    let bytecode = source.with_extension("mecb");
    std::fs::write(
        &source,
        "+> math\n~x<f64> := -1010.583223419007\n1.0 / (1.0 + math/exp(0.0 - x))",
    )
    .unwrap();
    let source = source.to_str().unwrap();
    let bytecode = bytecode.to_str().unwrap();
    let mode = ["--float-intermediates", "ieee"];
    success(
        Command::new(env!("CARGO_BIN_EXE_mech"))
            .args(["--no-config", "build", "--emit", "bytecode", "-o", bytecode])
            .args(mode)
            .arg(source)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap(),
    );
    for flags in [&[][..], &["--no-opt"]] {
        rejected(run(&[flags, &[source]].concat()), "Arithmetic");
        let args = [flags, &mode, &[source]].concat();
        success(check(&[&["--run"][..], &args].concat()));
        assert_eq!(
            graph_revision(&args),
            graph_revision(&[flags, &[bytecode]].concat())
        );
    }
    for value in ["checked", "ieee"] {
        rejected(
            run(&["--float-intermediates", value, bytecode]),
            "fixed in bytecode",
        );
    }
}

#[cfg(feature = "build")]
#[test]
fn build_uses_the_same_default_graph_and_bytecode_needs_no_source_flags() {
    let directory = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let source = directory.path().join("counter.mec");
    let bytecode = source.with_extension("mecb");
    let source_text = include_str!("../examples/draft16/counter.mec");
    std::fs::write(&source, source_text).unwrap();
    let source = source.to_str().unwrap();
    let bytecode = bytecode.to_str().unwrap();
    let build = |flag: &str, source: &str, bytecode: &str| {
        Command::new(env!("CARGO_BIN_EXE_mech"))
            .args(["--no-config", "build"])
            .args((!flag.is_empty()).then_some(flag))
            .args(["--emit", "bytecode", "-o", bytecode, source])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap()
    };
    for flag in ["--draft16-reference", "--draft16", "--legacy-types"] {
        assert!(!build(flag, source, bytecode).status.success());
        assert!(!std::path::Path::new(bytecode).exists());
    }
    success(build("", source, bytecode));
    let revision = graph_revision(&[source]);
    assert_eq!(revision, graph_revision(&[bytecode]));
    rejected(check(&[bytecode]), "expected Mech source");

    std::fs::write(
        source,
        "a<m_f64> := 0.5\nb<ft_f64> := 1\nx<cm_f64> := a + b",
    )
    .unwrap();
    let typed = directory.path().join("scaled.mecb");
    let typed = typed.to_str().unwrap();
    success(build("", source, typed));
    let rev = graph_revision(&[source]);
    assert_eq!(rev, graph_revision(&[typed]));
    for &backend in BACKENDS {
        for mode in [&[][..], &["--no-opt"][..]] {
            let args = |input| [mode, &["--runtime-info", "--backend", backend, input]].concat();
            let exec = run(&args(typed));
            if unavailable_optional_gpu(backend, &exec) {
                continue;
            }
            let decoded = success(exec);
            assert_eq!(decoded, success(run(&args(source))));
            assert_eq!(
                decoded,
                success(check(&[&["--run"][..], &args(source)].concat()))
            );
        }
    }
    let client = directory.path().join("client.mecb");
    let client = client.to_str().unwrap();
    success(build("", CLIENT, client));
    assert_eq!(client_revision(&[CLIENT]), client_revision(&[client]));
}

#[cfg(all(
    feature = "cranelift_build",
    any(target_os = "linux", target_os = "macos"),
    any(target_arch = "x86_64", target_arch = "aarch64"),
))]
#[test]
fn compact_scalar_units_execute_standalone_from_source_and_decoded_graph() {
    let dir = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let build = |args: &[&str]| {
        success(
            Command::new(env!("CARGO_BIN_EXE_mech"))
                .args(["--no-config", "build", "--offline"])
                .args(args)
                .current_dir(dir.path())
                .output()
                .unwrap(),
        )
    };
    let compile = |input: &str, out: &str| {
        build(&[
            "--backend",
            "compact",
            "--profile",
            "debug",
            "-o",
            out,
            input,
        ]);
    };
    std::fs::write(dir.path().join("inputs"), "").unwrap();
    // Make the bytecode and both executables independently of runtime inputs.
    // The bytecode build cannot consult source. Neither run can reopen a graph.
    let standalone = |label: &str, program: &str| {
        let source = format!("{label}.mec");
        let bytes = format!("{label}.mecb");
        std::fs::write(dir.path().join(&source), program).unwrap();
        build(&["--emit", "bytecode", "-o", &bytes, &source]);
        let from_source = format!("{label}-source");
        let from_bytes = format!("{label}-bytes");
        compile(&source, &from_source);
        std::fs::remove_file(dir.path().join(source)).unwrap();
        compile(&bytes, &from_bytes);
        std::fs::remove_file(dir.path().join(bytes)).unwrap();
        [from_source, from_bytes].map(|binary| {
            success(
                Command::new(dir.path().join(&binary))
                    .current_dir(dir.path())
                    .arg("inputs")
                    .output()
                    .unwrap(),
            )
        })
    };
    let speed = 0x4008624dd2f1a9fc;
    for (label, program, expected) in [
        (
            "speed",
            include_str!("../examples/draft16/speed.mec"),
            speed,
        ),
        (
            "journey",
            include_str!("../examples/draft16/journey.mec"),
            speed,
        ),
        (
            "named",
            "raw := | d<ft> t<s> | 100 10 |\ntrip<| d<m> t<s> |:1> := raw\nspeed<(m / s)_f64> := trip[1].d / trip[1].t",
            speed,
        ),
        (
            "second",
            "raw := | d<ft> t<s> | 100 8 | 200 10 |\ntrip<| d<m> t<s> |:2> := raw\nspeed<(m / s)_f64> := trip[2].d / trip[2].t",
            0x4018624dd2f1a9fc,
        ),
        ("stored", "x<ft> := 1.3\ny<m> := x", 0x3fd95bff04577d96),
    ] {
        for result in standalone(label, program) {
            assert_eq!(
                result.trim().parse::<f64>().unwrap().to_bits(),
                expected,
                "{label}"
            );
        }
    }

    // §12.3. Keep the shape explicit, and exercise a column rather than a
    // singleton so the packed add and all three result lanes are observable.
    for kind in ["f64", "m"] {
        let column = format!(
            "a<[{kind}]:3,1> := [1;2;3]\nb<[{kind}]:3,1> := [4;5;6]\nout<[{kind}]:3,1> := a + b\nout"
        );
        for result in standalone(kind, &column) {
            assert_eq!(result.trim(), "3 1 5 7 9", "{kind}");
        }
    }

    // The heap-free entry takes input and output in positions zero and one.
    // Also exercise the input pointer with a live scalar.
    std::fs::write(dir.path().join("live.mec"), "answer := value * 2.0").unwrap();
    compile("live.mec", "live");
    std::fs::remove_file(dir.path().join("live.mec")).unwrap();
    for (input, expected) in [("value 1.5", "3"), ("value -3.25", "-6.5")] {
        std::fs::write(dir.path().join("inputs"), input).unwrap();
        let result = success(
            Command::new(dir.path().join("live"))
                .current_dir(dir.path())
                .arg("inputs")
                .output()
                .unwrap(),
        );
        assert_eq!(result.trim(), expected);
    }
}
