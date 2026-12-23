//! Check ordered streaming through actual native callbacks in a child process.
#![cfg(feature = "sequence-cli")]
use mech_gpu::control::JitProgram;
use std::process::Command;

#[test]
fn ordered_blocks_keep_bytes_state_and_error_prefix() {
    if let Ok(mode) = std::env::var("MECH_TEST_SCAN_CHILD") {
        let (update, byte, n) = match mode.as_str() {
            "tail" => (
                "number/mod(x * 23 + 7, 257)",
                "65 + number/mod(s, 24)",
                278631,
            ),
            "error" => (
                "number/mod(x + 1, 100003)",
                "control/select(s == 90131, 256, 65)",
                146123,
            ),
            _ => panic!("unknown child case"),
        };
        let source = format!(
            r#"Next(x<u64>) = (s<u64>, y<u64>) :=
  s := {update}
  y := {byte}.
n := io/argument-u64(1)
io/write("BEGIN\n")
last := io/write-scan(n, 7, Next, 41, "\n", 4097)
io/write(text/format("last={{}}\n", last))
"#
        );
        let program = JitProgram::compile(&source, true).unwrap();
        assert_eq!(program.run(&[n]).is_err(), mode == "error");
        println!("END");
        return;
    }
    for mode in ["tail", "error"] {
        let mut expected = Vec::new();
        let mut s = 7;
        // A failed callback publishes no part of its block.
        let n = if mode == "tail" {
            278631
        } else {
            (90131 - 7 - 1) / 4097 * 4097
        };
        for i in 0..n {
            s = (s * 23 + 7) % 257;
            expected.push(if mode == "tail" {
                65 + (s % 24) as u8
            } else {
                65
            });
            if (i + 1) % 41 == 0 {
                expected.push(b'\n');
            }
        }
        if mode == "tail" {
            if n % 41 != 0 {
                expected.push(b'\n');
            }
            expected.extend(format!("last={s}\n").bytes());
        }
        for policy in ["auto", "0"] {
            let output = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "ordered_blocks_keep_bytes_state_and_error_prefix",
                    "--nocapture",
                ])
                .env("MECH_TEST_SCAN_CHILD", mode)
                .env("MECH_CONTROL_SCAN_PIPELINE", policy)
                .env("MECH_CONTROL_SCAN_BLOCKS", "1")
                .env("RAYON_NUM_THREADS", "3")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            let stdout = String::from_utf8(output.stdout).unwrap();
            let got = stdout
                .split_once("BEGIN\n")
                .unwrap()
                .1
                .rsplit_once("END\n")
                .unwrap()
                .0;
            assert_eq!(got.len(), expected.len(), "{mode} {policy}");
            assert!(got.as_bytes() == expected, "{mode} {policy}");
        }
    }
}
