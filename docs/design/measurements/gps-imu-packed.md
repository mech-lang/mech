# Compiled unsigned filters in the GPS/IMU graph

26 December 2026 · Apple M3 · [Graph data](gps-imu-packed-apple-m3.csv) · [Resident reference data](gps-imu-reference-resident-apple-m3.csv)

**Adding the packed loop to the six existing passes lowered median
resident CPU time from 76.940 ms to 1.037 ms per twelve-event replay.**
The median paired speedup was 74.4×. The graph visited all 6,493 readings,
including the failed prefix. Its allocation requests fell from 1,614,553 to
20,406. All 5,808 timed attempts agreed with the oracle, including 484
deliberate aborts. Draft 16 was opt-in for this measurement.

## Isolating the loop

Both `prior` and `on` use all six previous passes and the same optimized
numeric kernels. The decoded graph has 35 nodes, 10 constants and 20,251
encoded bytes in both modes. The only switch in this comparison selects
the physical implementation of eligible comprehensions. Time columns are
medians in milliseconds. Changes use paired ratios, with the middle 50%
in brackets.

| Backend | Prior ms | On ms | Paired change % | Faster pairs | Requests prior → on | Requested bytes prior → on |
|---|---:|---:|---:|---:|---:|---:|
| interpreter | 76.772 | 1.167 | -98.48 [-98.49, -98.48] | 11/11 | 1,614,740 → 20,593 | 273,934,426 → 3,014,014 |
| resident | 76.940 | 1.037 | -98.66 [-98.66, -98.65] | 11/11 | 1,614,553 → 20,406 | 273,929,906 → 3,009,494 |
| native | 76.797 | 1.029 | -98.65 [-98.66, -98.65] | 11/11 | 1,614,555 → 20,408 | 273,929,946 → 3,009,534 |
| gpu | 164.534 | 94.369 | -42.68 [-42.78, -42.36] | 11/11 | 1,616,259 → 22,112 | 274,198,990 → 3,278,578 |

## Where the allocations went

The earlier review identified six packets of 1,080 readings that dominated
the replay. The new control reproduces that finding. Summed across all
11 resident rounds, those packets accounted for 99.21% of time and 99.34%
of requested bytes with the earlier passes. With the loop enabled the
shares fell to 58.71% and 60.28%. The empty GPS event and the IMU-only
events barely changed.

The three GPS-only packets accepting 0, 540 and 1,080 readings each made
**1,828 allocation requests for 287,403 bytes** with the packed loop.
The previous path issued 118,590, 229,832 and 341,071 requests respectively.
That eliminates the observed per-visited and per-accepted growth at this
width. The remaining requests include acquisition, validation, state
publication and delivery. The loop itself reserved one output buffer
for each of the nine nonempty inputs and never grew it.

These event medians cover the full resident turn. The byte columns count
requested allocation traffic. The event names match the raw CSV.

| Resident event | Previous passes ms | Packed ms | Requests before | Requests after | Bytes before | Bytes after |
|---|---:|---:|---:|---:|---:|---:|
| imu-only | 0.025 | 0.024 | 496 | 496 | 49,384 | 49,384 |
| gps-empty | 0.094 | 0.093 | 1,842 | 1,823 | 277,643 | 276,603 |
| gps-none | 7.228 | 0.093 | 118,590 | 1,828 | 24,024,357 | 287,403 |
| gps-alternating | 11.411 | 0.094 | 229,832 | 1,828 | 40,037,517 | 287,403 |
| both-inverse | 11.431 | 0.114 | 230,286 | 2,282 | 40,082,312 | 332,198 |
| gps-full | 15.373 | 0.095 | 341,071 | 1,828 | 55,981,557 | 287,403 |
| both-full | 15.427 | 0.115 | 341,525 | 2,282 | 56,026,352 | 332,198 |
| gps-peak | 15.413 | 0.095 | 341,071 | 1,828 | 55,981,557 | 287,403 |
| both-abort | 0.145 | 0.081 | 2,887 | 1,605 | 436,650 | 222,034 |
| both-retry | 0.176 | 0.112 | 3,564 | 2,282 | 536,064 | 321,448 |
| imu-held | 0.025 | 0.025 | 496 | 496 | 49,384 | 49,384 |
| gps-short | 0.142 | 0.093 | 2,893 | 1,828 | 447,129 | 276,633 |

## All switches off and on

Here `off` also disables optimized numeric kernels and all six previous
passes. Each row uses 11 paired rounds. Times cover all 12 events.

