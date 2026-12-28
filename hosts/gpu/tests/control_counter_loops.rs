//! Bounded counter loops must agree with the independent resident executor.
#![cfg(feature = "sequence-cli")]

use mech_engine::native_sequence::control::compile;
use mech_gpu::control::{JitProgram, ResidentProgram};

fn compare(source: &str, cases: &[(&[u64], bool)]) {
    let program = compile(source, mech_stdlib::native_control_catalog()).unwrap();
    let reference = ResidentProgram::lower(&program).unwrap();
    let scalar = JitProgram::from_program(program.clone(), false).unwrap();
    let vector = JitProgram::from_program(program, true).unwrap();
    for &(args, ok) in cases {
        assert_eq!(reference.run(args).is_ok(), ok, "resident {args:?}");
        assert_eq!(scalar.run(args).is_ok(), ok, "scalar {args:?}");
        assert_eq!(vector.run(args).is_ok(), ok, "SIMD {args:?}");
    }
}

#[test]
fn independent_counts_are_reconstructed_at_exit_and_checked_continuation() {
    let source = r#"More(x<u64>, y<u64>, n<u64>, a<u64>, b<u64>) => <bool> := a < n
Step(x<u64>, y<u64>, n<u64>, a<u64>, b<u64>) = (u<u64>, v<u64>, size<u64>, c<u64>, d<u64>) :=
  u := x
  v := number/mod(y + 1, 2)
  size := n
  c := a + control/select(x != 0, 1, 0)
  d := control/select(0 != y, 1, 0) + b.
limit := io/argument-u64(1)
(x, y, n, a, b) := control/while((127, 0, limit, 0, 0), More, Step)
value := number/bounded(a, limit, limit) + number/bounded(b, limit / 2, limit / 2)
io/write(text/format("{}", value + number/bounded(y, number/mod(limit,2), number/mod(limit,2))))
"#;
    compare(
        source,
        &[
            (&[0], true),
            (&[1], true),
            (&[254], true),
            (&[255], true),
            (&[256], true),
            (&[769], true),
        ],
    );
}

#[test]
fn disjunction_and_counter_guards_keep_overflow_and_zero_trip_semantics() {
    let source = r#"More(x<u64>, y<u64>, a<u64>, b<u64>, v<u64>) => <bool> := x != 0 || y != 0
Step(x<u64>, y<u64>, a<u64>, b<u64>, v<u64>) = (u<u64>, w<u64>, c<u64>, d<u64>, next<u64>) :=
  u := control/select(a < 300, x, 0)
  w := 0
  c := a + control/select(x != 0, 1, 0)
  d := b + control/select(y != 0, 1, 0)
  next := v + 1.
start := number/bounded(io/argument-u64(1), 0, 127)
(x,y,a,b,v) := control/while((start, start, 0, 0, io/argument-u64(2)), More, Step)
expected := control/select(start == 0, 0, 301)
once := control/select(start == 0, 0, 1)
io/write(text/format("{}",number/bounded(a,expected,expected) + number/bounded(b,once,once)))
"#;
    compare(
        source,
        &[
            (&[0, u64::MAX], true),
            (&[1, 0], true),
            (&[127, u64::MAX - 301], true),
            (&[1, u64::MAX - 300], false),
            (&[1, u64::MAX - 255], false),
            (&[1, u64::MAX], false),
        ],
    );
}

#[test]
fn prefixes_use_the_proven_lane_and_preserve_length_errors() {
    let source = r#"p := sequence/iota-bytes(9)
t := sequence/set(p, 4, io/argument-u64(1))
q := sequence/reverse-prefix(p, sequence/get(t,4) + 1)
r := sequence/rotate-prefix(q, 5, 12)
s := sequence/reverse-prefix(r, 0)
want := io/argument-u64(1)
head := number/bounded(sequence/get(q,1), want, want)
io/write(text/format("{}",head + number/bounded(sequence/get(s,4),want,want)))
"#;
    compare(
        source,
        &[
            (&[0], true),
            (&[3], true),
            (&[8], true),
            (&[9], false),
            (&[255], false),
            (&[256], false),
        ],
    );
}

#[test]
fn a_changed_projection_or_wide_input_cannot_use_an_old_lane() {
    let source = r#"More(p<[u8]:8,1>, x<u64>, n<u64>, a<u64>, b<u64>) => <bool> := a < 2
Step(p<[u8]:8,1>, x<u64>, n<u64>, a<u64>, b<u64>) = (q<[u8]:8,1>, y<u64>, same<u64>, c<u64>, d<u64>) :=
  q := sequence/reverse-prefix(p, x + 1)
  y := sequence/get(q,2)
  same := n
  c := a + control/select(n != 0, 1, 0)
  d := b + control/select(x != 0, 1, 0).
p := sequence/rotate-prefix(sequence/iota-bytes(8), 8, 3)
(q,x,n,a,b) := control/while((p,sequence/get(p,1),io/argument-u64(1),0,0),More,Step)
io/write(text/format("{}",number/bounded(sequence/get(q,1),0,0)+number/bounded(b,2,2)))
"#;
    compare(source, &[(&[1], true), (&[128], true), (&[u64::MAX], true)]);
}
