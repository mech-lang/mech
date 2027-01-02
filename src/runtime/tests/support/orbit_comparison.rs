use super::*;
const ARRAYS: &str = include_str!("../../../../examples/draft16/n-body-arrays.mec");
// Independent ephemeris from examples/resident-n-body/n-body.mec.
// Position in AU, velocity in AU/day, and the solar mass ratio.
const EPHEMERIS: [[f64; 7]; 10] = [
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
    [
        -0.38972469318558057,
        -0.15022403533011131,
        0.023476059815063703,
        0.0042923857521344092,
        -0.021425298453769862,
        -0.0023708721826123731,
        1.660120e-07,
    ],
    [
        -0.71803521454713496,
        0.041947688018485076,
        0.041304042456734767,
        -0.0013897739822126357,
        -0.020119890903497486,
        -0.00030021717325320866,
        2.447838e-06,
    ],
    [
        -0.17713546150023925,
        0.96724162210078579,
        -0.0000039007362829064718,
        -0.017201146327519165,
        -0.0031864352617521142,
        0.00000018827814191274,
        3.003489e-06,
    ],
    [
        1.3907159267594730,
        -0.013415706106135855,
        -0.034467796700612273,
        0.00021345415375975118,
        0.015123072614264662,
        0.00030512951698556953,
        3.227151e-07,
    ],
    [
        4.84143144246472090,
        -1.16032004402742839,
        -0.103622044471123109,
        0.00166007664274403694,
        0.00769901118419740425,
        -0.0000690460016972063023,
        0.000954791938424326609,
    ],
    [
        8.34336671824457987,
        4.12479856412430479,
        -0.403523417114321381,
        -0.00276742510726862411,
        0.00499852801234917238,
        0.0000230417297573763929,
        0.000285885980666130812,
    ],
    [
        12.8943695621391310,
        -15.1111514016986312,
        -0.223307578892655734,
        0.00296460137564761618,
        0.00237847173959480950,
        -0.0000296589568540237556,
        0.0000436624404335156298,
    ],
    [
        15.3796971148509165,
        -25.9193146099879641,
        0.179258772950371181,
        0.00268067772490389322,
        0.00162824170038242295,
        -0.000095159225451971587,
        0.0000515138902046611451,
    ],
    [
        -9.87512510193949936,
        -27.9392880241831424,
        5.06873275440839440,
        0.00344178030872987300,
        -0.00152819214839188910,
        -0.00129137458409475460,
        6.547e-09,
    ],
];

// Keep the reference independent of the two source layouts. Visit both
// endpoints in each pair and compute a fresh inverse cube in the control.
#[derive(Clone, Copy, Debug, PartialEq)]
struct State {
    position: [[f64; 3]; 10],
    velocity: [[f64; 3]; 10],
}

impl State {
    fn initial() -> Self {
        Self {
            position: EPHEMERIS.map(|r| [r[0], r[1], r[2]]),
            velocity: EPHEMERIS.map(|r| [r[3], r[4], r[5]].map(|x| x * 365.24)),
        }
    }
    fn advance(&mut self) {
        let pi = 3_141_592_654_f64 / 1_000_000_000.0;
        let mu = EPHEMERIS.map(|row| row[6] * 4.0 * pi * pi);
        for i in 0..10 {
            for j in i + 1..10 {
                let delta: [f64; 3] =
                    std::array::from_fn(|k| self.position[i][k] - self.position[j][k]);
                let r2 = delta.iter().map(|d| d * d).sum::<f64>();
                let scale = 0.01 * r2.powf(-1.5);
                for (k, d) in delta.into_iter().enumerate() {
                    self.velocity[i][k] -= d * mu[j] * scale;
                    self.velocity[j][k] += d * mu[i] * scale;
                }
            }
        }
        for (p, v) in self.position.iter_mut().zip(self.velocity) {
            for (x, dx) in p.iter_mut().zip(v) {
                *x += dx * 0.01;
            }
        }
    }

    fn snapshot(rt: &MechRuntime, arrays: bool) -> Self {
        let components = |prefix: &str| {
            let axes = ["x", "y", "z"].map(|axis| -> [f64; 10] {
                if !arrays {
                    return std::array::from_fn(|i| read(rt, &format!("{prefix}{axis}{i}")));
                }
                let v = rt.root_symbol_value(&format!("{prefix}{axis}")).unwrap();
                let ValueData::Matrix(row) = v.value().data() else {
                    panic!("missing {axis} row")
                };
                let values: Vec<f64> = match row.elements() {
                    SequenceView::F64(xs) => xs.iter().map(|v| v.to_f64()).collect(),
                    SequenceView::Values(xs) => xs
                        .iter()
                        .map(|v| match v {
                            ValueData::F64(v) => v.to_f64(),
                            other => panic!("unexpected lane {other:?}"),
                        })
                        .collect(),
                    other => panic!("expected f64 row, found {other:?}"),
                };
                values.try_into().unwrap()
            });
            std::array::from_fn(|i| axes.map(|a| a[i]))
        };
        Self {
            position: components(""),
            velocity: components("v"),
        }
    }

