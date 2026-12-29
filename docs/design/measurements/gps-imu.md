# GPS and IMU turns on Apple M3

See the [packed comprehension measurements](gps-imu-packed.md) for the current resident graph and the [earlier graph measurements](gps-imu-graph.md) for the first bytecode run.

The [Mech program](../../../examples/draft16/gps-imu.mec) ran in the Draft 16
reference evaluator. These timings cover its numeric kernels and host turns.
They do not measure a compiled resident graph, decoded bytecode or native AOT. The [host](../../../hosts/gpu/src/bin/draft16_gps_imu/sensor.rs)
replays deterministic samples in memory. This measures a software pipeline on
one machine running macOS 27.2.1 on arm64 with Rust 1.96.0-nightly. It excludes the transport delay of physical sensors.

## Results on 26 December 2026

Optimizing reduced the time for all 12 turns in each of nine pairs per
backend. The interpreter had the lowest median for this small workload.
The three CPU medians were within 0.54 ms of each other. Even with session
reuse the hardware GPU took about 3.7 times as long as the interpreter.

Each cell uses 9 paired replays. Time intervals show the middle 50%.

| Backend | Off ms | On ms | Paired time change | Faster pairs | Requested MiB off → on |
|---|---:|---:|---:|---:|---:|
| interpreter | 43.48 [43.35, 43.61] | 35.87 [35.78, 36.06] | -17.5% | 9/9 | 79.21 → 34.95 |
| resident | 43.43 [43.38, 43.53] | 35.93 [35.87, 36.04] | -17.3% | 9/9 | 79.23 → 34.97 |
| native | 43.98 [43.89, 44.00] | 36.41 [36.34, 36.47] | -17.1% | 9/9 | 79.23 → 34.97 |
| gpu | 188.39 [175.92, 197.06] | 132.05 [131.35, 132.33] | -29.6% | 9/9 | 94.88 → 35.23 |

**The two largest CPU savings came from sharing immutable history and
attaching units without multiplying.** With a fixed kernel, snapshot sharing
alone reduced median paired time by 9.6–9.8% on the CPU paths. Unit tagging
alone saved 7.4–7.6%. Both were faster in all nine pairs on every backend.
Together with the other four passes, they eliminated 243 allocation requests
and 46,408,640 requested bytes per replay on each backend.

**Most of the GPU change came from retaining kernels.** With all six
type-driven passes disabled, enabling the backend optimization cut GPU time
by 26.1%. With that kernel policy held fixed, enabling all six passes saved
another 5.2% relative to the kernel-only baseline. Those two percentages have
different denominators. The CPU baseline barely changed with kernel policy
alone.

| Backend | Off ms | Kernel alone ms | Paired change % | Faster pairs | Δ requests | Δ bytes |
|---|---:|---:|---:|---:|---:|---:|
| interpreter | 43.48 | 43.62 | 0.06 [0.04, 0.19] | 2/9 | +0 | +0 |
| resident | 43.43 | 43.49 | 0.13 [0.09, 0.17] | 2/9 | +0 | +0 |
| native | 43.98 | 43.99 | 0.12 [-0.07, 0.18] | 3/9 | +0 | +0 |
| gpu | 188.39 | 139.02 | -26.08 [-30.05, -22.43] | 9/9 | -49,784 | -16,132,697 |

In the [first run](gps-imu-single-session-apple-m3.csv) at `ea2d81f647`,
the GPU had one scratch session. Its optimized replay took 183.89 ms versus
156.18 ms with optimizations disabled, a paired **12.1% regression**. The IMU
alternates subtraction, multiplication and addition, and the GPS handler
uses division. The [current cache](../../../hosts/gpu/src/draft16_gpu/mod.rs) at
`359074bee2` retains up to four completed sessions keyed by operation,
precision and lane count. Both operands are uploaded on every use. It
limits the combined footprint per operand to 1 MiB when retaining multiple
sessions. A larger single session displaces the others. This policy trades
more retained GPU resources for fewer preparations. The disabled GPU times
also varied between runs, so use comparisons within each run. Timing the
workload does not identify the cause of all device variability.

## What the host verifies

The host chooses a handler according to event presence. With no event there
is no turn. A current GPS sample is never required on an IMU-only turn.
The initial state contains three empty GPS rows and zero velocity.

| Event | Coeffects | Effect | Retained state on success |
|---|---|---|---|
| IMU | Read the three-component acceleration vector | None | Integrate bias-corrected acceleration over 0.125 seconds |
| GPS | Read the row and elapsed time, require write permission at `line` | Stage one `gps` line | Shift GPS history, retain the filtered row, point count and reciprocal interval |
| Both | Require both sets of inputs and grants | Stage one line | Apply both updates in source order |

The input provider caps rows at 1,080 readings. The Mech comprehension keeps
values up to and including 30,000 and attaches millimeters. The current
and two previous committed rows occupy at most 6,480 bytes of logical u16
payload. This is a bound on those readings alone. Host objects, rollback
state, pinned readers, metadata, device storage and the outbox cost extra.
The producer limit comes from this provider. The dynamic matrix kind alone
does not promise a maximum width.

