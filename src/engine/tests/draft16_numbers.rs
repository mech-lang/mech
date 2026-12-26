//! Source conformance for number resolution, quantities and checked stores.
#![cfg(all(feature = "compiler", feature = "serde", not(feature = "no_std")))]

use mech_engine::draft16::{Host, Interface, Module, Number, Program, Repr, State, Unit};

fn run(source: &str) -> State {
    let module = Module::compile("main", source, &[]).unwrap_or_else(|e| panic!("{e}\n{source}"));
    let mut program = Program::default();
    program.link(module).unwrap();
    let mut state = State::default();
    program
        .run("main", &mut Host::default(), &mut state)
        .unwrap_or_else(|e| panic!("{e}\n{source}"));
    state
}

fn reject(source: &str) {
    assert!(
        Module::compile("main", source, &[]).is_err(),
        "accepted:\n{source}"
    );
}

fn n<'a>(state: &'a State, key: &str) -> &'a Number {
    state
        .get(key)
        .and_then(|v| v.number())
        .unwrap_or_else(|| panic!("missing number {key} in {state:?}"))
}

#[test]
fn literal_resolution_and_checked_output_round_at_the_receiver() {
    let state = run(r#"
double(x<f64>) => <f64> := x * 2.
h(x<u64>) => <f64> := x.
take(y<f64>) => <f64> := y.
wide<u64> := 9_007_199_254_740_993
rounded := take(h(wide))
twice := double(0.1)
tenth<r64> := 0.1
weights<[f64]:1,3> := [0.1 0.2 0.3]
~t<f32> := 0.0
dt<f64> := 0.1
t += dt
"#);
    assert_eq!(n(&state, "rounded").as_f64(), Some(9007199254740992.0));
    assert_eq!(n(&state, "twice").as_f64(), Some(0.2));
    assert_eq!(n(&state, "tenth").to_string(), "1/10");
    assert_eq!(n(&state, "t").as_f64(), Some(f64::from(0.1f32)));
    let weights = state.get("weights").unwrap().items().unwrap();
    assert_eq!(weights[1].number().unwrap().as_f64(), Some(0.2));
    reject("take(x<f64>) => <f64> := x.\ny := take(5u64)");
    reject("wide<u64> := 5\ny<f64> := 0.5\nz<f64> := wide + y");
    reject("x<r64> := 1/2\ny<f64> := 0.5\nz := x + y");
    reject("x<u8> := 1.5");
}

#[test]
fn checked_intervals_survive_an_opaque_nominal_boundary() {
    let geometry = Module::compile(
        "geometry",
        r#"
<heading> ::= <u64:0..360>
from-degrees(x<u64>) => (h<heading>) :=
  wrapped<u64:0..360> := x % 360
  h := heading(wrapped).
degrees(h<heading>) => (d<u64>) :=
  raw<u64:0..360> := h
  d := raw.
<+ <heading>
<+ from-degrees
<+ degrees
"#,
        &[],
    )
    .unwrap();
    let exported = Interface::decode(&geometry.interface().encode().unwrap()).unwrap();
    let select = "+> geometry/{<heading>, from-degrees, degrees}";
    for bad in ["h<heading> := 90", "h := 90<heading>", "h := heading(90)"] {
        assert!(
            Module::compile(
                "client",
                &format!("{select}\n{bad}"),
                std::slice::from_ref(&exported)
            )
            .is_err()
        );
    }
    let client = Module::compile(
        "client",
        &format!("{select}\nanswer := degrees(from-degrees(450))"),
        &[exported],
    )
    .unwrap();
    let mut program = Program::default();
    program.link(geometry).unwrap();
    program.link(client).unwrap();
    let mut state = State::default();
    program
        .run("client", &mut Host::default(), &mut state)
        .unwrap();
    assert_eq!(n(&state, "answer").as_u64(), Some(90));
    reject("x<u8:1..=10> := 8\ny<u8:1..=10> := 3\nz<u8:1..=10> := x + y");
    reject("x<u8:1..10> := 10");
    reject("x<u8> := 255\ny := x + 1");
    reject("x<i8> := -128\ny := x % -1");
}

#[test]
fn units_do_not_leak_from_initializers_into_operands_or_arguments() {
    let state = run(r#"
travel(d<m>, t<s>) => <m/s> := d / t.
height() => <m> := 100.
position<[m_f64]:3,1> := [1; 2; 3]
speed := travel(100<m>, 10<s>)
~d<m> := 5
d += 2<m>
d *= 2
above := d > 0
alt := height()
"#);
    assert_eq!(n(&state, "speed").as_f64(), Some(10.0));
    assert_eq!(n(&state, "speed").unit(), Unit::builtin("m/s").as_ref());
    assert_eq!(n(&state, "d").as_f64(), Some(14.0));
    assert_eq!(state.get("above").unwrap().boolean(), Some(true));
    assert_eq!(n(&state, "alt").as_f64(), Some(100.0));
    let coords = state.get("position").unwrap().items().unwrap();
    assert!(
        coords
            .iter()
            .all(|x| x.number().unwrap().unit() == Unit::builtin("m").as_ref())
    );
    for bad in [
        "x<m> := 6<f64>",
        "x<m> := 50 + 50",
        "x<m> := 1<s>",
        "~d<m> := 5\nd = 5",
        "~d<m> := 5\nd += 2",
        "~d<m> := 5\nd += 0<s>",
        "travel(d<m>, t<s>) => <m/s> := d / t.\nspeed<m/s> := travel(100,10)",
        "height() => <m> := 50 + 50.",
    ] {
        reject(bad);
    }
}

#[test]
fn exact_arithmetic_selects_the_operator_before_scale_cancellation() {
    let state = run(r#"
a := 5<(m / m)_u32> / 2<(m / m)_u32>
b := 5<m_u32> / 2<m_u32>
c := 1<m_u32> / 1<ft_u32>
speed := 10<m_u32> / 3<s_u32>
ratio := 1/2
plain := 1 / 2
~distance<m_u32> := 6
distance /= 2
"#);
    assert_eq!(n(&state, "a").as_u64(), Some(2));
    assert_eq!(n(&state, "a").kind().unwrap().repr, Repr::U32);
    assert_eq!(n(&state, "b").to_string(), "5/2");
    assert_eq!(n(&state, "c").to_string(), "1250/381");
    assert_eq!(n(&state, "speed").to_string(), "10/3");
    assert_eq!(n(&state, "speed").unit(), Unit::builtin("m/s").as_ref());
    assert_eq!(n(&state, "ratio").to_string(), "1/2");
    assert_eq!(n(&state, "plain").as_i64(), Some(0));
    assert_eq!(n(&state, "distance").as_u64(), Some(3));
    reject("x<(m / ft)_u32> := 5");
    reject("~distance<m_u32> := 5\ndistance /= 2");
    reject("x := 5<m_u32> % 2<ft_u32>");
    reject("x<r64> := 9223372036854775808");
}

#[test]
fn independent_rounding_points_and_exact_dimensioned_comparisons() {
    let state = run(r#"
<in> ::= 0.0254<m>
<ft> ::= 12<in>
<foot> := <ft>
read-length(x<m_f64>) => <m_f64> := x.
stored := 1.3<foot>
a := read-length(1.3<ft>)
b := read-length(stored)
c := read-length(1.3<ft_f64>)
half<m_f64> := 0.5
foot<ft_f64> := 1
direct<cm_f64> := half + foot
intermediate<m_f64> := half + foot
indirect<cm_f64> := intermediate
low<in_f64> := 7
middle<m_f64> := 0.1778
high<in_f64> := 7.000000000000001
lt := low < middle
gt := middle < high
same := 12<in> == foot
different := foot < 0.3048<m_f64>
"#);
    assert_eq!(n(&state, "a").as_f64(), Some(0.39624));
    for key in ["b", "c"] {
        assert_eq!(n(&state, key).as_f64(), Some(0.39624000000000004));
    }
    assert_eq!(n(&state, "direct").as_f64(), Some(80.48));
    assert_eq!(n(&state, "indirect").as_f64(), Some(80.47999999999999));
    for key in ["lt", "gt", "same", "different"] {
        assert_eq!(state.get(key).unwrap().boolean(), Some(true), "{key}");
    }
}

#[test]
fn live_exact_scaling_requires_checked_binding_or_a_static_proof() {
    let whole = "whole(x<m_u32>) => <m_u32> := x.";
    let source = format!(
        r#"{whole}
checked(c<cm_u32>) => <m_u32> :=
  meters<m_u32> := c
  whole(meters).
ok := checked(200<cm_u32>)
"#
    );
    assert_eq!(n(&run(&source), "ok").as_u64(), Some(2));
    reject(&format!("{whole}\nbad(c<cm_u32>) => <m_u32> := whole(c)."));
    reject("f(x<m_f64>) => <m> := x.\na := f(5<ft_u64>)");
    let reverse = "centimeters(x<cm_u32>) => <cm_u32> := x.";
    let source = format!(
        "{reverse}\nsmall(meters<m_u32:0..=42949672>) => <cm_u32> := centimeters(meters).\nx := small(5<m_u32>)"
    );
    assert_eq!(n(&run(&source), "x").as_u64(), Some(500));
    reject(&source.replace("42949672", "42949673"));
}

#[test]
fn unit_parameters_bind_before_conversion_and_preserve_scales() {
    let signature = "rate(d<quantity(*L<unit(length)>, r64)>, t<s_r64>) => <(L / s)_r64> := d / t.";
    let state = run(&format!("{signature}\nv := rate(10<ft_r64>, 3<s_r64>)"));
    assert_eq!(n(&state, "v").to_string(), "10/3");
    let want = Unit::builtin("ft")
        .unwrap()
        .quotient(&Unit::builtin("s").unwrap())
        .unwrap();
    assert_eq!(n(&state, "v").unit(), Some(&want));
    reject(&format!("{signature}\nv := rate(10<s_r64>, 3<s_r64>)"));
    reject(&format!("{signature}\nv := rate(0, 3<s_r64>)"));
}

#[test]
fn negative_zero_subnormals_and_nonfinite_failures() {
    let state = run(r#"
z<f64> := -0.0
same := z == 0.0
small<f64> := 5e-324
tiny<f64> := -1e-400
"#);
    assert_eq!(state.get("same").unwrap().boolean(), Some(true));
    assert_eq!(n(&state, "small").as_f64().unwrap().to_bits(), 1);
    for key in ["z", "tiny"] {
        assert!(n(&state, key).as_f64().unwrap().is_sign_negative());
    }
    reject("x<f32> := 1e39");
    reject("x<f64> := 1.0 / -0.0");
    reject("x<f64> := 1e308 * 2");
}

#[test]
fn exact_complex_arithmetic_exposes_components_explicitly() {
    let state = run(r#"
z<cr64> := 3 + 4i
squared := abs2(z)
x := real(z)
y := imag(conj(z))
one := z / z
"#);
    assert_eq!(n(&state, "squared").to_string(), "25");
    assert_eq!(n(&state, "x").to_string(), "3");
    assert_eq!(n(&state, "y").to_string(), "-4");
    assert_eq!(n(&state, "one").real().unwrap().to_string(), "1");
    assert_eq!(n(&state, "one").imag().unwrap().to_string(), "0");
    reject("z<cr64> := 3 + 4i\nx<f64> := z");
    reject("z<cr64> := 3 + 4i\nx := z / 0");
}

#[test]
fn a_failed_live_conversion_preserves_the_committed_value() {
    use mech_engine::draft16::{Capability, Destination, NumericKind, Operation, Value};
    let source = r#"
@counter := test://counter{:read(n<u32>)}
~d<m_u32> := @counter/n * 1<m_u32>
d /= 2
"#;
    let mut program = Program::default();
    program
        .link(Module::compile("main", source, &[]).unwrap())
        .unwrap();
    let mut state = State::default();
    let mut host = Host::default();
    host.bind(
        "test://counter",
        "counter",
        vec![Capability::read("n", "u32")],
    )
    .unwrap();
    host.grant("counter", Operation::Read, "n", None).unwrap();
    for (sample, accepted, expected) in [("8", true, 4), ("5", false, 4), ("6", true, 3)] {
        let value = Number::literal(sample, None)
            .unwrap()
            .convert(&NumericKind::scalar(Repr::U32), Destination::Initializer)
            .unwrap();
        host.input("counter", "n", "u32", Value::numeric(value))
            .unwrap();
        let result = program.run("main", &mut host, &mut state);
        assert_eq!(result.is_ok(), accepted, "{sample}: {result:?}");
        assert_eq!(n(&state, "d").as_u64(), Some(expected));
    }
}
