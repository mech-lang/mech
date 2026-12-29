# GPS and IMU on the resident graph

26 December 2026 · Apple M3 · [Raw event measurements](gps-imu-graph-apple-m3.csv)

This report records the graph at `9b107971d1`. See the
[packed comprehension follow-up](gps-imu-packed.md) for the current
checker, resident loop and matched controls.

The unchanged program ran from decoded bytecode on four numeric executors.
All 3,888 timed attempts matched the independent oracle, including 324
deliberately failed simultaneous updates and their successful retries.
Each table entry covers a complete twelve-event replay. The estimates use
nine paired samples per configuration.

## End-to-end results

| Numeric executor | Off ms | On ms | Paired change | Faster pairs | Requested MiB off → on |
|---|---:|---:|---:|---:|---:|
| Interpreter | 104.90 | 76.39 | -27.2% | 9/9 | 481.43 → 261.24 |
| Resident CPU | 104.32 | 75.98 | -27.3% | 9/9 | 481.42 → 261.24 |
| Native JIT | 104.32 | 75.99 | -27.3% | 9/9 | 481.42 → 261.24 |
| GPU (Metal) | 464.37 | 163.33 | -64.8% | 9/9 | 517.92 → 261.50 |

## One change at a time

The kernel row compares optimized kernels alone with all switches off.
Each other row compares one pass with the same optimized kernel held fixed.
Negative timing changes mean faster execution. The last two columns measure
allocation traffic per complete replay. The detailed tables below give
these deltas for every executor.

| Single change | Interpreter | Resident CPU | Native JIT | GPU (Metal) | Δ requests on resident CPU | Δ requested bytes on resident CPU |
|---|---:|---:|---:|---:|---:|---:|
| Kernel policy | -0.1% | -0.2% | -0.1% | -31.1% | +0 | +0 |
| Folding | +0.1% | +0.1% | +0.1% | -0.1% | +0 | +0 |
| Tagging | -26.3% | -26.3% | -26.4% | -7.0% | -463,243 | -99,456,828 |
| Capacity | -0.2% | -0.2% | -0.2% | -0.1% | -3,371 | -130,152,230 |
| History | -0.4% | -0.5% | -0.5% | -0.2% | -8,732 | -1,261,088 |
| Staging | +0.1% | 0.0% | +0.0% | +0.2% | -11 | -3,696 |
| Lanes | +0.1% | +0.2% | 0.0% | -40.2% | -18 | +432 |

**Removing the one-millimeter product accounted for most CPU time saved.**
On the resident CPU, a full row fell from 22.22 to 15.37 ms with this pass
alone. An all-rejected row changed from 7.17 to 7.15 ms. Both rows visit
1,080 elements. Only the full row executes the yield 1,080 times.

**Capacity mattered for allocation traffic.** Reserving for 6,493 input
elements across the replay eliminated 4,329 growths involving 2,039,049
occupied draft slots. It cut gross allocation requests by 124.12 MiB on
the resident CPU. The paired elapsed change there was only −0.2%.
The allocation model counts the requested size even when an allocator
can extend a buffer in place.

**GPU setup and dispatch costs dominated the small IMU vector.** Session
reuse alone reduced the GPU median from 464.37 to 319.47 ms. Batching alone
with reuse already enabled reduced that to 190.73 ms. Completed GPU
dispatches dropped from 63 to 27 per trace. The two IMU-only events
together dropped from 56.79 to 18.94 ms. Even with all passes enabled the
GPU still took over twice as long as the resident CPU.

**Folding, history and staging had small timing effects.** Across the
36 timed compilations per mode, the median compile time was 4.973 ms for
the baseline and 4.957 ms with folding. This is too small to draw a strong
timing conclusion. Forwarding history reduced the graph from 31 to 29
nodes and saved 8,732 allocation requests per trace. Reusing effect storage
avoided eleven allocations on the accepted turns with negligible time
change. The storage can be reused even on an IMU-only turn that sends
nothing. These savings follow from the installed graph. They do not
measure a stronger public guarantee for a replaceable callback.

