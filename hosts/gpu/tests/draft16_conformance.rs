//! Run one checked client across backends. Mutable operands keep the
//! kernels live even when constant initializers are reused.
use mech_engine::draft16::{
    Bound, Capability, Host, Interface, Module, Number, Operation, Program, State, Value,
};
use mech_engine::resident::ResidentBackend;

const RELAY: &str = include_str!("../../../examples/draft16/relay.mec");
const CLIENT: &str = include_str!("../../../examples/draft16/client.mec");
const WORK: &str = r#"
~a<m_f64> := 0.5
b<ft_f64> := 1
direct<cm_f64> := a + b
meters := a + b
indirect<cm_f64> := meters
~row<[m_f32]:1,3> := [1 2 3]
scaled := row * 2
~t<f32> := -16777216.0
dt<f64> := 16777217.0
t += dt
@counter := test://counter{:read(n<f32>)}
~slot<limited> := echo
~total<f32> := 0
~> step {
  slot(@out, "advanced")
  total = @counter/n * 2
}
"#;

fn read(state: &State, name: &str) -> f64 {
    state.get(name).unwrap().number().unwrap().as_f64().unwrap()
}

fn lines(host: &Host<Value>) -> Vec<&str> {
    host.pending()
        .iter()
        .map(|intent| intent.payload.text().unwrap())
        .collect()
}

fn run(program: &mut Program, optimized: bool) {
    let name = program.backend_name();
    eprintln!("Draft 16 {name}, optimized={optimized}");
    program.set_optimized(optimized);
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
        "counter",
        vec![Capability::read("n", "f32")],
    )
    .unwrap();
    host.grant("counter", Operation::Read, "n", None).unwrap();

    program.run("client", &mut host, &mut state).unwrap();
    let stats = program.execution_stats();
    assert_eq!(stats.folded_initializers > 0, optimized);
    if name == "interpreter" {
        assert_eq!(stats.dispatched_lanes, 0);
    } else {
        // Two sums, a three-lane product and one update. No fallback.
        assert_eq!(stats.dispatched_lanes, 6);
        assert_eq!(stats.dispatched_kernels, 4);
        assert_eq!(stats.host_lanes, 0);
    }
    assert_eq!(read(&state, "direct").to_bits(), 0x40541eb851eb851f);
    assert_eq!(read(&state, "meters").to_bits(), 0x3fe9c0ebedfa43fe);
    assert_eq!(read(&state, "indirect").to_bits(), 0x40541eb851eb851e);
    assert_eq!(read(&state, "t"), 1.0);
    let row = state.get("scaled").unwrap().items().unwrap();
    let values: Vec<_> = row
        .iter()
        .map(|v| v.number().unwrap().as_f64().unwrap())
        .collect();
    assert_eq!(values, [2.0, 4.0, 6.0]);
    assert_eq!(lines(&host), ["hello", "audit", "x"]);

    // Once installed, a rejected replacement must leave log in place.
    program.replace(&mut state, "slot", "relay", "log").unwrap();
    assert!(
        program
            .replace(&mut state, "slot", "client", "twice")
            .is_err()
    );
    for (sample, expected, count) in [(1.0, 2.0, 4), (f32::MAX, 2.0, 4), (2.0, 4.0, 5)] {
        host.input(
            "counter",
            "n",
            "f32",
            Value::numeric(Number::from_f32(sample).unwrap()),
        )
        .unwrap();
        let turn = program.trigger("client", "step", &mut host, &mut state);
        if sample == f32::MAX {
            assert!(turn.is_err(), "expected overflow in {name}");
        } else {
            turn.unwrap();
            assert_eq!(
                program.execution_stats().dispatched_lanes,
                usize::from(name != "interpreter")
            );
        }
        // The failed turn staged a send but published neither it nor total.
        assert_eq!(host.pending().len(), count);
        assert_eq!(read(&state, "total"), expected);
    }
    assert_eq!(
        lines(&host),
        ["hello", "audit", "x", "advanced", "advanced"]
    );
}

