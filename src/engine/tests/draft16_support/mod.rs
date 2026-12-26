//! Compare every observable binding of pure examples, including fields and
//! lanes that are not individually mentioned by a fixture's assertions.
use mech_engine::draft16::{Host, Module, Program, State, Value};

fn compare_value(a: &Value, b: &Value) {
    assert_eq!(a.kind(), b.kind());
    // Structural Number equality includes the represented fraction and the
    // sign of zero, even though the two zeros compare equal in Mech.
    assert_eq!(a.number(), b.number());
    assert_eq!(a.text(), b.text());
    assert_eq!(a.boolean(), b.boolean());
    match (a.items(), b.items()) {
        (None, None) => {}
        (Some(xs), Some(ys)) => {
            assert_eq!(xs.len(), ys.len());
            for (x, y) in xs.iter().zip(ys) {
                compare_value(x, y);
            }
        }
        _ => panic!("aggregate changed between modes"),
    }
}

fn compare(a: &State, b: &State) {
    assert_eq!(a.result_binding(), b.result_binding());
    assert_eq!(a.bindings().count(), b.bindings().count());
    for (name, value) in a.bindings() {
        compare_value(
            value,
            b.get(name).unwrap_or_else(|| panic!("missing {name}")),
        );
    }
    match (a.last(), b.last()) {
        (Some(x), Some(y)) => compare_value(x, y),
        (None, None) => {}
        _ => panic!("result presence changed between modes"),
    }
}

pub fn run(source: &str) -> State {
    let module = Module::compile("main", source, &[]).unwrap_or_else(|e| panic!("{e}\n{source}"));
    let mut program = Program::default();
    program.link(module).unwrap();
    let execute = |program: &mut Program, optimized| {
        program.set_optimized(optimized);
        let mut host = Host::default();
        let mut state = State::default();
        program
            .run("main", &mut host, &mut state)
            .unwrap_or_else(|e| panic!("{e}\n{source}"));
        assert!(host.pending().is_empty());
        state
    };
    let reference = execute(&mut program, false);
    compare(&reference, &execute(&mut program, true));
    #[cfg(feature = "resident-artifact")]
    {
        program.set_backend(mech_engine::resident::ResidentBackend::default());
        for optimized in [false, true] {
            compare(&reference, &execute(&mut program, optimized));
        }
    }
    reference
}
