# Draft 16 physics and optional stores

The starting revision was `14f52c001d` on `codex/type-system-draft16`.
`7f58262691` fixed optional arithmetic and replacement. `0bec982a93`
added driven observations and the EKF checks. `77a8abcff7` lowered the
array program. `826702ff33` added long-trace device verification.
`14e7179ef1` changed formatting and `879078c3ba` split the native
activation and static rejection tests.
The tests use the resident graph and coordinator. Source, compiled object
and decoded bytecode each start with a fresh runtime. The bytecode route
loads only encoded bytes. The test repeats with `Optimizations::NONE`
and `Optimizations::ALL`.

## Optional destinations

I ran each probe independently, both alone and after `d<m> := 1`.
The unprefixed program already gave the required answer on all six
route and optimization combinations. The prefixed programs exposed the
following differences. Compilation failures occurred before artifact
construction, so those cases had no decoded run on the starting revision.

| Probe | Prefixed program at 14f52c001d | Both programs after repair, all six configurations |
| --- | --- | --- |
| `x<i64?> := 9007199254740993 + 0` | Present 9007199254740992 | Present 9007199254740993 |
| `y<u32?> := 5 / 2` | Rejected a fractional store | Present 2 |
| `p<i64?> := 7`, `~x<i64?> := 0`, `x = p`, `x` | Unknown scalar `p` in graph construction | Present 7 |
| Same replacement inside `~> tick` | Unknown scalar `p` | Present 0 before the tick and present 7 after it |
| Use `p<i64?> := _` for either replacement | Unsupported empty literal | Absent after the replacement |
| `+> math` and `x := math/tan(0f64)` | Unknown function | Positive binary64 zero |

The [shared cases](../../../src/runtime/tests/support/draft16_parity.rs)
inspect the presence flag and exact payload variant. A directly received
binary operation can use the payload representation. A nested operation
starts its own decision, and a typed operand still directs promotion.
Thus `5 / 2 * 2` stores 5 in an optional u32 while `5u32 / 2 * 2`
stores 4. Arithmetic on an optional operand remains a type error.
Replacement and initialization now share one conversion, including
forwarding an already optional value without adding another wrapper.

## EKF, failure boundaries and reference

The [demo](../../../examples/draft16/ekf.mec) cycles through three
deterministic synthetic frames. The [streaming test](../../../src/runtime/tests/support/ekf_trace.rs)
reuses its equations with an authorized input driver. Each packet supplies
speed, yaw rate, range, bearing and both landmark coordinates together.
The [frozen 4,096-frame fixture](../../../tests/fixtures/resident-ekf/README.md)
provides the first four fields. A valid landmark is (25 m, −10 m).

The test first tries (2.0041533385273316 m, 1.0006276401563892 m)
twice. Both attempts fail the squared-distance guard before division.
The sample index, three pose coordinates and six stored covariance entries
stay at their initial values and no effects are staged. The next packet
retries frame one with valid geometry. Separate tests force a singular
innovation covariance and a nonpositive posterior diagonal. The program
checks `q > 1e-12 m²`, `|det(S)| > 1e-12 m² rad²` and all three
positive diagonals. Existing finite checks protect arithmetic results.
The six independent covariance values represent the symmetric matrix.

For each accepted frame the test compares three pose components and nine
covariance entries to the independent matrix update in `ResidentEkfBatch`.
It also checks the final state against the frozen manifest. Each comparison
requires absolute error at most `1e-10 + 1e-10 × |reference|`. These
tolerances never decide whether an invalid turn may publish. The final
pose is approximately (18.169827259 m, 4.339708695 m, 0.255721937 rad).

## Execution matrix

Each row covers source, in-memory artifact and decoded bytecode, each with
optimizations disabled and enabled. The model, authorization, catalog math,
sampling and publication run in the existing resident coordinator. The four
executor names describe dispatch for eligible binary arithmetic. No program
in this matrix is a standalone executable.

| Numeric execution | Frames per configuration | Qualification |
| --- | ---: | --- |
| Interpreter | 4,096 | Live input packets, host arithmetic |
| Resident CPU | 4,096 | Live input packets, resident kernels |
| Native Cranelift JIT | 4,096 | Live input packets, native arithmetic |
| Apple M3 Metal, synchronous | 4 | Live input packets plus the separate six-turn cycling demo |
| Apple M3 Metal, batched differential | 4,096 | Hardware results replayed with bitwise operand verification |