**The remaining workload is expensive.** Even with all six optimizations,
the resident CPU requested 261.24 MiB across 1,614,553 allocation calls per
trace. The all-rejected row alone requested 22.91 MiB. This points to the
cost of visiting elements in the general comprehension machinery. A future
packed filter experiment should hold the numeric kernels and publication
rules fixed and measure the per-element work separately. The timings
compare configurations of this graph, without claiming a speedup over the
older reference evaluator.

### Interpreting each isolated switch

| Switch | Evidence used | Work affected in one trace |
| --- | --- | --- |
| `folding` | The initializer has a checked, immutable numeric value. | Reuse the checked values of the scalar and vector literals at compile time. Both versions encode constants. Compare compilation time, with no expected change to turn work. |
| `tagging` | An accepted u16 reading times exactly one millimeter fits the same u16 magnitude. | Erase the unit product after checking the factor and result kind. The comprehension drops its multiply operation and one constant. All 4,329 yielded readings avoid that operation. The predicate still visits every input. |
| `capacity` | One matrix generator and a scalar yield after a filter allow at most one append per input. | Reserve space for the current width after budget admission. The realized result width stays independent. The all-rejected packet can reserve 1,080 slots and emit zero elements. |
| `history` | Both shifts transfer a snapshot with the same checked kind and a turn-local width. | Forward each single snapshot across its activation, omitting the one-item pack and selection. This removes two graph nodes. Both configurations retain the normal publication and rollback rules. |
| `staging` | The linked logger satisfies the one-write contract and the installed graph has one effect site. | Reuse an empty vector for materializing effects. The reservation uses the installed site count. The byte budget and the live grant remain separate checks. |
| `lanes` | The IMU operands and result have three homogeneous f64 lanes with the same operation and rounding rules. | Submit one batch per vector operation. Six IMU updates save 36 batch setups. The interpreter still computes each lane individually. |

The `binary_plans` column counts attempted arithmetic batches. The
`dispatched_kernels` column counts only completed device or resident kernel
calls. The failing division contributes one attempted batch and no successful
result in each replay. All configurations finish 63 f64 result lanes.

## What ran

