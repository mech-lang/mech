# Draft 16 size and call boundaries

PR #1030 remains a draft. The compiler changes and tests are in
`3168e3fb35`. The starting revision was
`63e30a030cc53e78af2c10af14600e8b4dd44330`. The patch attachment was
unavailable. The [seven cases](../../../src/runtime/tests/support/review_composition.rs)
and the [numerical checks](../../../scripts/check_draft16_physics.py)
were reconstructed from the written brief.

## First failure on the starting revision

The initial run selected seven tests, each with its successful control
first. All seven failed. A compiler error stopped that case before
activation. A failed test following an accepted turn stopped on the first
wrong publication. These first failures establish the starting behavior on
the unoptimized resident route. They do not stand in for unrun combinations.

| Case | Control | First observed failure | Required and repaired behavior |
| --- | --- | --- | --- |
| Fixed receiver | Unannotated `out` shrinks to `[1 3]` | Tick committed `[1 3]` to `:1,3` | Fail the tick twice with `LexicalIntegrity`. Preserve `[1 2 3]`. |
| Partial wildcard | `:1,*` shrinks | Tick committed `[1 3]` to `:*,3` | Fail twice and retain width 3. |
| Dependent return | Returning `b` with `other` permits width 2 | The same return promising `n` committed width 2 when `a` had width 3 | Reject the selected result before use. Both failures retain the original row. |
| Scalar witness | Literal 3 accepts the row, literal 2 gives a static `shape mismatch` | Changing `n` from 3 to 2 succeeded and returned `[1 2 3]` | Check the actual scalar before entry even when the function ignores it. Both attempts fail. |
| Exact argument | `whole(100<cm_u32>)` returns 1 m | Compiling `whole(c)` gave `unproved scaling or refinement` | Direct, named and indirect calls return `1u32` in meters. Reject 101 cm as fractional and the unrestricted formal for missing proof. |
| Callback selector | Named ordinal selects 7 m | Compiling `x[pick(0u64)]` gave `missing checked target pick` | Commit 7 m. Two attempts at ordinal 4 report `IndexOutOfRange` with upper bound 3 and preserve 7 m. Restoring the selector permits a successful retry. |
| Boolean cell | `t.ok[i]` sees both rows | Compiling `t[i].ok` gave `unsupported Boolean expression` | Both spellings commit 5 m. The false row fails twice with `LexicalIntegrity`, with no further division or change to the committed 5 m. |

The three compiler refusals above were all `CanonicalProgramCompilationError`
with `source-semantics/unsupported-checked-call`. The repaired static
rejection tests exclude that category. The live checks distinguish an
aborted step from a failure to compile or activate. Each comparison checks
the physical axes, element representation and exact payload, or the scalar
variant and bits as appropriate. The four shape failures use a row that
starts at `[1 2 3]`. These programs have no external sends.

## How evidence travels

* A [checked call](../../../src/engine/src/draft16/instruction.rs) retains
  the identity of each scalar and axis independently of kind substitution.
  The declaration supplies the relationships. The current invocation
  supplies the values. A fresh result binder does not create a dependency
  on a similarly named result from another invocation.
* [Graph lowering](../../../src/engine/src/source_semantics/emission/invocation.rs)
  emits input assertions before entering the concrete body. A named result
  is checked when bound, before any subsequent use. At document scope
  a total control block yields the value after the checks. Inside a tick or
  selected arm the same assertions use the enclosing lexical block.
* [Matrix stores](../../../src/engine/src/source_semantics/emission/collections.rs)
  use the producer's geometry. The checked receiver retains every fixed
  axis. A constant mask can supply a population. A live mask is measured
  anew. A sequence length can witness an axis only if every other axis
  is one. No new operation, bytecode field or execution mode is needed.
  Recompile old source to obtain the new checks.
* A successful closed argument conversion can carry its evidence through
  a stored edge. The checker verifies representation containment and
  scaling before releasing that evidence. The graph still performs the
  conversion. Callback and direct calls consume the same conversion record.
* A scalar selector keeps the caller's slot environment. A table cell has
  one column edge and one ordinal edge in either spelling. Reads and
  selected stores use those same addressing rules.

## Additional controls