For a full valid run the coordinator evaluates 1,167,360 eligible lanes
(348,160 additions, 106,496 subtractions, 638,976 multiplications and
73,728 divisions). There are 49,152 reference comparisons per configuration.
The direct CPU paths all reached a maximum absolute error of
`1.7763568394002505e-14`. The four-frame hardware prefix reached
`2.220446049250313e-16`. The synchronous hardware tests use a 60-second
per-turn conformance timeout. Host defaults are unchanged.

[Device differential test](../../../hosts/gpu/tests/support/trace_batch.rs)
first records the ordered live arithmetic inputs and CPU answers. It groups
the independent operand pairs by operation into batches of at most 16,384.
The GPU computes each result. The test compares every returned bit with the
CPU result, then starts fresh runtimes and supplies the actual hardware
results only after checking the operation and both operand bit patterns.
Any changed control flow, missing lane or unused result fails the test.
There is no CPU fallback in playback. The 4,096-frame synchronous GPU test
is a separate, unrun test. Batched playback provides no evidence of live
latency at the 50 ms model timestep.

The two invalid prefixes add 58 lanes each on each route. That gives
3,502,428 actual hardware lane comparisons in 216 dispatches and 216
readbacks per optimization mode. All bits agreed. Replay reached the same
maximum absolute error as direct CPU execution on every route.

[Trace observations](draft16-ekf-trace.csv) list accepted frames only.
`resident-capture` and `gpu-batch-replay` are the separate record and
playback phases. Their elapsed times exclude device processing between
them. The hardware step across all three routes took the following
measured times for submission through completion and for fetching results.

| Optimization | Lanes including failing prefixes | Dispatches | Dispatch ms | Readbacks | Readback ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Off | 3,502,428 | 216 | 1,240.356 | 216 | 413.300 |
| On | 3,502,428 | 216 | 345.835 | 216 | 341.211 |

Here off and on describe compiler and executor optimization settings.
The differential harness grouped independent operand pairs in both runs.

## Array versus scalar orbits

The [array integrator](../../../examples/draft16/n-body-arrays.mec)
shares a fixed `bodies(*T)` shape across positions, velocities and
gravitational parameters. The program builds the 45 pairs once from
`1..=10` with the catalog's `combinatorics/n-choose-k`. The checker
uses the resident cardinality calculation and keeps both result axes.
Row and column selection, gather, range and ordered scatter lower to
the existing graph operations. Both ordinary and typed assignments now
use the same indexed compound update. Matrix compounds require a checked
lane plan compatible with the indexed kernel. Plans requiring a separate
scale or rounding operation at each repeated index are still unsupported.

The three axis differences are each gathered once. The squared length
reduces in x, y, z order. The square root takes a dimensionless ratio,
then the code restores AU explicitly. The right endpoints receive their
earlier neighbors first. The left endpoints then receive later neighbors.
This preserves the order of the [scalar trajectory](../../../examples/draft16/n-body.mec).
Drift uses the complete working velocity.

The [independent control](../../../src/runtime/tests/support/orbit_comparison.rs)
starts from the original ephemeris and computes inverse-cube factors with
`r².powf(-1.5)`. It compares all 60 coordinates and velocities initially
and after every one of three turns. The array and scalar states agreed
exactly and their largest absolute difference from the independent control
was `8.881784197001252e-16`. The test also enumerates all index pairs
independently. A forced assertion after the velocity updates and before
drift preserves the last accepted state across two attempts. A live
selector test checks repeated contributions, replaces an index with 3 in
a row of width 2, then checks the index diagnostic and retained value on
two attempts. Separate tests reject invalid dimensions and static indices.

### Dispatch accounting

In three turns the scalar program issued 5,040 eligible arithmetic
operations. The array program issued 90 graph calls covering 3,420
arithmetic lanes. The interpreter evaluated those lanes on the CPU.
Resident kernels, the JIT and Metal dispatched 3,420 individual kernels
with batching off and 90 with batching on. This is a 38-fold reduction
for the **same array source**. The optimized array version uses
one dispatch for every 56 in the optimized scalar version. The graph still
executes all 810 scatter contributions in occurrence order in the
resident indexed kernel. These counts exclude those contributions,
selection, square roots, unit conversion and publication. They count
addition, subtraction, multiplication and division handled by the numeric
executor.

The [raw samples](draft16-physics.csv) are from a locked release test on
an Apple M3. Each entry covers three orbit turns or six demo EKF turns.
The table uses the median of the three load routes in milliseconds for
each column. Wall time starts after activation and includes snapshot reads
and assertions. Metal dispatch time includes waiting for submitted work.
Readback time measures the subsequent result fetch. Buffer preparation and
host work also contribute to wall time. Other builds and tests ran on this
machine during collection. Use the dispatch counts to compare work. The
timings are observations from a conformance run.

