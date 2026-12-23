//! Check ordered streaming through actual native callbacks in a child process.
#![cfg(feature = "sequence-cli")]
use mech_gpu::control::JitProgram;
use std::process::Command;

const BLOCK: u64 = 4097;
// Width, separator, count and optional one-based failure position. With three
// workers the late failures occur after at least one successful output batch.
const CASES: &[(u64, &str, u64, Option<u64>)] = &[
    (41, "\n", 278631, None),
    (41, "\n", 146123, Some(90131 - 7)),
    (0, "unused", 140000, None),
    (1, "::", 143251, None),
    (17, "", 139321, None),
    (17123, "<->", 17123 * 12, None),
    (97, "\r\n", 240000, Some(24 * BLOCK + 1)),
    (37, "END", 240000, Some(35 * BLOCK + 73)),
];

#[test]
fn ordered_blocks_keep_bytes_state_and_error_prefix() {
    if let Ok(index) = std::env::var("MECH_TEST_SCAN_CHILD") {
        let (width, separator, n, failure) = CASES[index.parse::<usize>().unwrap()];
        let (update, byte) = if let Some(at) = failure {
            (
                "number/mod(x + 1, 300007)",
                format!("control/select(s == {}, 256, 65)", 7 + at),
            )
        } else {
            (
                "number/mod(x * 23 + 7, 257)",
                "65 + number/mod(s, 24)".into(),
            )
        };
        let source = format!(
            r#"Next(x<u64>) = (s<u64>, y<u64>) :=
  s := {update}
  y := {byte}.
n := io/argument-u64(1)
io/write("BEGIN\n")
last := io/write-scan(n, 7, Next, {width}, {separator:?}, {BLOCK})
io/write(text/format("last={{}}\n", last))
"#
        );
        let program = JitProgram::compile(&source, true).unwrap();
        assert_eq!(program.run(&[n]).is_err(), failure.is_some());
        println!("END");
        return;
    }
    for (index, &(width, separator, count, failure)) in CASES.iter().enumerate() {
        let mut expected = Vec::new();
        let mut s = 7;
        // A failed callback publishes no part of its block.
        let n = failure.map_or(count, |at| (at - 1) / BLOCK * BLOCK);
        for i in 0..n {
            s = (s * 23 + 7) % 257;
            expected.push(if failure.is_none() {
                65 + (s % 24) as u8
            } else {
                65
            });
            if width != 0 && (i + 1) % width == 0 {
                expected.extend_from_slice(separator.as_bytes());
            }
        }
        if failure.is_none() {
            if width != 0 && n % width != 0 {
                expected.extend_from_slice(separator.as_bytes());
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
                .env("MECH_TEST_SCAN_CHILD", index.to_string())
                .env("MECH_CONTROL_SCAN_PIPELINE", policy)
                .env("MECH_CONTROL_SCAN_BLOCKS", "1")
                .env("RAYON_NUM_THREADS", "3")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "case {index}, policy {policy}: {}",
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
            assert_eq!(got.len(), expected.len(), "{index} {policy}");
            assert!(got.as_bytes() == expected, "{index} {policy}");
        }
    }
}
