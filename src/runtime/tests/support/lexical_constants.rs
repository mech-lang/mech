//! A constant binds in the scope where a function is declared.
use super::*;

#[test]
fn nested_constants_keep_their_lexical_binding() {
    cpu(nested_constants)
}

pub fn nested_constants(ex: &GraphNumericBackend, opt: Optimizations) {
    let bind = r#"apply(f<f64 => f64>, y<f64>) => <f64> := f(y).
twice(x<f64>) => <f64> :=
  step := 4.0
  apply(y => apply(z => z + step, y), x).
step := 11.0
out := twice(3)
out"#;
    for prefix in ["", "distance<m> := 1\n"] {
        let src = format!("{prefix}{bind}");
        on_routes(ex, opt, &src, |rt| assert_eq!(output(rt), bits(7.)));
    }
}

#[test]
fn nested_string_captures_shadow_module_constants() {
    cpu(nested_text)
}

pub fn nested_text(ex: &GraphNumericBackend, opt: Optimizations) {
    let src = r#"apply(f<string => string>, y<string>) => <string> := f(y).
label(x<string>) => <string> :=
  banner := "local"
  apply(y => apply(z => banner, y), x).
banner := "module"
out := label("input")
out"#;
    on_routes(ex, opt, src, |rt| {
        assert_eq!(output(rt), Data::String("local".into()))
    });
}

#[test]
fn nested_predicates_shadow_module_constants() {
    cpu(|ex, opt| {
        let src = r#"apply(f<bool => bool>, y<bool>) => <bool> := f(y).
probe(x<bool>) => <bool> :=
  flag := false
  apply(y => apply(z => flag, y), x).
flag := true
out := probe(true)
out"#;
        on_routes(ex, opt, src, |rt| assert_eq!(output(rt), Data::Bool(false)));
    })
}

#[test]
fn nested_captures_keep_composite_constants() {
    cpu(|ex, opt| {
        let src = r#"apply(f<f64 => f64>, y<f64>) => <f64> := f(y).
probe(x<f64>) => <f64> :=
  row := [1 2]
  apply(y => apply(z => z + row[2], y), x).
out := probe(7)
out"#;
        on_routes(ex, opt, src, |rt| assert_eq!(output(rt), bits(9.)));
    })
}

#[test]
fn nested_functions_cannot_capture_parameters_or_state() {
    cpu(|_, opt| {
        let base = r#"apply(f<f64 => f64>, y<f64>) => <f64> := f(y).
probe(x<f64>) => <f64> := apply(y => apply(z => z + x, y), x).
out := probe(7)"#;
        rejects(opt, base, "cannot capture x");
        let src = format!(
            "~sample<f64> := 11\n{}",
            base.replace("z + x", "z + sample")
        );
        rejects(
            opt,
            &src,
            "unknown name sample. Pass live values and contexts explicitly",
        );
    })
}

#[test]
fn named_local_uses_checked_captures() {
    cpu(named_capture)
}

pub fn named_capture(ex: &GraphNumericBackend, opt: Optimizations) {
    let src = r#"offset<m> := 1
base := offset + 1<m>
outer(x<m>) => <m> :=
  extra := base * 2
  inner(y<m>) => <m> := y + extra.
  inner(x).
result := outer(5<m>)
result"#;
    on_routes(ex, opt, src, |rt| assert_eq!(output(rt), bits(9.)));
    rejects(
        opt,
        &src.replace("base * 2", "x * 2"),
        "cannot capture extra",
    );
    rejects(
        opt,
        &src.replace("extra :=", "~extra :="),
        "cannot capture extra",
    );
}

#[test]
fn nested_function_bindings_are_values_in_their_declaring_scope() {
    cpu(|ex, opt| {
        let src = r#"apply(f<m => m>, v<m>) => <m> := f(v).
outer(x<m>) => <m> :=
  scale := 2
  double<m => m> := y => y * scale
  apply(double, x).
outer(4<m>)"#;
        on_routes(ex, opt, src, |rt| assert_eq!(output(rt), bits(8.)));
    })
}

#[test]
fn nested_read_rejects_an_immutable_sample() {
    cpu(|_, opt| {
        let source = r#"@args := sensor://station/sample{:read(line<string>)}
apply(f<string => string>, v<string>) => <string> := f(v).
sample := @args/line
out := apply(x => apply(y => sample, x), "hi")"#;
        rejects(opt, source, "cannot capture sample");
    })
}

#[test]
fn nested_read_rejects_an_activation_value() {
    cpu(|_, opt| {
        let source = r#"apply(f<m => m>, v<m>) => <m> := f(v).
~state<m> := 1
~> tick {
  sample := state + 1<m>
  state = apply(x => apply(y => sample, x), state)
}
state"#;
        rejects(opt, source, "cannot capture sample");
    })
}

#[test]
fn nested_read_rejects_an_owner() {
    cpu(|_, opt| {
        let source = r#"<ticket!> ::= <{value<u64>}>
t := ticket({value: 1u64})
apply(f<u64 => u64>, v<u64>) => <u64> := f(v).
out := apply(x => apply(y => t.value, x), 2u64)"#;
        rejects(opt, source, "cannot capture t");
    })
}

#[test]
fn nested_read_rejects_a_context() {
    cpu(|_, opt| {
        let source = r#"@args := sensor://station/sample{:read(line<string>)}
apply(f<string => string>, v<string>) => <string> := f(v).
out := apply(x => apply(y => @args/line, x), "hi")"#;
        rejects(opt, source, "Pass live values and contexts explicitly");
    })
}

#[test]
fn named_function_reads_a_closed_row_from_its_defining_module() {
    cpu(imported_capture)
}

pub fn imported_capture(ex: &GraphNumericBackend, opt: Optimizations) {
    let lib = r#"row<[m]:1,2> := [2 3]
twice(x<m>) => <m> := x + row[1] + row[2].
<+ twice"#;
    let main = r#"+> steps/{twice}
row<[m]:1,2> := [11 12]
twice(4<m>)"#;
    on_modules(ex, opt, main, Default::default(), &[("steps", lib)], |rt| {
        assert_eq!(output(rt), bits(9.));
        assert_float_dispatch(ex);
    });
}

#[test]
fn a_later_local_cannot_hide_the_input_of_its_own_initializer() {
    cpu(|ex, opt| {
        let code = r#"base<m> := 7
offset(x<m>) => <m> :=
  base := base + x
  base.
offset(2<m>)"#;
        on_routes(ex, opt, code, |rt| assert_eq!(output(rt), bits(9.)));
    })
}

#[test]
fn declaring_a_local_does_not_invalidate_a_capture_already_formed() {
    cpu(|ex, opt| {
        let code = r#"outer(x<m>) => <m> :=
  step<m> := 2
  inner(y<m>) => <m> :=
    answer := y + step
    step<m> := 5
    answer + step.
  inner(x).
outer(2<m>)"#;
        on_routes(ex, opt, code, |rt| assert_eq!(output(rt), bits(9.)));
    })
}