At [commit 6f85132342](https://github.com/mech-lang/mech/commit/6f85132342d28d3d944090dc9990a58b9667d5e8),
the unchanged [GPS/IMU program](../../../examples/draft16/gps-imu.mec) imports
[relay](../../../examples/draft16/relay.mec). The [compiler](https://github.com/mech-lang/mech/blob/6f85132342d28d3d944090dc9990a58b9667d5e8/src/engine/src/source_semantics/typed_events.rs)
checks the callback, provider paths and state kinds, then emits ordinary
resident inputs, activations, arithmetic, a [comprehension](https://github.com/mech-lang/mech/blob/6f85132342d28d3d944090dc9990a58b9667d5e8/src/engine/src/source_semantics/typed_filter.rs),
state writers, length projections, a constraint and a deferred send.
The [harness](../../../hosts/gpu/src/bin/draft16_gps_imu/main.rs) encodes the graph,
loads those bytes into a fresh runtime and checks the revision, external
resident route, three observations, one effect and absence of a reference
session. A separate source run checks the same trace with the normal
resident scheduler and no numeric override.

The [driver](../../../hosts/gpu/src/bin/draft16_gps_imu/graph_sensor.rs)
authorizes each present observation before sampling. Frame counters exclude planning
and held startup seeds. IMU packets supply a
three-element acceleration vector. GPS packets supply the row and elapsed
time together. A simultaneous packet triggers one turn. An idle input
submits nothing. Prebuilt sensor frames model an in-memory provider. Timings
include acquisition, copying into the packet, ingress, admission, arithmetic,
filtering, state changes, commit or rollback and synchronous delivery to the
test sink. Physical sensor transport, frame generation, reading outputs and
checking the answers are outside the timer.

The [floating-point dispatch hook](../../../src/engine/src/resident/numeric/graph_backend.rs)
operates at the existing resident arithmetic leaf. The interpreter evaluates
checked scalar operations, the resident executor calls CPU kernels, native
uses Cranelift JIT kernels and the GPU executes wgpu kernels on Metal with
synchronous results. The scheduler, u16 filter, u64 point counts, history and
provider coordination stay on the CPU. These measurements cover a common
bytecode program with four numeric executors. They do not establish
standalone AOT parity, GPU-resident filtering or equivalence for other programs.

### Experimental controls

- The release profile stays fixed. `off` disables the six optional passes and
  requests unspecialized kernels. `baseline` selects optimized kernels with
  all six passes still disabled. The resident backend selects a prebound f64
  kernel in place of per-cell dispatch. Native selects Cranelift `speed`
  versus `none`. GPU enables session reuse across operations with matching
  geometry, including updates to input buffers. The interpreter has no
  separate kernel flag, so this pair provides a noise control. Each named mode adds exactly that
  pass to `baseline`. `on` combines the six passes and optimized kernels.
  These are experiment switches. Compiler validation, admission and the
  existing resident scheduler remain active throughout.
- Each backend runs nine paired rounds. The order of the nine configurations
  rotates by one position per round. Each timed instance runs one untimed
  warm trace first. A different instance with the same warm-up measures
  allocation traffic. Compilation, encoding and bytecode activation are
  recorded separately, once per timed instance. Startup columns repeat on
  each event row, and the analysis counts them once. Device creation is
  outside the measured phases.
- Each pair compares the sum of the twelve event times within a round.
  Percentage changes are medians of paired ratios. A negative value means
  less elapsed time. The [script](../../../scripts/summarize-gps-imu.py)
  reports the interquartile range and faster-pair counts. Small differences
  can reflect measurement noise. Individual changes need not add up to the
  combined result.
- Allocation counts and bytes are gross Rust allocation and reallocation
  requests on the calling thread. They exclude other threads and device
  memory. A growth counts occupied slots at the time the vector grew.
  Physical copying depends on the allocator. Payload size, peak live memory
  and allocation traffic are different measurements.

### Verification and limits

The [trace](../../../hosts/gpu/src/bin/draft16_gps_imu/sensor.rs) covers
IMU-only, GPS-only and simultaneous events, zero inputs, all-rejected rows,
complementary masks, full and short rows, a failed simultaneous update and
a retry. The [independent oracle](../../../hosts/gpu/src/bin/draft16_gps_imu/common.rs)
checks every retained sample in order, the point count, all three velocity
components and the rate by raw f64 bits. A pinned prior row must remain
unchanged across each attempted turn. The harness also checks path read
counts, numeric work, acceptance and rejection counts, staging and delivered
payloads. Missing write authorization prevents installation. A malformed
acceleration vector fails before dispatch.

Each replay visits 6,493 readings and produces 4,329 candidate readings,
including the failed prefix. Eleven turns commit. Ten status sends stage,
nine deliver `gps` for 27 bytes. A zero elapsed time fails after staging
and publishes neither the candidate GPS history nor the IMU update. The
retry commits once. The maximum retained row payload is 6,480 bytes
(three rows of 1,080 u16 values). This excludes the reader pin, rollback
storage, scratch buffers and effect bookkeeping.

Graph compilation was opt-in in this revision. It recognizes the independent handlers
and verifies that the simultaneous handler is their ordered concatenation.
The first observation triggers each handler. The provider must supply the
associated fields together. The compiler specializes the installed logger
after checking the one-write slot and rejects a handler that changes that
slot. Replacing it requires checking and linking a new artifact. The graph
stores physical u16 magnitudes after checking the millimeter factor.
General dynamic callback replacement, arbitrary overlapping handlers and
portable unit metadata remain outside this experiment.

## Reproduction

Use revision `9b107971d1` for these nine modes.

Measured on Apple M3, macOS 27.2.1 arm64, Rust 1.96.0-nightly
(`ec818fda3`). The GPU adapter reported Apple M3 (Metal). The all-backend
run requires a working GPU and fails if the requested executor is unavailable.

```sh
cargo build --release --locked -p mech-gpu --features gps-imu --bin draft16-gps-imu
target/release/draft16-gps-imu --backend all --samples 9 > graph.csv
python3 scripts/summarize-gps-imu.py graph.csv
```

Use `--backend resident --mode on --samples 1 --check` for a focused smoke
test. The summary script requires the complete matrix. The historical
[reference evaluator measurements](gps-imu.md) used a different execution
path and allocation model. The paired controls here compare only resident
graph configurations.

## Complete measurement tables

<details>
<summary>Paired timing, allocations, graph sizes and startup costs</summary>

Each cell uses 9 paired replays. Time intervals show the middle 50%.

| Backend | Off ms | On ms | Paired time change | Faster pairs | Requested MiB off → on |
|---|---:|---:|---:|---:|---:|
| interpreter | 104.90 [104.71, 104.99] | 76.39 [76.21, 76.46] | -27.2% | 9/9 | 481.43 → 261.24 |
| resident | 104.32 [104.11, 104.54] | 75.98 [75.86, 76.00] | -27.3% | 9/9 | 481.42 → 261.24 |
| native | 104.32 [104.20, 104.76] | 75.99 [75.73, 76.19] | -27.3% | 9/9 | 481.42 → 261.24 |
| gpu | 464.37 [461.69, 469.24] | 163.33 [163.05, 163.45] | -64.8% | 9/9 | 517.92 → 261.50 |

| Backend | Off ms | Baseline ms | Paired change % | Faster pairs | Δ requests | Δ bytes |
|---|---:|---:|---:|---:|---:|---:|
| interpreter | 104.90 | 104.83 | -0.06 [-0.07, 0.12] | 5/9 | +0 | +0 |
| resident | 104.32 | 104.14 | -0.15 [-0.19, 0.00] | 6/9 | +0 | +0 |
| native | 104.32 | 104.45 | -0.08 [-0.12, 0.17] | 6/9 | +0 | +0 |
| gpu | 464.37 | 319.47 | -31.15 [-31.99, -30.77] | 9/9 | -116,168 | -37,640,645 |

| Backend | Pass | Baseline ms | Pass ms | Paired change % | Faster pairs | Δ requests | Δ bytes |
|---|---|---:|---:|---:|---:|---:|---:|
| interpreter | folding | 104.83 | 104.76 | 0.09 [-0.17, 0.17] | 3/9 | +0 | +0 |
| interpreter | tagging | 104.83 | 77.33 | -26.29 [-26.38, -26.17] | 9/9 | -463,243 | -99,456,828 |
| interpreter | capacity | 104.83 | 104.58 | -0.24 [-0.36, 0.00] | 6/9 | -3,371 | -130,152,230 |
| interpreter | history | 104.83 | 104.43 | -0.39 [-0.40, -0.20] | 9/9 | -8,732 | -1,261,088 |
| interpreter | staging | 104.83 | 104.96 | 0.09 [0.06, 0.15] | 2/9 | -11 | -3,696 |
| interpreter | lanes | 104.83 | 104.82 | 0.09 [-0.03, 0.27] | 3/9 | -18 | +432 |
| interpreter | on | 104.83 | 76.39 | -27.14 [-27.30, -27.03] | 9/9 | -475,393 | -230,879,170 |
| resident | folding | 104.14 | 104.32 | 0.14 [0.04, 0.20] | 1/9 | +0 | +0 |
| resident | tagging | 104.14 | 76.75 | -26.32 [-26.42, -26.30] | 9/9 | -463,243 | -99,456,828 |
| resident | capacity | 104.14 | 104.08 | -0.20 [-0.36, 0.01] | 6/9 | -3,371 | -130,152,230 |
| resident | history | 104.14 | 103.94 | -0.51 [-0.62, -0.33] | 7/9 | -8,732 | -1,261,088 |
| resident | staging | 104.14 | 104.29 | 0.03 [-0.00, 0.25] | 3/9 | -11 | -3,696 |
| resident | lanes | 104.14 | 104.38 | 0.17 [-0.18, 0.25] | 4/9 | -18 | +432 |
| resident | on | 104.14 | 75.98 | -27.19 [-27.27, -27.15] | 9/9 | -475,393 | -230,879,170 |
| native | folding | 104.45 | 104.69 | 0.15 [-0.16, 0.20] | 3/9 | +0 | +0 |
| native | tagging | 104.45 | 76.75 | -26.42 [-26.58, -26.39] | 9/9 | -463,243 | -99,456,828 |
| native | capacity | 104.45 | 104.10 | -0.19 [-0.32, -0.09] | 7/9 | -3,371 | -130,152,230 |
| native | history | 104.45 | 103.81 | -0.50 [-0.66, -0.44] | 9/9 | -8,732 | -1,261,088 |
| native | staging | 104.45 | 104.34 | 0.00 [-0.45, 0.14] | 4/9 | -11 | -3,696 |
| native | lanes | 104.45 | 104.43 | -0.02 [-0.19, 0.09] | 5/9 | -18 | +432 |
| native | on | 104.45 | 75.99 | -27.27 [-27.39, -27.12] | 9/9 | -475,393 | -230,879,170 |
| gpu | folding | 319.47 | 318.75 | -0.14 [-0.34, -0.00] | 7/9 | +0 | +0 |
| gpu | tagging | 319.47 | 297.11 | -6.96 [-7.17, -6.56] | 9/9 | -463,243 | -99,456,828 |
| gpu | capacity | 319.47 | 318.93 | -0.14 [-0.39, 0.00] | 6/9 | -3,371 | -130,152,230 |
| gpu | history | 319.47 | 318.50 | -0.22 [-0.56, -0.10] | 7/9 | -8,732 | -1,261,088 |
| gpu | staging | 319.47 | 319.89 | 0.19 [-0.07, 0.33] | 4/9 | -11 | -3,696 |
| gpu | lanes | 319.47 | 190.73 | -40.21 [-40.35, -40.20] | 9/9 | -2,286 | -356,608 |
| gpu | on | 319.47 | 163.33 | -48.93 [-48.99, -48.80] | 9/9 | -477,661 | -231,236,210 |

Measured work per trace, including the aborted prefix. Each comparison changes one pass from baseline.

| Backend | Filter growths baseline → capacity | Reserved elements | Occupied slots at growth baseline → capacity | Binary plans baseline → lanes | Completed dispatches baseline → lanes |
|---|---:|---:|---:|---:|---:|
| interpreter | 4,329 → 0 | 6,493 | 2,039,049 → 0 | 64 → 28 | 0 → 0 |
| resident | 4,329 → 0 | 6,493 | 2,039,049 → 0 | 64 → 28 | 63 → 27 |
| native | 4,329 → 0 | 6,493 | 2,039,049 → 0 | 64 → 28 | 63 → 27 |
| gpu | 4,329 → 0 | 6,493 | 2,039,049 → 0 | 64 → 28 | 63 → 27 |

Compilation, encoding and activation run once per trace. Each cell shows median milliseconds and median paired change against its control. Off is the control for baseline and on. All single passes use baseline.

| Backend | Mode | Compile ms | Encode ms | Load ms | Nodes | Constants | Bytecode bytes |
|---|---|---:|---:|---:|---:|---:|---:|
| interpreter | off | 4.962 | 0.053 | 0.714 | 31 | 12 | 19804 |
| interpreter | baseline | 4.971 (+0.07%) | 0.053 (+0.53%) | 0.716 (-0.34%) | 31 | 12 | 19804 |
| interpreter | folding | 4.936 (-0.74%) | 0.052 (-2.04%) | 0.700 (-3.12%) | 31 | 12 | 19804 |
| interpreter | tagging | 4.936 (-0.66%) | 0.051 (-2.99%) | 0.686 (-4.81%) | 31 | 11 | 19591 |
| interpreter | capacity | 4.950 (+0.07%) | 0.052 (-1.37%) | 0.704 (-0.62%) | 31 | 12 | 19804 |
| interpreter | history | 4.929 (-1.43%) | 0.049 (-7.52%) | 0.598 (-15.59%) | 29 | 11 | 18160 |
| interpreter | staging | 4.940 (-0.67%) | 0.052 (-2.91%) | 0.705 (-1.61%) | 31 | 12 | 19804 |
| interpreter | lanes | 4.944 (-0.79%) | 0.052 (-3.30%) | 0.699 (-2.77%) | 31 | 12 | 19804 |
| interpreter | on | 4.925 (-0.87%) | 0.049 (-10.16%) | 0.581 (-18.43%) | 29 | 10 | 17947 |
| resident | off | 4.958 | 0.052 | 0.708 | 31 | 12 | 19804 |
| resident | baseline | 4.952 (+0.01%) | 0.053 (-0.56%) | 0.705 (-0.73%) | 31 | 12 | 19804 |
| resident | folding | 4.950 (-0.12%) | 0.052 (-0.33%) | 0.704 (-0.69%) | 31 | 12 | 19804 |
| resident | tagging | 4.931 (-0.08%) | 0.051 (-3.51%) | 0.687 (-3.09%) | 31 | 11 | 19591 |
| resident | capacity | 4.954 (+0.03%) | 0.052 (+0.24%) | 0.702 (-0.24%) | 31 | 12 | 19804 |
| resident | history | 4.924 (-0.61%) | 0.048 (-8.19%) | 0.600 (-15.73%) | 29 | 11 | 18160 |
| resident | staging | 4.951 (+0.13%) | 0.052 (+0.79%) | 0.708 (+0.76%) | 31 | 12 | 19804 |
| resident | lanes | 4.935 (-0.20%) | 0.052 (-1.26%) | 0.706 (-0.28%) | 31 | 12 | 19804 |
| resident | on | 4.894 (-1.04%) | 0.047 (-10.68%) | 0.576 (-18.46%) | 29 | 10 | 17947 |
| native | off | 4.969 | 0.053 | 0.724 | 31 | 12 | 19804 |
| native | baseline | 4.968 (-0.12%) | 0.053 (-1.47%) | 0.721 (-0.54%) | 31 | 12 | 19804 |
| native | folding | 4.958 (-0.40%) | 0.053 (-0.31%) | 0.723 (-1.06%) | 31 | 12 | 19804 |
| native | tagging | 4.963 (-0.49%) | 0.053 (-2.62%) | 0.709 (-3.18%) | 31 | 11 | 19591 |
| native | capacity | 4.941 (-0.39%) | 0.053 (-0.64%) | 0.716 (-0.64%) | 31 | 12 | 19804 |
| native | history | 4.920 (-0.85%) | 0.048 (-9.00%) | 0.603 (-16.55%) | 29 | 11 | 18160 |
| native | staging | 4.968 (-0.32%) | 0.053 (-0.72%) | 0.721 (-0.05%) | 31 | 12 | 19804 |
| native | lanes | 4.949 (-0.12%) | 0.053 (+1.53%) | 0.715 (+0.08%) | 31 | 12 | 19804 |
| native | on | 4.907 (-1.37%) | 0.047 (-12.06%) | 0.582 (-19.01%) | 29 | 10 | 17947 |
| gpu | off | 5.593 | 0.082 | 0.920 | 31 | 12 | 19804 |
| gpu | baseline | 6.757 (+21.76%) | 0.086 (+4.53%) | 1.035 (+15.23%) | 31 | 12 | 19804 |
| gpu | folding | 6.748 (-0.32%) | 0.084 (-3.00%) | 1.019 (-2.41%) | 31 | 12 | 19804 |
| gpu | tagging | 7.526 (+12.08%) | 0.092 (+3.14%) | 1.064 (+2.52%) | 31 | 11 | 19591 |
| gpu | capacity | 6.840 (+1.22%) | 0.082 (-4.29%) | 1.003 (-3.02%) | 31 | 12 | 19804 |
| gpu | history | 6.750 (-1.13%) | 0.081 (-8.72%) | 0.886 (-16.48%) | 29 | 11 | 18160 |
| gpu | staging | 6.791 (+0.07%) | 0.085 (-0.50%) | 1.018 (-2.33%) | 31 | 12 | 19804 |
| gpu | lanes | 5.295 (-20.99%) | 0.067 (-21.13%) | 0.808 (-22.48%) | 31 | 12 | 19804 |
| gpu | on | 5.324 (-4.64%) | 0.060 (-27.64%) | 0.663 (-27.87%) | 29 | 10 | 17947 |

</details>