| Orbits | Optimization | Interpreter ms | Resident ms | Cranelift ms | Metal ms | Metal dispatches | Readbacks | Dispatch ms | Readback ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| scalar | off | 88.382 | 50.869 | 36.457 | 44692.872 | 5040 | 5040 | 20933.599 | 9805.476 |
| scalar | on | 82.432 | 52.342 | 34.237 | 17213.990 | 5040 | 5040 | 8302.607 | 8110.711 |
| arrays | off | 29.665 | 2.069 | 2.146 | 35454.052 | 3420 | 3420 | 16630.503 | 6102.547 |
| arrays | on | 28.431 | 1.885 | 1.581 | 380.435 | 90 | 90 | 161.334 | 160.399 |

The optimized six-turn EKF demo still issued 1,710 individual Metal
dispatches and 1,710 readbacks per route. The median run took 5,466 ms,
about 911 ms per step including the test harness. This exceeds the model's
50 ms timestep. Array batching improves the orbit calculation. The EKF
still needs work to reduce synchronous scalar traffic.

## Reproduction

Run from the repository root with the locked Rust toolchain. The hardware
test requires an actual adapter. The second invocation runs the long CPU
and device differential cases explicitly.

```sh
python3 scripts/generate-resident-ekf-fixture.py --check
MECH_REQUIRE_GPU=1 cargo test --locked --offline --release -p mech-gpu \
  --no-default-features --features gps-imu --test draft16_conformance \
  -- --test-threads=1 --nocapture
MECH_REQUIRE_GPU=1 cargo test --locked --offline --release -p mech-gpu \
  --no-default-features --features gps-imu --test draft16_conformance \
  -- --ignored --skip full_trace_gpu --test-threads=2 --nocapture
cargo test --locked --offline -p mech-runtime --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --lib --test source_acceptance --test draft16_graph -- --test-threads=2
cargo test --locked --offline -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib \
  -p mech-syntax -p mech-gpu --no-default-features \
  --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy \
  --test canonical_hosted_artifact -- --test-threads=1
```

The [existing runbook](draft16-composition.md#local-commands) also covers
the core `no_std` check, syntax, core and separate compiler-only and
full engine invocations. The debug profiles used `CARGO_INCREMENTAL=0`,
`CARGO_PROFILE_TEST_DEBUG=0` and `CARGO_PROFILE_DEV_DEBUG=0`, with a
separate `target/graph-tests` directory for runtime and hosted tests.

### Local results

| Suite | Result |
| --- | --- |
| Fixture generator | `--check` verified the frozen inputs and manifest |
| Core | `no_std` check passed and 474 tests passed with full features |
| Syntax | 603 passed |
| Compiler-only engine | 508 passed |
| Full resident engine | 1,193 passed |
| Runtime | 895 library, 18 graph and 69 source acceptance tests passed. One manual profiling test was ignored. |
| Hardware-required release suite | Eight regular tests passed. Four long tests ran explicitly and passed. The remaining synchronous 4,096-turn Metal test was excluded. |
| Demo | The array and three-frame programs reproduced [the documented positions](../type-system-draft16.md#step-the-physical-examples). |

## CI comparison

I compared the [base same-binary job](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607946)
with the [reviewed PR job](https://github.com/mech-lang/mech/actions/runs/52151977719/job/161264964634).
All ten original failures recur with the same leading diagnostics. These
cover three function argument mismatches, two local-kind mismatches, two
range endpoint errors, two count assertions and one launcher lookup.
Seven additional failures all reach `source-semantics/zero-divisor` on
the same literal in the native activation fixture. The revised test checks
that literal during compilation. The activation test uses the length of
an empty string to exercise a closed failing computation before capture.
No compiler arithmetic rule was relaxed.

The local same-binary run passed 64 tests, including all seven previously
blocked by the fixture and the new compile-time test. Two opt-in process
tests were ignored. The ten remaining failures match the ten base test
names and leading failure categories. This comparison uses historical CI
for the base and does not establish the cause of each failure. Checkout,
repository-wide formatting, dependency and policy jobs are outside this
comparison.

## Remaining work

The [open integration list](draft16-follow-up.md#remaining-integration-work)
still includes partial affine moves with remainders, general shape equations,
broader composition of effectful callbacks, durable provider recovery and
human-readable unit and nominal schemas. This run uses the coordinator for
both physical models. Standalone AOT for the physics and GPS/IMU programs
and continuous full-trace Metal performance remain unqualified. These
changes add no wire format or new execution mode. PR #1030 remains a draft.
