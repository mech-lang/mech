# Draft 16 composition and synchronous EKF measurements

The starting revision was `5b69fac79b4f49b1f8d65d9054eaec4c1b91e419`.
The first comparison used the same source in fresh runtimes on the resident
CPU. It exercised `Optimizations::NONE` and `Optimizations::ALL`. Successful
programs ran from source, from a compiled artifact and from decoded bytecode.
A compiler error ends that case before an artifact exists. Neither the
diagnostic nor the failing phase depended on optimization in these probes.

## Observed results

| Program and control | Starting revision | Revised behavior |
| --- | --- | --- |
| `v := 2.0`, `p<f64?> := v`, `x<i64?> := p` | Present `2i64` | Present `2i64` |
| Same declarations after `d<m> := 1` | Checker rejected binding `x` with expected `Option(I64)` and actual `Option(F64)` | Present `2i64` |
| N-body `dx := x[left] - x[right]` | Ran | Same trajectory |
| Introduce `xl := x[left]`, then `dx := xl - x[right]` | Graph lowering reported `unknown scalar left` | Same 45-lane AU difference and trajectory |
| Declare `xl<[au]:1,45>` explicitly | Ran | Same trajectory |
| Inline subtraction of `[4 6]` and `[1 2]` in meters | `[3 4]` | `[3 4]` with meter identity |
| Extract `difference(a, b)` in the two-lane and 45-lane examples | Graph lowering reported `a matrix result outside the checked row operations` | Same two-lane result and orbit trajectory |
| Add `sanity! := true` before `separated!` in the EKF | Graph lowering reported `expected a scalar comparison` | Unchanged pose and covariance |
| Name the comparison before the invariant | Graph lowering reported `unknown numeric operation >` | The Boolean local and the direct comparison have the same failure point |
| Write a two-lane gather difference to a retained row | Artifact construction reported `SameShapeSchemaMismatch` for both inline and explicitly annotated operands | `[-2 -1]` as a 1 × 2 row |

The [option tests](../../../src/runtime/tests/support/composable_options.rs)
also cover absent, fractional, returned, replaced and scaled payloads. A
known `2.5` fails during compilation. On the live path the first valid turn
stores 2. Two attempts to add 0.5 fail before publication. Replacing the
increment with 1 then commits 3. The test verifies both presence and payload
after each step. Incompatible dimensions still fail on an absent input.

The [row tests](../../../src/runtime/tests/support/composable_rows.rs)
exercise nested calls, direct selection of a returned row, a named column,
the same generic helper at two representations, units and widths, and a
size-only specialization. An unranked parameter must not hide known physical
axes. Returning a 1 × 2 row or a 3 × 1 column as 1 × 3 now fails compilation
with `shape-mismatch`. Both mismatches reached publication in an intermediate
build during this work. An independent pair of filtered rows also exposed a
missing width check. After a mask update reduces just one width to 2, a
shared width binder for both rows fails even when the body only uses the
first argument. Both failed turns leave the prior row intact.

## What owns a decision

* The symbolic checking pass records destination kinds, conversion sites,
  selected operands and results, binary plans and call obligations on the
  concrete specialization. Folding a particular call cannot overwrite that
  record. A width-only substitution can require its own body.
* The shared value builder handles declarations, tick locals and inlined
  helper bodies. It evaluates arguments in the caller scope once, binds the
  resulting edges in the callee scope and applies each receiving conversion
  at its boundary. It consumes the checked operator and comparison decisions.
  The old tick guesses based on binary and call syntax and the special
  matrix helper body matcher were removed.
* For an existing option, a present payload follows the destination's
  checked conversion. Ordinary structural stores use the resident option
  conversion. A change of scale, a refinement or a narrowing float uses
  selected control so absence never evaluates that payload calculation.
* The graph maps checked gather axes to real resident layouts. A linear
  selection can produce a column. The builder preserves or restores the
  promised row axes. A live population comes from the actual selected edge.
  A constraint at document scope protects publication. Within a control
  block an assertion belongs to the executing path.
* The resident planner admits a local crossing a deferred send only when
  the consuming activations run on the same trigger inputs. This includes
  readers through a pure projection. Existing dependency ordering, staging,
  commit and delivery remain in force. There is no new executable node,
  public type switch or bytecode version.

The [delivery test](../../../src/runtime/tests/support/writer_parity.rs)
uses a counting output provider. Each rejected turn stages exactly the first
send, fails the lexical invariant and attempts zero subsequent divisions.
After two failures the distance remains 10 m and the delivered text remains
`x` followed by `done` once. A successful retry stores 5 m and delivers the
two lines once more. The test covers a local defined before the first send,
a named Boolean, direct comparisons and a Boolean helper. A statically false
invariant is rejected at compilation with its label.