| Numeric executor | Off ms | On ms | Paired change | Faster pairs | Requested MiB off → on |
|---|---:|---:|---:|---:|---:|
| Interpreter | 104.930 | 1.167 | -98.9% | 11/11 | 481.428 → 2.874 |
| Resident CPU | 105.088 | 1.037 | -99.0% | 11/11 | 481.423 → 2.870 |
| Native JIT | 104.889 | 1.029 | -99.0% | 11/11 | 481.423 → 2.870 |
| GPU (Metal) | 469.887 | 94.369 | -79.5% | 11/11 | 517.917 → 3.127 |

## One change at a time

The release build, workload and admission checks stay fixed. The kernel
policy row compares `baseline` with `off`. Each following row adds exactly
one pass to `baseline`, including `packed` with the unit multiplication
still present and explicit capacity reservation disabled. Values are median
paired changes per complete trace. Negative values mean less time or fewer
requests. These effects interact, so adding the percentages would be
misleading.

| Single change | Interpreter | Resident CPU | Native JIT | GPU (Metal) | Δ requests on resident CPU | Δ requested bytes on resident CPU |
|---|---:|---:|---:|---:|---:|---:|
| Kernel policy | -0.1% | -0.1% | 0.0% | -31.7% | +0 | +0 |
| Folding | 0.0% | +0.0% | 0.0% | -0.2% | +0 | +0 |
| Tagging | -26.4% | -26.3% | -26.5% | -7.2% | -463,243 | -99,456,828 |
| Capacity | 0.0% | -0.1% | -0.3% | -0.3% | -3,371 | -130,152,230 |
| History | 0.0% | +0.2% | -0.2% | 0.0% | -8,732 | -1,261,088 |
| Staging | 0.0% | +0.2% | -0.1% | 0.0% | -11 | -3,696 |
| Lanes | -0.1% | +0.2% | -0.1% | -40.1% | -18 | +432 |
| Packed | -98.5% | -98.6% | -98.6% | -29.2% | -2,060,697 | -500,510,234 |

- **Kernel policy** controls the numeric executor. Metal session reuse
  helped substantially. The interpreter provides a noise control because
  it has no separate kernel policy.
- **Folding** reuses checked initializers during compilation. Both
  alternatives encode constants. Resident median compile times were
  4.986 ms and 4.983 ms, with negligible change to the turns.
- **Tagging** removes 4,329 checked products by one. With the generic
  builder this avoids a scalar call for every accepted element.
- **Capacity** alone removed 4,329 growths and 2,039,049 occupied slots
  at growth on the generic path. It saved 124.12 MiB of requested bytes
  on resident CPU, with little timing change.
- **History** forwards the two checked snapshot shifts without packing
  and selecting each one. This removed two graph nodes. **Staging** reuses
  the effect vector under the installed one-write contract. Both saved
  requests, with no clear end-to-end CPU timing win.
- **Lanes** batched the three homogeneous IMU components. The number of
  attempted arithmetic batches fell from 64 to 28 and completed device
  calls from 63 to 27. All 63 successful result lanes were computed.
  Metal benefited most. Its many small synchronous submissions still
  dominate this workload.
- **Packed** alone reduced resident time from 105.066 to 1.453 ms.
  With capacity reservation off, the buffer grew 51 times over the trace.
  With all passes on it grew zero times. The loop removes the per-element
  draft, local snapshot and scalar dispatch machinery from the hot path.

## Reference comparison

The [first graph report](gps-imu-graph.md) measured 75.98 ms on resident
CPU and the [historical reference report](gps-imu.md) measured 35.93 ms.
A fresh [reference evaluator run](gps-imu-reference-resident-apple-m3.csv)
at this revision measured 23.17 ms with its passes enabled, across nine
rotated rounds. The current graph with the generic builder took 76.940 ms,
and the packed graph took 1.037 ms. The reference uses a different host
and allocation model. The matched `prior` and `on` graph comparison
isolates the filter change.

## How the resident loop works

The [same Mech program](../../../examples/draft16/gps-imu.mec) imports
[relay](../../../examples/draft16/relay.mec). The GPS handler reads a row,
shifts the two previous committed rows, computes a new row, counts points,
stages a status line and divides by elapsed time. The IMU handler integrates
three acceleration components. Combined packets run both handlers in order.

```mech
current = [r * 1<mm_u16> | r <- raw, r <= 30000u16]
```

The compiler checks the unit product before erasing the multiply by one.
The bytecode still contains an ordinary comprehension. During activation,
the [planner](../../../src/engine/src/resident/general/packed_filter.rs)
checks the bound kernel witnesses, local data flow, physical element kind
and complete sequence of steps. It accepts one unsigned row generator, one
literal comparison in either order and an optional checked product of the
accepted element by a literal. The selection logic has no dependency on
the sensor, threshold or status function. Other operations, layouts and
unverified kernels use ordinary collection execution.

