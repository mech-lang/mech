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
        let exercise = |p: &mut Program| {
            for optimized in [false, true] {
                run(p, optimized);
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
}