The expanded suite puts a dependent declaration both before and after the
handler. Before it, the expression observes the prior committed version
and therefore detects the mismatch one step later. The retained initializer
can seed activation only. Other controls include reversed input order,
`n + 1` and `3 * n` with a changing scalar, a wildcard row passed into a
generic function, a computed receiver width, and an intermediate row
declared with the width of another argument inside a generic helper.
Both intermediate and final destinations check the actual row. A mismatched
argument precedes a zero divisor. The division count stays zero. A short
return fails before an access at index 3, including a read of a named
output later in the same helper.

## Verification

Each supported positive program uses fresh source, compiled artifact and
decoded bytecode loads with `Optimizations::NONE` and `Optimizations::ALL`.
All use the resident graph and transaction coordinator. The numeric
executor only receives eligible arithmetic. Shape measurements, assertion
ordering, checked integer rescaling, slot selection and publication are
host work. The live division in the last probe checks actual arithmetic
dispatch. The one-readback-per-dispatch expectation is confined to the
historical synchronous latency experiment.

The hardware-required test and release profiles ran all seven groups for each row
below. Each group used both optimization settings and all three loaders,
including independent failure and control variants. The dispatch counts
describe the last decoded Boolean-table run in each setting. The tests
also check the division count after each failed turn on every route.

| Executor | Groups per setting | Successful f64 division | Further divisions after two failed retries |
| --- | ---: | --- | ---: |
| Interpreter | 7/7 | 1 host lane | 0 |
| Resident CPU | 7/7 | 1 kernel and 1 dispatched lane | 0 |
| Native JIT | 7/7 | 1 kernel and 1 dispatched lane | 0 |
| Apple M3 Metal | 7/7 | 1 kernel, 1 dispatched lane and 1 readback | 0 |

The Metal adapter was required with `MECH_REQUIRE_GPU=1`. No software
adapter was substituted. The hardware count is a measurement of this
fixture, with no assumption about future batching.

### Local checks

The only Rust change after `3168e3fb35` was a test fixture correction in
`01a611ebb6`. The new engine test now supplies the required boxed slice
to the matrix constructor. The compiler-only counts below are from its
successful rerun. The numerical script is in `9e015a0d84`.

| Profile | Result |
| --- | --- |
| Core without the standard library | `cargo check` passed |
| Syntax | 603 passed |
| Core full | 474 passed |
| Engine compiler only | 394 unit, 86 source and 29 memory tests passed |
| Engine resident | 998 unit, 170 source, 22 structures and 5 artifact closure tests passed |
| Runtime | 895 unit, 25 graph and 69 source acceptance tests passed. One manual profiler ignored. |
| Combined hardware-required profile | 6 canonical f64, 15 conformance and 3 native lowering tests passed. Of six ignored tests, four were run separately in release mode. |
| Release conformance | The focused test ran all four executors. A separate run passed 13 more tests, including interpreter, resident and JIT physics. |

The first release compilation started before the local receiver fix and
reproduced a short-row publication. A fresh release build of the corrected
compiler passed the expanded cases. The first combined test build exhausted
disk space during archive creation. The rerun used the same features after
clearing generated build caches.

### Synchronous physics controls

The Metal controls checked the first failing guard at 4 divisions for
both forms of the separation test, 12 for a singular innovation matrix
and 18 for the negative variance case, across both settings and all
loaders. The four-frame synchronous trace agreed within `2.23e-16`.

The orbit test compared 60 components after each of three steps. The
array program, named gather, annotated gather and subtraction helper
each dispatched 3,420 arithmetic lanes over those steps, using 3,420
kernels with optimization disabled and 90 with it enabled. This is the
same 38-fold reduction in dispatch count for all four forms. The scalar
program used 5,040 kernels in either setting. The maximum error over
all 30 Metal runs was `8.881784197001252e-16`. These are work counts
and numerical checks. The runs were not timed under idle conditions.

### Full trace on the compiled graph

The release tests ran 4,096 deterministic EKF frames per load route and
optimization setting. The interpreter executed 1,167,360 host arithmetic
lanes per successful trace. Resident CPU and native JIT each dispatched
the same number of lanes with zero host fallback. The maximum absolute
difference from the Rust matrix control was `1.7763568394002505e-14` in
every run. The tests also reject bad geometry twice, check retained state,
recover with a valid packet, and reject missing fields after warm-up.