The loop borrows contiguous input. A guard can discard an element and
each surviving element yields once, so the current width bounds the output.
With reservation enabled, one fallible allocation holds the entire output
payload of each nonempty input. With reservation disabled, the same loop
grows the buffer geometrically. The multiplication runs only after the
predicate and checks overflow in the destination width. The stored width is
the number of survivors. A 1,080-element input with zero survivors still
has width zero, even when the buffer has spare capacity.

[Resident admission](../../../src/engine/src/resident/general/comprehension_execution.rs)
charges traversal and maximum output storage along with the captures, old
publication, live locals and shape workspace. Explicit per-call limits and
compiler step quotas keep lexical execution. The existing publisher freezes
the buffer and commits the row with the rest of the turn. A pinned reader
continues to see the old value. The counts of reserved or occupied slots
describe logical work. They do not measure physical copies, peak memory or
resident set size.

## Correctness checks

- The [event lowerer](https://github.com/mech-lang/mech/blob/b6696d26cdbf2347134230a10408579b227936fd/src/engine/src/source_semantics/typed_events.rs)
  retains the u16 row unit through aliases, filter results and same-turn
  reads. It emits a checked ratio at a differently scaled store. The
  [resident check](../../../src/engine/src/resident/numeric/checked_boundary.rs)
  performs the product and quotient exactly. Fractional stores and overflow
  abort before publication. This path requires a positive scale ratio whose
  reduced numerator and denominator each fit u64.
- The ordinary artifact checks the finiteness of floating samples and
  arithmetic results. [Boundary tests](../../../hosts/gpu/src/bin/draft16_gps_imu/boundaries.rs)
  cover live reciprocal overflow on both signs, signed zero, a successful
  subnormal, a matrix overflow and retry. They run on source and decoded
  bytecode with the stock scheduler and again under each numeric executor.
- Each handler retains its checked provider requirements. Specialization
  fails if the graph cannot represent a grant, even when the installed
  callback has exactly the advertised write count. A one-write slot
  permitting both `line` and `audit` cannot be reduced to a single
  `line` grant. Changing the installed callback requires relinking.
- Every timed replay visits 6,493 readings and emits 4,329 candidates.
  The [oracle](../../../hosts/gpu/src/bin/draft16_gps_imu/common.rs)
  checks all three rows, point counts, velocity and rate bits, packet
  reads, pinned rows, staged actions and delivery. Eleven events commit.
  A simultaneous update fails after staging, preserves both sensors'
  previous state and delivers nothing. The retry commits once. Ten sends
  stage, nine deliver, and committed rows peak at 6,480 logical payload
  bytes. The failed prefix contributes to the measured work.

## Reproduction

Measured at [`b6696d26cd`](https://github.com/mech-lang/mech/commit/b6696d26cd)
on Apple M3, macOS 27.2.1 arm64, Rust 1.96.0-nightly (`ec818fda3`).
The device reported Apple M3 Metal. The [driver](../../../hosts/gpu/src/bin/draft16_gps_imu/graph_sensor.rs)
uses prebuilt in-memory packets. The graph runs the ordinary resident
scheduler, unsigned filter, history, integer operations and effect
coordinator on CPU in all four modes. The executor choice applies to
the f64 operations. Native uses Cranelift JIT and GPU uses synchronous
Metal dispatch. These measurements exclude hardware transport, whole-program
AOT and a device-resident sensor pipeline.

```sh
cargo build --release --locked -p mech-gpu --features gps-imu \
  --bin draft16-gps-imu
target/release/draft16-gps-imu --backend all --samples 11 > graph.csv
python3 scripts/summarize-gps-imu.py graph.csv
python3 scripts/summarize-gps-imu.py --backend resident docs/design/measurements/gps-imu-reference-resident-apple-m3.csv
```

The [graph harness](../../../hosts/gpu/src/bin/draft16_gps_imu/main.rs) checks
source first. Each timed instance compiles the source, encodes the graph,
loads the bytes, then warms once. A separate warmed instance measures
allocation requests, including reallocation requests. Time covers packet
admission through delivery or abort. Loading, oracle comparisons and printing
are outside that interval. Each round rotates the modes by one position.
The [analysis script](../../../scripts/summarize-gps-imu.py) checks the
complete matrix, graph layouts, event order, widths, dispatch counts,
effects, commits and replay consistency. It also reports interquartile
ranges and compilation, encoding and load timings.