    fn check(&self, actual: Self) -> f64 {
        let components = |s: Self| s.position.into_iter().chain(s.velocity).flatten();
        let mut max = 0f64;
        for (x, y) in components(actual).zip(components(*self)) {
            close_value("orbit component", x, y);
            max = max.max((x - y).abs());
        }
        max
    }
}

fn check_pairs(rt: &MechRuntime) {
    let indices = |name: &str| {
        let value = rt.root_symbol_value(name).unwrap();
        let ValueData::Matrix(row) = value.value().data() else {
            panic!("missing pair vector")
        };
        match row.elements() {
            SequenceView::U64(xs) => xs.to_vec(),
            SequenceView::Values(xs) => xs
                .iter()
                .map(|v| match v {
                    ValueData::U64(x) => *x,
                    _ => panic!("non-integer selector"),
                })
                .collect(),
            _ => panic!("unexpected index representation"),
        }
    };
    let left = indices("left");
    let right = indices("right");
    let n = EPHEMERIS.len() as u64;
    let pairs = (1..=n).flat_map(|a| (a + 1..=n).map(move |b| (a, b)));
    assert_eq!(left.len(), right.len());
    assert!(left.into_iter().zip(right).eq(pairs));
}

/// Change one expression and leave the integration order, pair generator
/// and other two axes untouched. Fail loudly if the fixture moves.
fn array_variants() -> [(&'static str, String); 4] {
    let (prefix, tick) = ARRAYS.split_once("~> tick {").unwrap();
    let (start, end) = tick.split_once("dx := x[left] - x[right]").unwrap();
    let variant = |declaration: &str, body: &str| {
        format!("{prefix}{declaration}\n~> tick {{{start}{body}{end}")
    };
    [
        ("N-body arrays", ARRAYS.to_owned()),
        (
            "N-body gather local",
            variant("", "xl := x[left]\n  dx := xl - x[right]"),
        ),
        (
            "N-body annotated gather",
            variant("", "xl<[au]:1,45> := x[left]\n  dx := xl - x[right]"),
        ),
        (
            "N-body difference call",
            variant(
                "difference(a<[au]:1,45>, b<[au]:1,45>) => <[au]:1,45> := a - b.",
                "dx := difference(x[left], x[right])",
            ),
        ),
    ]
}

pub(crate) fn check_arrays(rt: &mut MechRuntime, snapshot: impl FnMut(&MechRuntime)) {
    let (_, max) = check_steps(rt, true, snapshot);
    eprintln!("array reference max absolute error {max:e}");
}
fn check_steps(
    rt: &mut MechRuntime,
    arrays: bool,
    mut snapshot: impl FnMut(&MechRuntime),
) -> (Vec<State>, f64) {
    let mut control = State::initial();
    if arrays {
        check_pairs(rt);
    }
    let mut trajectory = vec![State::snapshot(rt, arrays)];
    let mut max = control.check(trajectory[0]);
    for _ in 0..3 {
        control.advance();
        crate::allocation_probe::window("orbit", || rt.step_active_program().unwrap());
        snapshot(rt);
        let actual = State::snapshot(rt, arrays);
        max = max.max(control.check(actual));
        if arrays {
            check_positions(rt, &[actual.position.map(|p| p[0])]);
        } else {
            check_positions(rt, &actual.position);
        }
        trajectory.push(actual);
    }
    (trajectory, max)
}

pub(super) fn compare(executor: &GraphNumericBackend, options: Optimizations) {
    let reference = std::cell::RefCell::new(None);
    let variants = array_variants();
    let arrays = variants
        .iter()
        .map(|(label, source)| (*label, source.as_str(), true));
    for (label, source, arrays) in std::iter::once(("N-body scalar", ORBITS, false)).chain(arrays) {
        run(executor, options, label, source, |rt| {
            let (trajectory, max) = check_steps(rt, arrays, |_| {});
            let stats = executor.stats();
            let lanes = if arrays { 3420 } else { 5040 };
            let calls = if arrays { 90 } else { 5040 };
            assert_eq!(stats.calls.iter().sum::<usize>(), calls);
            assert_eq!(stats.dispatched_lanes + stats.host_lanes, lanes);
            if executor.name() != "interpreter" {
                assert_eq!(
                    stats.dispatched_kernels,
                    if options.lanes { calls } else { lanes }
                );
            }
            eprintln!("{label} max error={max:e}");
            let mut stored = reference.borrow_mut();
            if let Some(previous) = stored.as_ref() {
                assert_eq!(previous, &trajectory, "array, scalar or route disagreement");
            } else {
                *stored = Some(trajectory);
            }
        });
    }
}

#[test]
fn repeated_scatter_and_failure_before_drift() {
    use mech_engine::resident::ResidentBackend;
    for (label, variant) in array_variants() {
        let source = variant
            .replace("~> tick {", "go(n<u64>) => <u64> := 1u64.\nstop(n<u64>) => <u64> := 0u64.\n<+ go\n<+ stop\n~permit<u64 => u64> := go\n~> tick {")
            .replace(
                "  x += vx * step",
                "  available! := permit(0u64) > 0u64\n  x += vx * step",
            );
        for (opt, options) in [(false, Optimizations::NONE), (true, Optimizations::ALL)] {
            let executor =
                GraphNumericBackend::new(Some(Box::new(ResidentBackend::default())), opt, opt);
            on_routes(&executor, options, &source, |rt| {
                rt.step_active_program().unwrap();
                let mut control = State::initial();
                control.advance();
                let saved = State::snapshot(rt, true);
                control.check(saved);
                rt.select_callback("permit", "main", "stop").unwrap();
                for _ in 0..2 {
                    let err = rt.step_active_program().expect_err("invalid drift");
                    assert!(format!("{err:?}").contains("LexicalIntegrity"), "{err:?}");
                    assert_eq!(
                        State::snapshot(rt, true),
                        saved,
                        "{label} published a partial scatter"
                    );
                    assert_eq!(rt.resident_staged_effect_count().unwrap_or_default(), 0);
                    check_positions(rt, &[saved.position.map(|p| p[0])]);
                }
                rt.select_callback("permit", "main", "go").unwrap();
                rt.step_active_program().unwrap();
                control.advance();
                control.check(State::snapshot(rt, true));
            });
        }
    }
}

#[test]
fn typed_indices_retain_units_and_recheck_each_version() {
    use mech_engine::resident::ResidentBackend;
    let live = r#"
~idx<[u64]:1,2> := [1 1]
~x<[m]:1,2> := [1 2]
delta<[m]:1,2> := [2 3]
~> tick {
  x[idx] += delta
  idx[1] = 3u64
}
x
"#;
    for (opt, options) in [(false, Optimizations::NONE), (true, Optimizations::ALL)] {
        let executor =
            GraphNumericBackend::new(Some(Box::new(ResidentBackend::default())), opt, opt);
        on_routes(&executor, options, live, |rt| {
            rt.step_active_program().unwrap();
            check_positions(rt, &[[6., 2.]]);
            for _ in 0..2 {
                let error = rt.step_active_program().expect_err("invalid live index");
                assert!(
                    format!("{error:?}").contains("IndexOutOfRange { index: 3, upper_bound: 2 }"),
                    "{error:?}"
                );
                check_positions(rt, &[[6., 2.]]);
            }
        });
        let gather = "idx<[u64]:1,2> := [2 1]\nx<[m]:1,2> := [1 2]\ny<[m]:1,2> := x[idx]";
        on_routes(&executor, options, gather, |rt| {
            check_positions(rt, &[[2., 1.]])
        });
        rejects(options, &gather.replace("[2 1]", "[2 3]"), "out of bounds");
        rejects(
            options,
            &gather.replace("y<[m]", "y<[s]"),
            "incompatible dimensions",
        );
        rejects(
            options,
            &live.replace("delta<[m]", "delta<[s]"),
            "arithmetic requires matching dimensions",
        );
    }
}

#[test]
fn fixed_combinations_and_axis_slices_keep_the_selected_shape() {
    use mech_engine::resident::ResidentBackend;
    for (optimized, options) in [(false, Optimizations::NONE), (true, Optimizations::ALL)] {
        let executor = GraphNumericBackend::new(
            Some(Box::new(ResidentBackend::default())),
            optimized,
            optimized,
        );
        let source = "a<[m]:2,3> := [1 2 3; 4 5 6]";
        on_routes(
            &executor,
            options,
            &format!("{source}\nb<[m]:1,3> := a[2,:]"),
            |rt| {
                check_positions(rt, &[[4., 5., 6.]]);
            },
        );
        on_routes(
            &executor,
            options,
            &format!("{source}\nb<[m]:2,1> := a[:,2]"),
            |rt| {
                check_positions(rt, &[[2.], [5.]]);
            },
        );
        rejects(options, &format!("{source}\nb := a[3,:]"), "out of bounds");
        let invalid =
            "+> combinatorics\nd<m> := 1\nids := 1..=3\na := combinatorics/n-choose-k(ids,4u64)";
        rejects(options, invalid, "no larger than the input");
    }
}