#[test]
fn source_and_decoded_relay_preserve_numeric_effect_and_replacement_boundaries() {
    let relay = Module::compile("relay", RELAY, &[]).unwrap();
    let decoded = Interface::decode(&relay.interface().encode().unwrap()).unwrap();
    for api in [relay.interface(), &decoded] {
        let compile = |body| {
            Module::compile(
                "client",
                &format!("{CLIENT}\n{body}"),
                std::slice::from_ref(api),
            )
        };
        for invalid in ["too-many<limited> := twice", "may-write<quiet> := one"] {
            assert!(compile(invalid).is_err(), "{invalid}");
        }
        let client = compile(WORK).unwrap();
        let exports = Interface::decode(&client.interface().encode().unwrap()).unwrap();
        assert_eq!(
            exports.function("record-line").unwrap().summary.writes,
            Bound::Finite(1)
        );

        let mut program = Program::default();
        program.link(relay.clone()).unwrap();
        program.link(client).unwrap();
        exercise_backends(program, run);
    }
}

fn exercise_backends(mut program: Program, check: fn(&mut Program, bool)) {
    let exercise = |p: &mut Program| {
        for optimized in [false, true] {
            check(p, optimized);
        }
    };
    exercise(&mut program);
    program.set_backend(ResidentBackend::default());
    exercise(&mut program);
    #[cfg(feature = "draft16-native")]
    {
        program.set_backend(mech_gpu::draft16_native::NativeBackend::new().unwrap());
        exercise(&mut program);
    }
    #[cfg(feature = "draft16-gpu")]
    match mech_gpu::draft16_gpu::GpuBackend::new() {
        Ok(gpu) => {
            eprintln!("Testing {}", gpu.adapter_name());
            program.set_backend(gpu);
            exercise(&mut program);
        }
        Err(reason) if std::env::var("MECH_REQUIRE_GPU").as_deref() != Ok("1") => {
            eprintln!("Skipping GPU test: {reason}");
        }
        Err(reason) => panic!("required hardware execution unavailable: {reason}"),
    }
}

#[test]
fn homogeneous_rows_share_plans_but_mixed_units_still_scale_every_lane() {
    let module = Module::compile(
        "rows",
        r#"
~a<[m_f64]:1,3> := [0.5 1 2]
b<[m_f64]:1,3> := [1 0.5 3]
sum := a + b
negative<m_f32> := -0.0
~x<[m_f32]:1,3> := [2 negative 3]
y<[m_f32]:1,3> := [1 0 2]
difference := x - y
product := 0.5 * x
~meters<[m_f64]:1,2> := [0.5 1]
feet<[ft_f64]:1,2> := [1 2]
mixed<[cm_f64]:1,2> := meters + feet
@counter := test://counter{:read(n<f32>)}
~total<[f32]:1,3> := [1 2 3]
~> bump {
  n := @counter/n
  row<[f32]:1,3> := [1 n 3]
  total = row + row
}
"#,
        &[],
    )
    .unwrap();
    let mut program = Program::default();
    program.link(module).unwrap();
    exercise_backends(program, |p, optimized| {
        p.set_optimized(optimized);
        let mut state = State::default();
        let mut host = Host::default();
        host.bind(
            "test://counter",
            "counter",
            vec![Capability::read("n", "f32")],
        )
        .unwrap();
        host.grant("counter", Operation::Read, "n", None).unwrap();
        p.run("rows", &mut host, &mut state).unwrap();
        let stats = p.execution_stats();
        let backend = p.backend_name() != "interpreter";
        if backend {
            assert_eq!(stats.dispatched_lanes, 11);
            assert_eq!(stats.dispatched_kernels, 4);
            assert_eq!(stats.binary_plans, if optimized { 5 } else { 11 });
        }
        assert_eq!(
            stats.hoisted_lanes,
            if backend && optimized { 6 } else { 0 }
        );
        let bits = |state: &State, name| {
            state
                .get(name)
                .unwrap()
                .items()
                .unwrap()
                .iter()
                .map(|v| v.number().unwrap().as_f64().unwrap().to_bits())
                .collect::<Vec<_>>()
        };
        assert_eq!(bits(&state, "sum"), [1.5, 1.5, 5.0].map(f64::to_bits));
        assert_eq!(
            bits(&state, "difference"),
            [1.0, -0.0, 1.0].map(f64::to_bits)
        );
        assert_eq!(bits(&state, "product"), [1.0, -0.0, 1.5].map(f64::to_bits));
        assert_eq!(bits(&state, "mixed"), [80.48, 160.96].map(f64::to_bits));

        // An overflow after the first lane must still abort the whole update.
        host.input(
            "counter",
            "n",
            "f32",
            Value::numeric(Number::from_f32(f32::MAX).unwrap()),
        )
        .unwrap();
        assert!(p.trigger("rows", "bump", &mut host, &mut state).is_err());
        assert_eq!(bits(&state, "total"), [1.0, 2.0, 3.0].map(f64::to_bits));
        assert_eq!(
            p.execution_stats().hoisted_lanes,
            if backend && optimized { 2 } else { 0 }
        );
    });
}