The status slot has type `limited` from [relay](../../../examples/draft16/relay.mec).
Its one-write guarantee applies after replacement. Live authorization and
payload budgets are checked separately. The failing simultaneous event stages
its send before dividing by a live zero. The harness checks the previous
velocity, GPS rows, point count and rate, then retries the same sensor data
with a corrected interval. The failed turn advances neither state nor delivery.

The [harness](https://github.com/mech-lang/mech/blob/dbe8bd485c/hosts/gpu/src/bin/draft16_reference_gps_imu.rs) compares every
retained reading in order, all floating bits, observed paths, delivered text
and commit counts to an independent reference after each event. It holds a
reader across each attempt. Startup controls independently fail a missing
grant, an incompatible acceleration shape and an output budget exceeded
after staging. A device error or unavailable hardware fails the run.

## How to reproduce

The archived host was removed from the release build. Use revision
`dbe8bd485c` for the commands below. To recalculate the committed data on
the current branch, run `python3 scripts/summarize-gps-imu.py docs/design/measurements/gps-imu-apple-m3.csv`.

```sh
cargo build --release --locked -p mech-gpu --features gps-imu --bin draft16-reference-gps-imu
target/release/draft16-reference-gps-imu --backend all --samples 9 > gps-imu.csv
python3 scripts/summarize-gps-imu.py gps-imu.csv
```

The [raw observations](gps-imu-apple-m3.csv) contain a row per timed event.
The [summary script](../../../scripts/summarize-gps-imu.py) checks the complete
matrix, event order, semantic counters, backend work and pass controls before
computing paired results. Each timed sample includes 12 attempted turns.
Loading is timed separately once per instance. Its duration appears on all
12 rows and counts only once. It includes source compilation, dependency
checking and activation after backend construction. Hardware discovery,
creating the provider and acquiring the adapter are outside the timer.

Each backend first runs a warm replay. Each sample rotates the order of the
nine configurations. The allocation probe and timer use separate instances,
each initialized and warmed with one complete replay. They start with equal
velocity, history and action IDs. Only the trigger call is timed. It includes
live reads, checks, snapshot projection, commit or abort and in-memory delivery.
Event selection, reference evaluation, verification and CSV output are outside.
The allocation measurements include gross allocation and reallocation requests
on the calling Rust thread. They exclude device memory and other threads, and
cannot establish peak resident memory.

## Interpreting the controls

`off` disables all six passes and backend optimization. `baseline` enables the
optimized kernel alone. Each named pass enables just that pass over `baseline`.
`on` enables everything. Every configuration uses the same source, providers,
authority, trace and correctness checks. Relative changes use the median of
the differences divided by the control in each pair. Negative means less
time. Individual changes need not add up to the combined change.

| Pass | Evidence used | Work per 12-event replay |
|---|---|---|
| Folding | Immutable, copyable initializer known at compilation | Reuse one initializer at activation. No ongoing turn saving is expected. |
| Tagging | A scalar integer times a one-unit integer with the same representation | Preserve the magnitude and bounds directly for 4,329 products. |
| Capacity | The comprehension can append at most once per input | Reserve for 6,493 visits, emit 4,329 values, avoid 51 growths. A rejecting mask can waste reserved space. |
| History | Numeric matrices are immutable while shared and detach before mutation | Share 42 nonempty snapshots totaling 39,222 logical bytes across attempts, including velocity. |
| Staging | A verified callback contract bounds the send count | Reserve one slot on each GPS attempt. Avoid ten queue growths and nine moves at commit. Ten sends are staged, nine delivered, totaling 27 delivered payload bytes. |
| Lanes | Homogeneous vector operands share a resolved numeric operation | Avoid 36 plan constructions across six IMU updates on kernel backends. The interpreter has no kernel plans to reuse. |

The interpreter evaluates primitives on the host. Resident, native JIT and
Metal execute 63 floating lanes each per replay. These are 54 IMU lanes and
nine successful reciprocal operations. The zero divisor fails before dispatch.
GPS filtering, exact quantities, control flow, rollback and delivery remain on
the CPU. GPU timings include dispatch and synchronization for these very
small kernels. They do not measure a device-resident GPS filter.

## Individual pass results

All entries use the optimized kernel. Each named row enables only that pass.
The `on` row enables all six. Deltas compare against the corresponding
`baseline` sample. The middle 50% in the change column describes paired
percentages. Allocation deltas are medians of paired counts and bytes.

| Backend | Pass | Baseline ms | Pass ms | Paired change % | Faster pairs | Δ requests | Δ bytes |
|---|---|---:|---:|---:|---:|---:|---:|
| interpreter | folding | 43.62 | 43.57 | -0.08 [-0.19, -0.00] | 7/9 | +0 | +0 |
| interpreter | tagging | 43.62 | 40.39 | -7.42 [-7.52, -6.23] | 9/9 | +0 | +0 |
| interpreter | capacity | 43.62 | 43.59 | -0.04 [-0.15, 0.41] | 5/9 | -42 | -4,269,456 |
| interpreter | history | 43.62 | 39.39 | -9.59 [-9.76, -9.40] | 9/9 | -191 | -42,118,064 |
| interpreter | staging | 43.62 | 43.56 | 0.13 [-0.22, 0.88] | 4/9 | -10 | -21,120 |
| interpreter | lanes | 43.62 | 43.57 | 0.07 [-0.04, 0.25] | 4/9 | +0 | +0 |
| interpreter | on | 43.62 | 35.87 | -17.61 [-17.93, -17.12] | 9/9 | -243 | -46,408,640 |
| resident | folding | 43.49 | 43.57 | -0.06 [-0.15, 0.12] | 5/9 | +0 | +0 |
| resident | tagging | 43.49 | 40.22 | -7.62 [-7.80, -7.33] | 9/9 | +0 | +0 |
| resident | capacity | 43.49 | 43.55 | -0.08 [-0.14, 0.02] | 5/9 | -42 | -4,269,456 |
| resident | history | 43.49 | 39.24 | -9.68 [-9.94, -9.67] | 9/9 | -191 | -42,118,064 |
| resident | staging | 43.49 | 43.47 | -0.06 [-0.09, 0.06] | 6/9 | -10 | -21,120 |
| resident | lanes | 43.49 | 43.41 | -0.06 [-0.20, 0.02] | 6/9 | +0 | +0 |
| resident | on | 43.49 | 35.93 | -17.22 [-17.46, -17.11] | 9/9 | -243 | -46,408,640 |
| native | folding | 43.99 | 43.95 | -0.11 [-0.17, -0.06] | 8/9 | +0 | +0 |
| native | tagging | 43.99 | 40.69 | -7.59 [-7.69, -7.49] | 9/9 | +0 | +0 |
| native | capacity | 43.99 | 43.93 | -0.14 [-0.22, -0.05] | 7/9 | -42 | -4,269,456 |
| native | history | 43.99 | 39.74 | -9.79 [-9.85, -9.67] | 9/9 | -191 | -42,118,064 |
| native | staging | 43.99 | 43.96 | -0.08 [-0.09, 0.00] | 6/9 | -10 | -21,120 |
| native | lanes | 43.99 | 43.98 | -0.11 [-0.14, 0.04] | 6/9 | +0 | +0 |
| native | on | 43.99 | 36.41 | -17.23 [-17.40, -17.03] | 9/9 | -243 | -46,408,640 |
| gpu | folding | 139.02 | 139.20 | 0.06 [-0.11, 0.42] | 3/9 | +0 | +0 |
| gpu | tagging | 139.02 | 135.94 | -1.69 [-2.34, -1.54] | 9/9 | +0 | +0 |
| gpu | capacity | 139.02 | 138.49 | -0.31 [-0.66, 0.68] | 6/9 | -42 | -4,269,456 |
| gpu | history | 139.02 | 134.01 | -2.78 [-3.51, -2.76] | 9/9 | -191 | -42,118,064 |
| gpu | staging | 139.02 | 138.80 | -0.16 [-0.30, -0.04] | 7/9 | -10 | -21,120 |
| gpu | lanes | 139.02 | 139.45 | 0.21 [-0.35, 0.45] | 3/9 | +0 | +0 |
| gpu | on | 139.02 | 132.05 | -5.24 [-5.42, -4.31] | 9/9 | -243 | -46,408,640 |

Capacity reservation and staging reliably removed work but had small or
inconsistent timing changes. Shared lane plans saved only six plans per
IMU-bearing event. This trace has three acceleration components. Compare
the [separate 1,080-lane experiment](draft16.md) for larger vector operations.
The interpreter's lanes row and the folding rows during warmed turns serve
as controls for variation when a pass has no work to remove.

## Loading and activation

| Backend | Load off ms | Load on ms | Baseline ms | Folding ms | Paired folding change % |
|---|---:|---:|---:|---:|---:|
| interpreter | 4.51 [4.49, 4.52] | 4.51 [4.50, 4.55] | 4.50 [4.48, 4.51] | 4.50 [4.47, 4.53] | -0.17 [-0.19, 0.07] |
| resident | 4.50 [4.50, 4.52] | 4.50 [4.48, 4.51] | 4.50 [4.49, 4.51] | 4.52 [4.49, 4.52] | -0.09 [-0.13, 0.76] |
| native | 4.51 [4.50, 4.52] | 4.49 [4.49, 4.50] | 4.50 [4.50, 4.52] | 4.49 [4.49, 4.51] | -0.10 [-0.34, -0.03] |
| gpu | 4.96 [4.91, 5.00] | 6.12 [6.05, 6.16] | 5.76 [5.66, 5.77] | 5.74 [5.71, 5.82] | -0.19 [-0.88, 0.89] |

Reusing a single initializer made little difference to total load time.
The fully optimized GPU load was slower here. These are warmed process
measurements with a fresh instance per configuration. They do not measure
cold driver initialization, real-time deadlines or a peak memory budget.