## Physics controls

The [orbit control](../../../src/runtime/tests/support/orbit_comparison.rs)
initializes ten bodies independently. It checks all 60 components after
each of three turns and compares complete trajectories across the scalar
and four array forms. The tests verify all 45 pair indices. A
[separate output test](../../../src/runtime/tests/draft16_graph.rs)
publishes the gathered local, checks each lane and its 1 × 45 axes, and
compares the decoded unit key against length to the first power with
scale 149,597,870,700. A separate
resident CPU test fails after the ordered velocity updates and before
drift, checks both failed attempts against the committed state and then
recovers. A smaller live selector test exercises failed gathers and retry
on every executor.

The [EKF driver](../../../src/runtime/tests/support/ekf_trace.rs) reuses the
[demo](../../../examples/draft16/ekf.mec) state and step. It locates and
checks the adapter declarations using parsed statements. The step no longer
depends on a particular comment. The live adapter submits exactly one
finite binary64 value per path in a single authorized packet.

| Path | Quantity |
| --- | --- |
| `speed` | m/s |
| `yaw` | rad/s |
| `distance` | m |
| `bearing` | rad |
| `east` and `north` | m, landmark coordinates |

The suite omits each path in turn after a committed first frame. The driver
rejects these packets before ingress. This is a contract of the example
driver. Ordinary held observations in the runtime retain their existing
semantics. The 4,096 frames come from the deterministic synthetic fixture.

Invalid geometry, singular innovation covariance and a negative posterior
variance abort after 4, 12 and 18 attempted divisions respectively. Two
attempts preserve the previous sample index and all pose and covariance
bits. The live geometry test proceeds to a valid frame. The default timeout
is unchanged. Only the hardware conformance harness allows a 60 s turn.

The fixed initial covariance is positive definite. The three posterior
checks guarantee positive diagonal entries and the six stored components
preserve symmetry. Setting the initial `pxy` to 1.01 m² passed those checks
but gave a posterior xy principal minor of about −0.01050135 m⁴ in an
independent calculation. This implementation does not certify an arbitrary
restored covariance. Admitting one requires validating the prior and a
scale-aware positive-semidefinite check with an explicit tolerance.

## Independent numerical comparison

The named review script was unavailable in this checkout. A separate local
calculation used Python 3.14 and NumPy 2.5.5. It verified the fixture
digest, followed the scalar EKF equations in source order and compared all
49,152 components against an independent matrix Joseph update using a
linear solve. Maximum absolute error was 2.49 × 10⁻¹⁴. The final state
differed from the frozen manifest by at most 1.43 × 10⁻¹⁴. The scalar
trajectories before and after the adapter change were bit identical.
The minimum eigenvalue check passed for every reference posterior in
this trace. A NumPy gather and repeated-index scatter compared against
the repository's scalar orbit control at a 0.01 year step differed by at
most 4.45 × 10⁻¹⁶ over three turns. These comparisons concern the formulas.
Production graph observations are reported separately.

## Execution matrix

I checked the operation and dispatch counts for 240 short runs.
Each row below uses both optimization settings and three fresh loads per
setting. The same tests check the result against independent values as well
as comparing routes. The bytecode loader receives only the encoded program.
The interpreter, resident, native JIT and Metal designations describe the
eligible numeric operations in the existing resident graph. Provider work,
control flow, publication and noneligible operations stay on the host.

| Executor | Direct execution | Long trace |
| --- | --- | --- |
| Interpreter | Host scalar operations | 4,096 frames per load |
| Resident CPU | Resident kernels | 4,096 frames per load |
| Native JIT | Cranelift kernels | 4,096 frames per load |
| Apple M3 Metal | Synchronous hardware dispatch for the short cases | Hardware batch replay of the recorded arithmetic with live operand checks during playback |

The full CPU and JIT traces and Metal playback each agreed with the Rust
matrix control within 1.78 × 10⁻¹⁴ maximum absolute error. The direct
hardware cases include four live trace frames per load, the six-step
demo, the invalid-state fixtures, optional and row conversions, and guard
and delivery tests. In batch replay each optimization setting checks
3,502,428 eligible lanes across three loads. This result does not establish
synchronous full-trace latency.