#[test]
fn measured_rows_match_the_numeric_oracle_across_executors() {
    // A full sensor row crosses workgroup boundaries. Test a second tick
    // with new inputs of the same shape to catch stale operand reuse.
    const WIDTH: usize = 1080;
    let row = |offset: usize| {
        (0..WIDTH)
            .map(|i| ((i + offset) % 37).to_string())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let source = format!(
        "~a<[m_f64]:1,{WIDTH}> := [{}]\n~b<[m_f64]:1,{WIDTH}> := [{}]\n\
         ~feet<[ft_f64]:1,{WIDTH}> := [{}]\n~total := a\n~mixed := a\n\
         ~> tick {{\n total = a + b\n mixed = a + feet\n a = total\n}}",
        row(0),
        row(11),
        row(11)
    );
    let mut program = Program::default();
    program
        .link(Module::compile("sensor", &source, &[]).unwrap())
        .unwrap();
    exercise_backends(program, |p, optimized| {
        p.set_optimized(optimized);
        let mut host = Host::default();
        let mut state = State::default();
        p.run("sensor", &mut host, &mut state).unwrap();
        for tick in 0..2 {
            p.trigger("sensor", "tick", &mut host, &mut state).unwrap();
            let stats = p.execution_stats();
            if p.backend_name() == "interpreter" {
                assert_eq!(stats.host_lanes, 2 * WIDTH);
            } else {
                assert_eq!(stats.dispatched_lanes, 2 * WIDTH);
                assert_eq!(stats.dispatched_kernels, 2);
                assert_eq!(
                    stats.binary_plans,
                    if optimized { WIDTH + 1 } else { 2 * WIDTH }
                );
                assert_eq!(stats.hoisted_lanes, if optimized { WIDTH - 1 } else { 0 });
            }
            for name in ["total", "mixed"] {
                let values = state.get(name).unwrap().items().unwrap();
                assert_eq!(values.len(), WIDTH);
                for (i, value) in values.iter().enumerate() {
                    let b = ((i + 11) % 37) as f64;
                    let a = (i % 37) as f64 + f64::from(tick) * b;
                    let expected = if name == "mixed" {
                        a + (b * 381.0) / 1250.0
                    } else {
                        a + b
                    };
                    assert_eq!(
                        value.number().unwrap().as_f64().unwrap().to_bits(),
                        expected.to_bits(),
                        "{} optimized={optimized} {name} tick {tick} lane {i}",
                        p.backend_name()
                    );
                }
            }
        }
    });
}
