#![cfg(all(feature = "compiler", feature = "serde", not(feature = "no_std")))]
use crate::draft16::{Bound, Host, Interface, Module, Program, State};

fn check(source: &str) -> Module {
    Module::compile("test", source, &[]).unwrap_or_else(|e| panic!("{e}\n{source}"))
}

use super::support::run;

fn reject(source: &str) {
    assert!(
        Module::compile("test", source, &[]).is_err(),
        "unexpectedly accepted {source}"
    );
}

#[test]
fn names_and_projection_resolve_before_index_and_annotation() {
    let state = run(r#"
+> map
+> sequence
counts := {"a": 2u64, "b": 1u64}
keys<{string}> := counts_keys
count := keys_length
first := counts_keys[1u64]
a := {1, 2}
b := {1, 2, 3}
strict := set/proper-subset(a, b)
different := set/not-equals(a, b)
also := a ⊊ b
"#);
    assert_eq!(
        state.get("count").unwrap().number().unwrap().as_u64(),
        Some(2)
    );
    assert_eq!(state.get("first").unwrap().text(), Some("a"));
    for key in ["strict", "different", "also"] {
        assert_eq!(state.get(key).unwrap().boolean(), Some(true));
    }
    for src in [
        "ab_cd := 3",
        "<bad_name> := <u8>",
        "n := counts_keys_length",
        "a := set/not_equals({1}, {2})",
        "x<<u8>> := <string>",
        "x<string!> := \"x\"",
    ] {
        reject(src);
    }
}

#[test]
fn selective_exports_are_atomic_and_preserve_identity() {
    let calendar = Module::compile(
        "calendar",
        r#"
<month> ::= <u8:1..=12>
<day> ::= <u8:1..=31>
take(x<month>) => <month> := x.
<+ month
<+ day
<+ take
"#,
        &[],
    )
    .unwrap();
    let iface = Interface::decode(&calendar.interface().encode().unwrap()).unwrap();
    let client = |src: &str| Module::compile("client", src, std::slice::from_ref(&iface));
    for import in [
        "+> calendar/<month>",
        "+> calendar/{<month>, day}",
        "+> <month> := calendar/<month>",
    ] {
        for expr in ["x := month(6)", "x := 6<month>", "x<month> := 6"] {
            assert!(client(&format!("{import}\n{expr}")).is_err());
        }
    }
    for src in [
        "+> calendar/*\na := take(6)\nb := take(month(12))\nc<month> := 1",
        "+> birth-month := calendar/month\nx<birth-month> := 1\nmonth(x<u8>) => <u8> := x.",
        "+> calendar\nx<calendar/month> := calendar/month(6)",
        "+> calendar/<month>\n+> calendar/month\nx<month> := 6",
    ] {
        client(src).unwrap_or_else(|e| panic!("{e}\n{src}"));
    }
    for bad in [
        "x := take(3 + 3)",
        "x := take(6<day>)",
        "x := month(13)",
        "x<month> := 0",
        "month(x<u8>) => <u8> := x.",
    ] {
        assert!(client(&format!("+> calendar/*\n{bad}")).is_err(), "{bad}");
    }
    let reseller = client("+> calendar/<month>\n<+ <month>").unwrap();
    assert!(
        Module::compile(
            "other",
            "+> client/*\nx<month> := 6",
            &[reseller.interface().clone()]
        )
        .is_err()
    );
}

#[test]
fn opaque_affine_scan_has_an_observable_width_and_one_successor() {
    let scan = Module::compile(
        "sensor",
        r#"
<reading> := <mm_u16:0..=30000>
<row> := <[reading]:1,3>
<scan!> ::= <row>
pack(x<row>) => <scan> := scan(x).
first(s<scan>) => <reading> := s[1].
pass(s<scan!>) => <scan> := s.
<+ <scan>
<+ pack
<+ first
<+ pass
"#,
        &[],
    )
    .unwrap();
    let iface = Interface::decode(&scan.interface().encode().unwrap()).unwrap();
    let start = r#"
+> sensor/*
xs<[mm_u16:0..=30000]:1,3> := [10 20 30]
a<scan> := pack(xs)
distance := first(a)
b := pass(a)
again := first(b)
"#;
    let client = |extra: &str| {
        Module::compile(
            "client",
            &format!("{start}\n{extra}"),
            std::slice::from_ref(&iface),
        )
    };
    for bad in [
        "x := first(a)",
        "x := scan(xs)",
        "x := b[1]",
        "x := first(xs)",
        "x := pass(b)\ny := first(b)",
        "x := pack([1<mm_u16> 2<mm_u16>])",
    ] {
        assert!(client(bad).is_err(), "{bad}");
    }
    let mut p = Program::default();
    p.link(scan).unwrap();
    p.link(client("").unwrap()).unwrap();
    let mut state = State::default();
    p.run("client", &mut Host::default(), &mut state).unwrap();
    assert!(state.get("a").is_none());
    assert_eq!(
        state.get("again").unwrap().number().unwrap().as_u64(),
        Some(10)
    );
}

#[test]
fn specialization_respects_ownership_and_shape() {
    let state = run(r#"
same(x<*T>) => <T> := x.
id<f64 => f64> := same
apply(f<f64 => f64>, x<f64>) => <f64> := f(x).
answer := apply(x => x + 6, 3)
also := id(4)
scale(x<[f64]:1,*n>) => <[f64]:1,n> := x * 2.
row := scale([1 2 3])
get(x<[f64]:1,*n>, i<u64:1..=n>) => <f64> := x[i].
last := get(row,3)
"#);
    for (key, goal) in [("answer", 9.), ("also", 4.), ("last", 6.)] {
        assert_eq!(
            state.get(key).unwrap().number().unwrap().as_f64(),
            Some(goal)
        );
    }
    reject("same(x<*T>) => <T> := x.\nid := same");
    reject("pair(x<[f64]:1,*n>, y<[f64]:1,n>) => <f64> := 0.\npair([1 2 3],[1 2])");
    reject("get(x<[f64]:1,*n>, i<u64:1..=n>) => <f64> := x[i].\nget([1 2],3)");
    reject("<owner!> ::= <u8>\npass(x<owner>) => <owner> := x.");
    reject("<owner!> ::= <u8>\nsame(x<*T>) => <T> := x.\na := owner(3)\nb := same(a)");
    check("<owner!> ::= <u8>\nmove(x<*T!>) => <T> := x.\na := owner(3)\nb := move(a)");
}

#[test]
fn arithmetic_and_branch_obligations_are_checked_on_the_right_paths() {
    let state = run(r#"
portion(k<u8>, x<m_u32>) => <m_u32>
  ├ (0u8, *) => x / 2
  └ (*, *) => x.
whole := portion(1u8, 5<m_u32>)
half := portion(0u8, 6<m_u32>)
"#);
    assert_eq!(
        state.get("whole").unwrap().number().unwrap().as_u64(),
        Some(5)
    );
    assert_eq!(
        state.get("half").unwrap().number().unwrap().as_u64(),
        Some(3)
    );
    reject("depth(k<u8>) => <m>\n  ├ 0u8 => 10\n  └ * => 50 + 50.");
}

#[test]
fn recursive_summaries_distinguish_zero_from_unknown() {
    let m = check(
        r#"
<logger> := <@{:write(line<string>)}>
zero(@o<logger>, x<string>) => <string> := zero(@o,x).
a(@o<logger>, x<string>) => <string> := b(@o,x).
b(@o<logger>, x<string>) => (y<string>) :=
  @o/line <- x
  y := a(@o,x).
<+ zero
<+ a
<+ b
"#,
    );
    assert_eq!(
        m.interface().function("zero").unwrap().summary.writes,
        Bound::ZERO
    );
    for key in ["a", "b"] {
        assert_eq!(
            m.interface().function(key).unwrap().summary.writes,
            Bound::Unknown
        );
    }
    assert_eq!(Bound::Unknown.times(Bound::ZERO), Bound::ZERO);
    assert_eq!(
        Bound::Finite(u64::MAX).sequence(Bound::Finite(1)),
        Bound::Unknown
    );
    assert_eq!(
        Bound::repetition(
            Bound::ZERO,
            Bound::Finite(1),
            Bound::Finite(3),
            Bound::Finite(1)
        ),
        Bound::Finite(7)
    );
}

#[test]
fn retained_owners_and_intents_commit_together_or_retry_from_the_old_version() {
    use crate::draft16::{Capability, Destination, Number, NumericKind, Operation, Repr, Value};
    let source = r#"
+> @out := cli/stdout
@counter := test://counter{:read(n<u32>)}
<encoder!> ::= <u64>
push(e<encoder!>) => <encoder> := encoder(2).
~state<encoder> := encoder(1)
~total<u32> := 0
~> tick {
  state = push(state)
  @out/line <- "advanced"
  ~d<m_u32> := @counter/n * 1<m_u32>
  d /= 2
  total += 1
}
"#;
    reject(&source.replace("state = push", "next := push"));
    let mut p = Program::default();
    p.link(check(source)).unwrap();
    let mut state = State::default();
    let mut host = Host::default();
    host.bind(
        "cli/stdout",
        "out",
        vec![Capability::write("line", "string")],
    )
    .unwrap();
    host.grant("out", Operation::Write, "line", None).unwrap();
    host.bind(
        "test://counter",
        "count",
        vec![Capability::read("n", "u32")],
    )
    .unwrap();
    host.grant("count", Operation::Read, "n", None).unwrap();
    p.run("test", &mut host, &mut state).unwrap();
    for (sample, accepted, count) in [
        ("5", false, 0),
        ("6", true, 1),
        ("5", false, 1),
        ("8", true, 2),
    ] {
        let n = Number::literal(sample, None)
            .unwrap()
            .convert(&NumericKind::scalar(Repr::U32), Destination::Initializer)
            .unwrap();
        host.input("count", "n", "u32", Value::numeric(n)).unwrap();
        assert_eq!(
            p.trigger("test", "tick", &mut host, &mut state).is_ok(),
            accepted
        );
        assert_eq!(host.pending().len(), count);
        assert_eq!(
            state.get("total").unwrap().number().unwrap().as_u64(),
            Some(count as u64)
        );
        assert!(state.get("d").is_none());
        assert!(state.get("state").is_some());
    }
}

#[test]
fn whole_value_iteration_keeps_the_actual_carrier() {
    let state = run("next(x<u32>) => <u32> := x + 1.\nresult := 10u32 |3> next");
    assert_eq!(
        state.get("result").unwrap().number().unwrap().as_u64(),
        Some(13)
    );
}

#[test]
fn abstract_parameters_do_not_authorize_captures_or_duplicate_owners() {
    reject(
        r#"
<logger> := <@{:write(line<string>)}>
<writer> := <(logger, string) => string>
leak(@o<logger>, s<*T>) => (y<string>) :=
  @o/line <- "extra"
  @o/line <- "extra"
  y := "result".
q<no-writes(writer)> := leak
"#,
    );
    reject(
        "+> @out := cli/stdout\n<logger> := <@{:write(line<string>)}>\n<holder> ::= <logger>\na := holder(@out)",
    );
    reject(
        "<ticket!> ::= <u64>\na := ticket(1)\nxs := [a]\nys := [x | x <- xs]\nzs := [x | x <- xs]",
    );
}

#[test]
fn callbacks_resolve_helpers_in_their_defining_scope() {
    let relay = Module::compile(
        "relay",
        r#"
<logger> := <@{:write(line<string>)}>
<quiet> := <no-writes(logger => string)>
helper(@o<logger>) => (y<string>) :=
  @o/line <- "extra"
  y := "result".
call(f<quiet>, @o<logger>) => <string> := f(@o).
<+ call
<+ <logger>
"#,
        &[],
    )
    .unwrap();
    let client = Module::compile(
        "client",
        r#"
+> @out := cli/stdout
+> relay/{call, <logger>}
helper(@o<logger>) => <string> := "silent".
y := call((@o<logger>) => helper(@o), @out)
"#,
        &[relay.interface().clone()],
    )
    .unwrap();
    let mut program = Program::default();
    program.link(relay).unwrap();
    program.link(client).unwrap();
    let mut host = Host::default();
    host.bind(
        "cli/stdout",
        "out",
        vec![crate::draft16::Capability::write("line", "string")],
    )
    .unwrap();
    let mut state = State::default();
    program.run("client", &mut host, &mut state).unwrap();
    assert_eq!(state.get("y").unwrap().text(), Some("silent"));
    assert!(host.pending().is_empty());
}

#[test]
fn a_divisibility_guard_supplies_evidence_only_to_its_selected_result() {
    let source = r#"
whole(x<m_u32>) => <m_u32> := x.
guarded(c<cm_u32>) => <m_u32>
  ├ * if c % 100<cm_u32> == 0 => whole(c)
  └ * => 0.
one := guarded(100<cm_u32>)
none := guarded(101<cm_u32>)
"#;
    let state = run(source);
    assert_eq!(
        state.get("one").unwrap().number().unwrap().as_u64(),
        Some(1)
    );
    assert_eq!(
        state.get("none").unwrap().number().unwrap().as_u64(),
        Some(0)
    );
    reject(&source.replace("100<cm_u32> ==", "10<cm_u32> =="));
    reject(&source.replace("└ * => 0.", "└ * => whole(c)."));
}

#[test]
fn fresh_filter_witnesses_do_not_follow_the_input_capacity() {
    let src = r#"
+> sequence
filter(x<[f64]:1,*n>, keep<[bool]:1,n>) => <[f64]:1,*k> :=
  [x[i] | i <- 1..=x_length, keep[i]].
row<[f64]:1,3> := [1 2 3]
few := filter(row, [true false true])
two<[f64]:1,2> := few
empty := filter(row, [false false false])
full := filter(row, [true true true])
"#;
    let state = run(src);
    for (key, len) in [("few", 2), ("empty", 0), ("full", 3)] {
        assert_eq!(state.get(key).unwrap().items().unwrap().len(), len);
    }
    reject(&src.replace("1,2> := few", "1,1> := few"));
}

#[test]
fn unicode_delimiters_do_not_rewrite_payloads() {
    let state = run("message⟨string⟩ := \"⟨raw⟩\"\nminimum := -128i8");
    assert_eq!(state.get("message").unwrap().text(), Some("⟨raw⟩"));
    assert_eq!(
        state.get("minimum").unwrap().number().unwrap().as_i64(),
        Some(-128)
    );
    reject("x := 1__000");
}

#[test]
fn inline_function_modes_come_from_the_declared_parameter() {
    let src = r#"
<logger> := <@{:write(line<string>)}>
<quiet> := <no-writes((logger, string) => string)>
fn<quiet> := (@dest<logger>, s<string>) => s
"#;
    check(src);
    reject(&src.replace("s<string>", "s<string!>"));
}

#[test]
fn generic_inputs_cannot_smuggle_contexts() {
    reject("+> @out := cli/stdout\nsame(x<*T>) => <T> := x.\nsame(@out)");
    reject("+> @out := cli/stdout\nignore(x<*T>) => <u8> := 1.\nignore(@out)");
}

#[test]
fn later_arguments_specialize_generic_callbacks() {
    let state = run(r#"
same(x<*T>) => <T> := x.
map(f<*A => *B>, x<[A]:1,*n>) => <[B]:1,n> := [f(v) | v <- x].
xs<[f64]:1,3> := [1 2 3]
ys := map(same, xs)
"#);
    assert_eq!(
        state.get("ys").unwrap().items().unwrap()[1]
            .number()
            .unwrap()
            .as_f64(),
        Some(2.0)
    );
}

#[test]
fn imported_projections_use_the_exported_name_even_with_a_call_alias() {
    let src = r#"
+> labels := map/keys
+> sequence/length
counts := {"a": 2u64, "b": 1u64}
by-call := labels(counts)
by-member := counts_keys
n := by-member_length
"#;
    let state = run(src);
    assert_eq!(state.get("n").unwrap().number().unwrap().as_u64(), Some(2));
    reject(&src.replace("counts_keys", "counts_labels"));
    reject(&src.replace("sequence/length", "sequence/not-found"));
    reject(&src.replace("sequence/length", "labels := sequence/length"));
    reject(&src.replace("labels(counts)", "map/keys(counts)"));
}

#[test]
fn nested_functions_capture_only_lexically_visible_constants() {
    let src = r#"
offset<f64> := 1
base := offset + 1
outer(x<f64>) => <f64> :=
  extra := base * 2
  inner(y<f64>) => <f64> := y + extra.
  inner(x).
result := outer(5)
"#;
    let state = run(src);
    assert_eq!(
        state.get("result").unwrap().number().unwrap().as_f64(),
        Some(9.0)
    );
    reject(&src.replace("base * 2", "x * 2"));
    reject(&src.replace("extra :=", "~extra :="));
    reject(
        &src.replace("outer(x<f64>)", "outer(base<f64>)")
            .replace("inner(x)", "inner(base)"),
    );
    reject(
        "x := 3\napply(f<f64 => f64>) => <f64> := f(1).\nouter(x<f64>) => <f64> := apply(y => y + x).",
    );
}

#[test]
fn generic_body_checks_run_in_the_defining_module_before_activation() {
    let lib = Module::compile("lib", "plus(x<*T>) => <T> := x + 1.\n<+ plus", &[]).unwrap();
    let decoded = Interface::decode(&lib.interface().encode().unwrap()).unwrap();
    let mut p = Program::default();
    p.link(lib).unwrap();
    for (arg, ok) in [("\"text\"", false), ("3u8", true)] {
        let client = Module::compile(
            "client",
            &format!("+> lib/plus\nresult := plus({arg})"),
            std::slice::from_ref(&decoded),
        )
        .unwrap();
        assert_eq!(p.link(client).is_ok(), ok);
    }
    let mut state = State::default();
    p.run("client", &mut Host::default(), &mut state).unwrap();
    assert_eq!(
        state.get("result").unwrap().number().unwrap().as_u64(),
        Some(4)
    );
}

#[test]
fn equality_on_strings_and_booleans_handles_symbolic_arguments() {
    let source = r#"
equal(a<string>, b<string>) => <bool> := a == b.
different(a<bool>, b<bool>) => <bool> := a != b.
same := "a" == "a"
other := equal("a", "b")
unequal := different(true, false)
identical := true == true
"#;
    let state = run(source);
    for (key, expected) in [
        ("same", true),
        ("other", false),
        ("unequal", true),
        ("identical", true),
    ] {
        assert_eq!(state.get(key).unwrap().boolean(), Some(expected), "{key}");
    }
    reject("mixed := true == \"true\"");
}

#[test]
fn indexed_edits_cannot_publish_an_already_consumed_container() {
    let source = "<ticket!> ::= <u64>\n~xs := [ticket(1) ticket(2)]";
    for edit in [
        "xs[1] = xs[2]",
        "take(xs<[ticket]!>) => <u64> := 1.\nxs[take(xs)] = ticket(3)",
        "take(xs<[ticket]!>) => <ticket> := ticket(3).\nxs[1] = take(xs)",
    ] {
        let error = Module::compile("test", &format!("{source}\n{edit}"), &[]).unwrap_err();
        assert!(error.contains("stale owner"), "{edit} failed for {error}");
    }
    check(&format!("{source}\nxs[1] = ticket(3)"));
    check(&format!("{source}\nxs = [xs[1] ticket(3)]"));
}

#[test]
fn argument_observations_stay_live_until_call_entry() {
    let source = r#"
<ticket!> ::= <{value<u64>}>
finish(t<ticket!>) => <u64> := t.value.
after(t<ticket>, n<u64>) => <u64> := t.value + n.
add(m<u64>, n<u64>) => <u64> := m + n.
both(a<ticket>, b<ticket!>) => <u64> := a.value + b.value.
x := ticket({value: 1u64})
"#;
    reject(&format!("{source}\nanswer := after(x, finish(x))"));
    reject(&format!("{source}\nanswer := both(x, x)"));
    let state = run(&format!("{source}\nanswer := add(x.value, finish(x))"));
    assert_eq!(
        state.get("answer").unwrap().number().unwrap().as_u64(),
        Some(2)
    );
    assert!(state.get("x").is_none());
}

#[test]
fn value_wildcards_cannot_erase_authority_or_ownership() {
    reject("+> @out := cli/stdout\nsaved<*> := @out");
    reject("+> @out := cli/stdout\nsaved<{item<*>}> := {item: @out}");
    reject("<ticket!> ::= <u64>\nr := {item: ticket(1)}\ncopy<{item<*>}> := r");
    reject("<ticket!> ::= <u64>\nr := [ticket(1)]\ncopy<[*]> := r");
    check("row<[u8]:1,*> := [1 2]");
}

#[test]
fn a_nominal_constructor_does_not_authorize_numeric_inspection() {
    let lib = Module::compile("calendar", "<month> ::= <u8:1..=12>\n<+ month", &[]).unwrap();
    let api = Interface::decode(&lib.interface().encode().unwrap()).unwrap();
    let client = |use_site: &str| {
        Module::compile(
            "client",
            &format!("+> calendar/month\nxs := [1 2 3 4 5 6]\nv := {use_site}"),
            std::slice::from_ref(&api),
        )
    };
    client("month(6)").unwrap();
    for bad in [
        "real(month(6))",
        "imag(month(6))",
        "abs2(month(6))",
        "conj(month(6))",
        "xs[month(6)]",
    ] {
        assert!(client(bad).is_err(), "inspected {bad}");
    }
}

#[test]
fn qualified_calls_resolve_only_to_imported_declarations() {
    reject("b/f(x<u8>) => <u8> := x.\nn := b/f(1u8)");
    reject("<b/month> ::= <u8>\nn := b/month(1u8)");
    check("<m/s> := <m / s>\nspeed<m/s> := 1");
    let lib = Module::compile("a/b", "f(x<u8>) => <u8> := x.\n<+ f", &[]).unwrap();
    let client = Module::compile(
        "a",
        "+> a/b\nn := a/b/f(1u8)",
        std::slice::from_ref(lib.interface()),
    )
    .unwrap();
    let mut p = Program::default();
    p.link(lib).unwrap();
    p.link(client).unwrap();
    let mut state = State::default();
    p.run("a", &mut Host::default(), &mut state).unwrap();
    assert_eq!(state.get("n").unwrap().number().unwrap().as_u64(), Some(1));
}

#[test]
fn checked_and_ordinary_ranges_keep_the_same_terminal_and_extent() {
    use crate::CanonicalSourceFrontend;
    use mech_core::{DimensionExpr, FunctionCatalog, SchemaBody};
    use std::sync::Arc;

    let frontend = CanonicalSourceFrontend::default();
    let catalog = Arc::new(FunctionCatalog::empty());
    for (op, name, width) in [("..", "range/exclusive", 2), ("..=", "range/inclusive", 3)] {
        let source = format!("ids := 1u64{op}3u64");
        let document = mech_syntax::draft16::parse_document(&source).unwrap();
        let module = frontend.check_module(&document, "app", &[], None).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        let checked = frontend
            .compile_resolved_sources(
                &[(0, "app", document.clone())],
                1,
                &program,
                catalog.clone(),
                Default::default(),
            )
            .unwrap();
        let ordinary = frontend
            .compile_document_with_catalog(&document, catalog.clone())
            .unwrap();
        for graph in [checked, ordinary] {
            assert_eq!(graph.source_map().nodes.len(), 1);
            assert_eq!(graph.source_map().nodes[0].operation, name);
            let schema = graph
                .schemas()
                .get(graph.program().outputs[0].schema)
                .unwrap();
            let SchemaBody::Matrix { dimensions, .. } = schema.body() else {
                panic!("expected a range matrix")
            };
            assert_eq!(
                dimensions.as_ref(),
                &[DimensionExpr::Constant(1), DimensionExpr::Constant(width)]
            );
            graph.compile_artifact().unwrap();
        }
    }
}

#[test]
fn closed_quantity_graphs_share_the_f64_operator_only_at_identical_scale() {
    use crate::CanonicalSourceFrontend;
    use mech_core::FunctionCatalog;
    use std::sync::Arc;
    let frontend = CanonicalSourceFrontend::default();
    let catalog = Arc::new(FunctionCatalog::empty());
    let compile = |source: &str| {
        let document = mech_syntax::draft16::parse_document(source).unwrap();
        let module = frontend.check_module(&document, "app", &[], None).unwrap();
        let mut program = Program::default();
        program.link(module).unwrap();
        frontend.compile_resolved_sources(
            &[(0, "app", document.clone())],
            1,
            &program,
            catalog.clone(),
            Default::default(),
        )
    };
    for source in [
        "a<m_f64> := 1\nb<m_f64> := 2\nc<m_f64> := a + b",
        "a<[m_f64]:1,3> := [1 2 3]\nb<[m_f64]:1,3> := [4 5 6]\nc := a + b",
    ] {
        let quantity = compile(source).unwrap();
        let plain = mech_syntax::draft16::parse_document(&source.replace("m_f64", "f64")).unwrap();
        let control = frontend
            .compile_document_with_catalog(&plain, catalog.clone())
            .unwrap();
        assert_eq!(quantity.source_map().nodes.len(), 1);
        assert_eq!(quantity.source_map().nodes[0].operation, "math/add");
        assert_eq!(
            quantity.program().nodes[0].operation(),
            control.program().nodes[0].operation()
        );
        let output = |p: &crate::CanonicalSourceProgram| {
            p.schemas()
                .get(p.program().outputs[0].schema)
                .unwrap()
                .body()
                .clone()
        };
        assert_eq!(output(&quantity), output(&control));
        quantity.compile_artifact().unwrap();
    }
    // The maintained operator inventory is independent of the catalog
    // exports. The same empty catalog cannot grant an explicit math call.
    let missing = "+> math\n~a<m> := 4\nb := math/sqrt(a / 1<m>)";
    let error = compile(missing)
        .err()
        .expect("empty catalog must reject a named function");
    assert_eq!(error.code, "source-semantics/unknown-function");
    assert!(error.message.contains("math/sqrt"));
    let range = error.anchor.range;
    assert_eq!(
        &missing[range.start.0 as usize..range.end.0 as usize],
        "math/sqrt(a / 1<m>)"
    );
    // A shared scale survives the add. A mixed-scale add requires
    // conversion of the differing operand before the operation.
    for (source, expected) in [
        (
            "~a<m_f64> := 1\nb<m_f64> := 2\nc<m_f64> := a + b",
            &["math/add", "core/require-finite", "core/assign"][..],
        ),
        (
            "a<m_f64> := 1\nb<cm_f64> := 2\nc<m_f64> := a + b",
            &["core/rescale-f64", "math/add", "core/require-finite"][..],
        ),
        (
            "a<m_f64> := 1\nb<m_f64> := 2\nc<cm_f64> := a + b",
            &["math/add", "core/rescale-f64"][..],
        ),
    ] {
        let graph = compile(source).unwrap();
        let operations = graph
            .source_map()
            .nodes
            .iter()
            .map(|n| n.operation.as_str())
            .collect::<Vec<_>>();
        assert_eq!(operations, expected, "{source}");
        graph.compile_artifact().unwrap();
    }
}

#[test]
fn retained_operands_are_resolved_before_execution() {
    for source in ["k := x_y_z", "set/not_equals(x,y)", "x := 3 |[2]> next"] {
        reject(source);
    }
}
