//! Draft 16 §5.5.3. Every column is an initializer. Updating a cell is a store.
#![cfg(all(feature = "compiler", feature = "serde", not(feature = "no_std")))]
use mech_engine::draft16::{
    Capability, Destination, Host, Interface, Kind, Module, Number, NumericKind, Operation,
    Program, Repr, Size, State, Unit, Value,
};

fn run(source: &str) -> State {
    let module = Module::compile("main", source, &[]).unwrap_or_else(|e| panic!("{e}\n{source}"));
    let mut program = Program::default();
    program.link(module).unwrap();
    let mut state = State::default();
    program
        .run("main", &mut Host::default(), &mut state)
        .unwrap();
    state
}

fn number<'a>(state: &'a State, name: &str) -> &'a Number {
    state.get(name).unwrap().number().unwrap()
}

#[test]
fn every_cell_gets_the_header_kind_in_source_order() {
    let state = run(r#"
~measurements := | d<m> t<s> | 100 10 | 100<ft> 2 |
first := measurements[1].d
seconds := measurements.t[1]
converted := measurements.d[2]
measurements.d[1] += 2<m>
measurements[2].t = 3000<ms>
after := measurements[1].d
elapsed := measurements.t[2]
measurements.d[2] = 0
zero := measurements[2].d
"#);
    assert_eq!(number(&state, "first").as_f64(), Some(100.0));
    assert_eq!(
        number(&state, "first").kind().unwrap().unit,
        Unit::builtin("m").unwrap()
    );
    assert_eq!(number(&state, "seconds").as_f64(), Some(10.0));
    assert_eq!(
        number(&state, "seconds").kind().unwrap().unit,
        Unit::builtin("s").unwrap()
    );
    assert_eq!(number(&state, "converted").as_f64(), Some(30.48));
    assert_eq!(number(&state, "after").as_f64(), Some(102.0));
    assert_eq!(number(&state, "elapsed").as_f64(), Some(3.0));
    assert_eq!(number(&state, "zero").as_f64(), Some(0.0));
}

#[test]
fn multiline_rows_keep_schema_and_shapes_across_interfaces() {
    let provider = Module::compile(
        "metrics",
        r#"
<samples> := <| d<m> t<s> |:2>
time(x<samples>) => <s> := x[2].t.
<+ <samples>
<+ time
"#,
        &[],
    )
    .unwrap();
    let interface = Interface::decode(&provider.interface().encode().unwrap()).unwrap();
    let client = Module::compile(
        "client",
        r#"
+> metrics/{<samples>, time}
measurements<samples> := | d<m> t<s> |
                        | 1    10   |
                        | 2    20   |
duration := time(measurements)
column := measurements.d
"#,
        std::slice::from_ref(&interface),
    )
    .unwrap();
    assert!(
        Module::compile(
            "other",
            "+> metrics/time\nt := time(| d<m> t<s> | 1 2 |)",
            &[interface]
        )
        .is_err()
    );
    let mut program = Program::default();
    program.link(provider).unwrap();
    program.link(client).unwrap();
    let mut state = State::default();
    program
        .run("client", &mut Host::default(), &mut state)
        .unwrap();
    assert_eq!(number(&state, "duration").as_f64(), Some(20.0));
    assert!(
        matches!(state.get("column").unwrap().kind(),Kind::Matrix(_,axes) if axes==&[Size::Fixed(1),Size::Fixed(2)])
    );
}

#[test]
fn cells_preserve_unit_and_range_checks() {
    for source in [
        "t := | d<m> t<s> | 100<s> 10 |",
        "t := | d<m> t<s> | 100 10 | 2 5<m> |",
        "t := | d<m> | 50 + 50 |",
        "t := | d<m> d<s> | 1 2 |",
        "t := | d<m> t<s> | 1 |",
        "t := | d<m> t<s> | 1 2 3 |",
        "t := | d<m> | 1 |\nt.d[1] = 5<m>",
        "~t := | d<m> | 1 |\nt.d[1] = 5",
        "~t := | d<m> | 1 |\nt[1].d += 5",
        "~t := | d<m> | 1 |\nt[1].d = 5<s>",
        "~t := | d<m> | 1 |\nt[2].d = 5<m>",
        "~t := | d<m> | 1 |\nt.s[1] = 5<s>",
        "~t := | d<mm_u16:0..=30000> | 30000 |\nt.d[1] += 1<mm_u16>",
        "~t := | d<m_u32> | 5 |\nt[1].d /= 2",
        "<ticket!> ::= <u8>\na := ticket(1)\nxs := [a]\nys := [x | x <- xs]\nzs := [y | y <- xs]",
        "<ticket!> ::= <u8>\na := ticket(1)\nxs := {(a): 1}",
    ] {
        assert!(
            Module::compile("main", source, &[]).is_err(),
            "accepted {source}"
        );
    }
}

#[test]
fn a_failed_live_store_publishes_no_partial_row() {
    let source = r#"
@counter := test://counter{:read(n<u32>)}
~t := | d<m_u32> n<u32> | 0 0 |
t.n[1] = @counter/n
t[1].d = t.n[1] * 1<m_u32>
t.d[1] /= 2
last := t.n[1]
distance := t.d[1]
"#;
    let mut p = Program::default();
    p.link(Module::compile("main", source, &[]).unwrap())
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
    for (sample, success, expected) in [("8", true, 8), ("5", false, 8), ("6", true, 6)] {
        let n = Number::literal(sample, None)
            .unwrap()
            .convert(&NumericKind::scalar(Repr::U32), Destination::Initializer)
            .unwrap();
        host.input("counter", "n", "u32", Value::numeric(n))
            .unwrap();
        assert_eq!(p.run("main", &mut host, &mut state).is_ok(), success);
        assert_eq!(number(&state, "last").as_u64(), Some(expected));
        assert_eq!(number(&state, "distance").as_u64(), Some(expected / 2));
    }
}

#[test]
fn columns_guide_direct_arithmetic_and_nested_positions() {
    let state = run(r#"
a<m_f64> := 0.5
b<ft_f64> := 1
before := a + b
t := | length<cm_f64> pair<(m,s)> | a + b, (4, 5) | before, (6, 7) |
direct := t[1].length
indirect := t[2].length
pair := t[2].pair
"#);
    assert_eq!(number(&state, "direct").as_f64(), Some(80.48));
    assert_eq!(number(&state, "indirect").as_f64(), Some(80.47999999999999));
    let pair = state.get("pair").unwrap().items().unwrap();
    for (value, unit) in pair.iter().zip(["m", "s"]) {
        assert_eq!(
            value.number().unwrap().kind().unwrap().unit,
            Unit::builtin(unit).unwrap()
        );
    }
}
