//! Exercise the ordinary resolver, capability kernel, runtime and CLI.
//! Kernel-level comparison of raw floating bits lives in mech-gpu.
#![cfg(all(feature = "run", not(feature = "no_std")))]

use std::process::{Command, Output};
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
fn normal_run_resolves_relay_and_uses_runtime_authority() {
    assert_eq!(success(run(&[CLIENT])), "hello\naudit\nx\n");
    rejected(
        run(&["--deny-default-capabilities", CLIENT]),
        "AuthorizationDenied",
    );
    rejected(
        run(&["+> @out := cli/stdout\n@out/line <- \"hidden\"\nx := 1.0 / 0.0"]),
        "division by zero",
    );
    rejected(run(&["ab_cd := 3"]), "ab-cd");
    rejected(
        run(&[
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
fn routes_both_modes_to_requested_executors() {
    let source = "~a<m_f64> := 0.5\nb<ft_f64> := 1\ny<cm_f64> := a + b";
    let invalid = "<logger> := <@{:write(line<string>)}>\n<writer> := <(logger,string) => string>\n<limited> := <writes-at-most(writer,1)>\ntwice(@o<logger>, s<string>) => (y<string>) :=\n  @o/line <- s\n  @o/line <- s\n  y := s.\nf<limited> := twice";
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
            let output = run(&trial);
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
            assert_eq!(stats["backend"], backend);
            assert_eq!(stats["optimized"], optimized);
            assert_eq!(
                stats["dispatched_lanes"],
                usize::from(backend != "interpreter")
            );
            assert_eq!(stats["host_lanes"], usize::from(backend == "interpreter"));
            assert_eq!(stats["folded_initializers"], usize::from(optimized));
            assert_eq!(
                success(run(&[args.as_slice(), &[CLIENT]].concat())),
                "hello\naudit\nx\n"
            );
            rejected(run(&[args.as_slice(), &[invalid]].concat()), "limit");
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
    assert!(success(run(&["--deny-default-capabilities", &quiet])).is_empty());
    rejected(
        run(&["--deny-default-capabilities", source]),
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
            let output = success(run(&args));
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