Across the three-turn orbit runs, each array form processes 3,420 eligible
lanes. On Metal the same array program drops from 3,420 dispatches and
readbacks to 90 with optimization enabled, a factor of 38. The scalar
source uses 5,040. Comparing 5,040 to 90 also changes the program. The
maximum difference against the independent Rust control was 8.89 × 10⁻¹⁶
or smaller. All 60 components agreed across the five program forms at
each measured turn.

## Single-filter latency

The [400 samples](draft16-filter-latency.csv) are from a separate release
run on an Apple M3 after the build and other suites finished. Each executor
loaded optimized bytecode, processed four warm-up frames, then measured
frames 5 through 104. Each duration covers validation of the six inputs,
ingress and the synchronous turn through publication. The independent
control, result inspection and assertions are outside the timer. The table
uses nearest ranks in milliseconds and counts samples above the 50 ms
model period. These samples do not establish a real-time guarantee.

| Executor | p50 | p95 | p99 | Maximum | Misses of 100 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Interpreter | 3.685 | 3.805 | 4.807 | 7.340 | 0 |
| Resident CPU | 2.252 | 2.259 | 2.264 | 2.266 | 0 |
| Native JIT | 2.226 | 2.234 | 2.242 | 2.244 | 0 |
| Apple M3 Metal | 1,074.426 | 1,086.404 | 1,109.045 | 1,114.701 | 100 |

Use resident CPU or the native JIT for one filter on this machine.
The synchronous Metal path completed 29,640 dispatches and readbacks
over 104 frames including warm-up. It still synchronizes 285 times per
frame. The current primitive interface returns host values after each
operation. Keeping intermediate values on device requires a plan for
dependent operations that respects assertion boundaries, the first
failing lane and publication order. That optimization remains open.

## Reproduction

Use the [local commands](draft16-composition.md#local-commands) for the
core `no_std` check, syntax, core, compiler-only engine, full engine and
runtime tests. The [previous physics runbook](draft16-physics.md#reproduction)
gives the fixture and hosted artifact commands. The two separate long
runs below avoid measuring latency during bulk verification. Run the last
command by itself after other jobs finish.

```sh
export MECH_REQUIRE_GPU=1
cargo test --locked --offline --release -p mech-gpu --no-default-features \
  --features gps-imu --test draft16_conformance -- --test-threads=1 --nocapture
cargo test --locked --offline --release -p mech-gpu --no-default-features \
  --features gps-imu --test draft16_conformance -- --ignored --skip full_trace_gpu \
  --skip single_filter_latency --test-threads=2 --nocapture
cargo test --locked --offline --release -p mech-gpu --no-default-features \
  --features gps-imu --test draft16_conformance -- --ignored --exact \
  single_filter_latency --test-threads=1 --nocapture
```

## Local gates and remaining work

The compiler and hardware suite are at `dfef6e7cd1`. Commit `a4bc20b38b`
adds the runtime test for the 45-element output. The results are from
the local Apple M3 checkout. The final documentation commit contains
only the report, status updates and timing samples.

| Gate | Result |
| --- | --- |
| `mech-core` without std | Check passed |
| Syntax and core | 603 syntax and 474 core tests passed |
| Engine without default features, `full_compiler` | 508 passed |
| Engine with resident artifacts and serialization | 1,194 passed, including a projected local with two readers on different triggers |
| Runtime | 895 unit, 18 graph and 69 source acceptance tests passed. One manual phase profiler was ignored |
| Hardware-required release conformance | Seven regular tests, four long trace tests and the separate latency test passed. The direct 4,096-frame GPU test was excluded |
| Same-binary native suite | 64 passed, 10 failed and two ignored |

The ten failing names match both the
[PR base](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607946)
and the [reviewed revision](https://github.com/mech-lang/mech/actions/runs/52174515678/job/161337307364).
Seven report the same source diagnostic categories across the three runs.
Three concern function arguments, two local kinds and two range endpoints.
Two more tests report equality assertions. The generated launcher test
fails locally on an absent value. Matching names alone cannot establish
that all causes match. This comparison does not classify unrelated CI
jobs or qualify standalone AOT.

PR #1030 remains in draft. Live filtering as an activation-local
comprehension stored directly into a fixed retained row still encountered
`UnsupportedControlLayout` at resident admission in a separate exploratory
probe. The passing width tests use reactive filter outputs. General size
equations, per-lane mixed-scale conversions, rational matrix division and
scatter requiring a change of representation remain limited. See the
[release list](draft16-follow-up.md#remaining-integration-work) for partial
affine moves, effectful callback composition, durable recovery and readable
semantic schemas. Standalone AOT for the physics models and GPS/IMU, and
a synchronous 4,096-frame Metal run, remain unqualified.