On Apple M3 Metal the [batch test](../../../hosts/gpu/tests/support/trace_batch.rs)
checked 3,502,428 lanes in 216 device dispatches **per optimization
setting**, including all three routes and failing prefixes. This test
records the graph's arithmetic pairs, verifies the device results bit for
bit, and checks both operands again when fresh runtimes consume those
results in order. It reported the same maximum error as the CPU runs.
The separate synchronous hardware control uses four fixture frames.
We did not run the 4,096-frame synchronous Metal test or collect new
latency measurements. The verification runs shared the machine.

## Reproduction

Use the repository toolchain. The focused commands below select seven
independent runtime tests and one hardware test that invokes the same
seven groups on each executor. The Python command requires NumPy.

```sh
cargo test --locked -p mech-runtime --test draft16_graph \
  --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --target-dir target/graph-tests -- review_composition --test-threads=1 --nocapture
MECH_REQUIRE_GPU=1 cargo test --release --locked -p mech-gpu \
  --no-default-features --features gps-imu --test draft16_conformance \
  -- checked_call_boundaries --test-threads=1 --nocapture
MECH_REQUIRE_GPU=1 cargo test --release --locked -p mech-gpu \
  --no-default-features --features gps-imu --test draft16_conformance \
  -- --ignored full_trace_interpreter full_trace_resident full_trace_native \
  trace_batch::all_ekf_lanes_on_hardware --test-threads=1 --nocapture
python3 scripts/check_draft16_physics.py .
```

For the broader local run use the [existing profiles](draft16-composition.md#local-commands)
for syntax, core, compiler-only engine, resident engine, runtime and the
combined GPU and standard library tests. This run used locked offline
dependencies with incremental compilation and debug symbols disabled in
the test profile. Each test binary used a single test thread for GPU checks.

The review recorded 63 passes, ten failures and two ignored cases in the
same-binary job on the starting revision. The reviewer matched the ten
names and leading diagnostics to the base. The previous local count of
64 passes was a separate run. Neither count is a result for this change.
Checkout, distribution, dependency resolution and policy jobs also need
separate CI verification. The planner reader check received only the
requested line wrapping.

## Independent numerical controls

The NumPy check verified the SHA-256 in the deterministic EKF manifest.
Across 4,096 frames and 49,152 components, the maximum absolute difference
from the matrix Joseph control was `2.4869e-14`. The final difference from
the frozen manifest was `1.42109e-14`. The smallest reference covariance
eigenvalue was `7.21915e-5`. The scalar pair loop and array scatter models
agreed within `8.88178e-16` over three turns and 60 components per turn.
These are formula comparisons using a newly implemented control. They
do not measure backend execution or validate arbitrary restored covariance.

The script also checked frames 5–104 of each executor in the
[existing latency CSV](draft16-filter-latency.csv). Times are milliseconds,
using nearest rank. The synchronous Metal result missed every 50 ms
deadline. Resident CPU and native JIT remain the supported choices for
one latency-sensitive filter on this machine.

| Numeric executor | p50 | p95 | p99 | Maximum | Over 50 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Interpreter | 3.685 | 3.805 | 4.807 | 7.340 | 0/100 |
| Resident CPU | 2.252 | 2.259 | 2.264 | 2.266 | 0/100 |
| Native JIT | 2.226 | 2.234 | 2.242 | 2.244 | 0/100 |
| Metal | 1074.426 | 1086.404 | 1109.045 | 1114.701 | 100/100 |

## Scope

The [remaining integration list](draft16-follow-up.md#remaining-integration-work)
still includes partial affine moves, general shape equations, broader
effectful callback composition, durable provider recovery and readable
semantic schemas. Activation-local filters, independent live rectangular
axes, standalone physics AOT and synchronous full-trace Metal remain
unqualified. A device-resident EKF still needs separate counts for lanes,
dispatches and transfers, with first-failure and retry tests at the 4, 12
and 18 division boundaries. Consecutive frames depend on the prior commit.
