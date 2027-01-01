//! Exercise reference identity, capacity and failure through the native emitter.
#![cfg(feature = "sequence-cli")]
use mech_gpu::control::JitProgram;

fn compile(definitions: &str, body: &str) -> JitProgram {
    let source = format!(
        r#"{definitions}
Check(n<u64>) = (result<u64>) :=
{body}.
size := io/argument-u64(1)
result := memory/with-arena(size, <node>, Check, 0)
io/print("{{}}\n", result)
"#
    );
    JitProgram::compile(&source, true).unwrap()
}

#[test]
fn grouped_records_follow_existing_allocations_and_preserve_values() {
    let program = compile(
        r#"<node> := <{value<u64>, next<ref>}>
Last() => <ref> := memory/allocate({value: 11, next: memory/null()})
First() => <ref> := memory/allocate({value: 17, next: Last()})"#,
        r#"  before := Last()
  a := First()
  node-a := memory/read(a, <node>)
  tail := memory/read(node-a.next, <node>)
  prior := memory/read(before, <node>)
  result := number/bounded(prior.value + node-a.value + tail.value, 39, 39)"#,
    );
    program.run(&[3]).unwrap();
    assert!(program.run(&[2]).unwrap_err().contains("error 9"));
    program.run(&[4]).unwrap();
}

#[test]
fn distinct_child_calls_consume_distinct_slots() {
    let program = compile(
        r#"<node> := <{left<ref>, right<ref>}>
End() => <ref> := memory/allocate({left: memory/null(), right: memory/null()})
Branch() => <ref> := memory/allocate({left: End(), right: End()})
Root() => <ref> := memory/allocate({left: Branch(), right: Branch()})"#,
        r#"  r := Root()
  node-r := memory/read(r, <node>)
  l := memory/read(node-r.left, <node>)
  p := memory/read(node-r.right, <node>)
  result := number/bounded((l.left == p.left ? | true => 0 | false => 1), 1, 1)"#,
    );
    program.run(&[7]).unwrap();
    assert!(program.run(&[6]).unwrap_err().contains("error 9"));
}

#[test]
fn a_shared_binding_is_only_allocated_once() {
    let program = compile(
        r#"<node> := <{left<ref>, right<ref>}>
End() => <ref> := memory/allocate({left: memory/null(), right: memory/null()})
Fork() = (out<ref>) :=
  shared := End()
  out := memory/allocate({left: shared, right: shared})."#,
        r#"  r := Fork()
  node-r := memory/read(r, <node>)
  result := number/bounded((node-r.left == node-r.right ? | true => 1 | false => 0), 1, 1)"#,
    );
    program.run(&[2]).unwrap();
    assert!(program.run(&[1]).unwrap_err().contains("error 9"));
}

#[test]
fn extra_allocations_cannot_be_elided_by_the_planner() {
    let program = compile(
        r#"<node> := <{value<u64>, next<ref>}>
End() => <ref> := memory/allocate({value: 13, next: memory/null()})
Make() = (out<ref>) :=
  spare := memory/allocate({value: 1, next: memory/null()})
  out := memory/allocate({value: 7, next: End()})."#,
        r#"  r := Make()
  first := memory/read(r, <node>)
  last := memory/read(first.next, <node>)
  result := number/bounded(first.value + last.value, 20, 20)"#,
    );
    program.run(&[3]).unwrap();
    assert!(program.run(&[2]).unwrap_err().contains("error 9"));
}

#[test]
fn bounded_reference_records_round_odd_rows_up_and_restore_frames() {
    let source = r#"<triple> := <{a<ref>, b<ref>, c<ref>}>
Limit(n<u64>) => <u64> := number/bounded(n, 1, 4294967295)
Empty() => <ref> := memory/allocate({a: memory/null(), b: memory/null(), c: memory/null()})
Parent() => <ref> := memory/allocate({a: Empty(), b: Empty(), c: Empty()})
Read(n<u64>) = (result<u64>) :=
  p := Parent()
  q := memory/allocate({a: memory/null(), b: memory/null(), c: p})
  top := memory/read(q, <triple>)
  middle := memory/read(top.c, <triple>)
  leaf := memory/read(middle.c, <triple>)
  result := number/bounded((leaf.c == memory/null() ? | true => 1 | false => 0), 1, 1).
Twice(n<u64>) => <u64> := memory/with-frame(Read, n) + memory/with-frame(Read, n)
size := io/argument-u64(1)
total := memory/with-arena(Limit(size), <triple>, Twice, 0)
io/print("{}\n", total)
"#;
    let program = JitProgram::compile(source, true).unwrap();
    program.run(&[5]).unwrap();
    assert!(program.run(&[4]).unwrap_err().contains("error 9"));
    assert!(program.run(&[u64::from(u32::MAX) + 1]).is_err());
}

#[test]
fn compact_batches_rebase_after_a_scalar_row_and_keep_null_invalid() {
    let source = r#"<row> := <{next<ref>, other<ref>}>
Empty() => <ref> := memory/allocate({next: memory/null(), other: memory/null()})
Pair() => <ref> := memory/allocate({next: Empty(), other: Empty()})
Read(n<u64>) = (result<u64>) :=
  prior := Empty()
  r := Pair()
  pair := memory/read(r, <row>)
  child := memory/read(pair.next, <row>)
  h := (n ? | 0 => child.next | * => pair.other)
  last := memory/read(h, <row>)
  a := (pair.next == prior ? | true => 0 | false => 1)
  b := (pair.next == pair.other ? | true => 0 | false => 1)
  c := (last.other ? | memory/null() => 7 | * => 11)
  result := number/bounded((1 + a) + (2 + b) + c, 12, 12).
size := number/bounded(io/argument-u64(1), 1, 4294967295)
total := memory/with-arena(size, <row>, Read, io/argument-u64(2))
io/print("{}\n", total)
"#;
    for simd in [false, true] {
        let program = JitProgram::compile(source, simd).unwrap();
        program.run(&[4, 1]).unwrap();
        assert!(program.run(&[3, 1]).unwrap_err().contains("error 9"));
        assert!(program.run(&[4, 0]).unwrap_err().contains("error 9"));
        program.run(&[4, 2]).unwrap();
    }
}

#[test]
fn folding_unsigned_literals_preserves_intermediate_overflow_and_high_bits() {
    let source = r#"Check(x<u64>, y<u64>) = (result<u64>) :=
  a := (x ? | 0 => 0 | * => 1)
  b := (x ? | 0 => 5 | * => 4)
  c := number/bounded(a, 1, 1)
  result := (c + 3) + (b + 7) + y.
total := Check(io/argument-u64(1), io/argument-u64(2))
io/print("{}\n", total)
"#;
    for simd in [false, true] {
        let program = JitProgram::compile(source, simd).unwrap();
        program.run(&[1 << 32, u64::MAX - 15]).unwrap();
        assert!(program.run(&[0, 0]).is_err());
        assert!(program.run(&[1, u64::MAX - 14]).is_err());
    }
}
