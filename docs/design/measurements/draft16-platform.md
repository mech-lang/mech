# Draft 16 on the Platform compiler

[PR #1030](https://github.com/mech-lang/mech/pull/1030) is a draft. The
[tracker](https://github.com/mech-lang/mech/issues/1032) and
[case ledger](draft16-platform.csv) separate reproducible outcomes from open
requirements. This comparison starts at `ce6b77b561` on
`codex/type-system-draft16`. The base is `2c084ec712` on
`codex/clbg-native-unification`. Both matched the reviewed revisions when
fetched. The specification date is 21 December 2026. MechScript is deferred.

## What changed in the compiler

The retained Platform document supplies source nodes. Declaration resolution
now builds the engine operands directly. The previous second syntax expression
enum and the traversal that copied it into the engine have been removed.
For a checked module, the verifier runs before graph emission. Concrete
specializations have separate decisions. A read lease protects the instances
during emission. The negative verifier test removes a required operation
record and checks the resulting internal diagnostic.

For the mixed-scale row below, the core plan chooses binary64 addition in
meters. The first operand stays in meters. The second scales by 1/100
before the addition. Scalar, row and packet emission consume the operand
steps. Row traversal supplies the elements, and the trigger determines when
publication can proceed. The graph retains checked operations, type identities
and guards. The private specialization records stay in the compiler.

```mech
a<[m_f64]:1,2> := [1 2]
~b<[cm_f64]:1,2> := [25 50]
out<[m_f64]:1,2> := a + b
~> tick { b[2] = 75<cm> }
out
```

The existing `SemanticBuilder`, `PendingComprehension`, control blocks,
`CanonicalSourceProgram`, resident artifact and coordinator still own graph
construction and execution. This series adds no execution mode or wire
fields. Existing artifact revision 18 and bytecode version 1 are unchanged.

### Migration accounting

Each row measures one commit against its parent, including tests. Removals
include replaced lines. The last column identifies the remaining independent
decisions or limits at that step.

| Commit | Added | Removed | Removed or consolidated | Still separate or limited |
|---|---:|---:|---|---|
| `439e60c591` | 67 | 24 | Standard-library tests use the maintained contract and storage layout for text and radix operations | Classification only, no compiler routing change |
| `abea297c54` | 425 | 476 | Removed the intermediate syntax operand tree and engine copy pass | Linked lexical resolution still builds engine operands |
| `461f1160aa` | 1,135 | 636 | Removed `typed_filter.rs` and the packet filter recognizer. Reused the canonical collection builder. Unified arithmetic emission for linked values | Operators still needed conversion records. Ordinary catalog inference remained independent |
| `74952f112a` | 144 | 142 | Deleted source-pattern owner forwarding. Bound checked constructors and transfers at calls | Partial moves, nested remainders and generic inspection remain open |
| `8f2251ec87` | 457 | 142 | Moved target recording past effect and transfer analysis. Shared verified instance lookup across numeric and text calls | Specialized effectful call emission and incomplete verification of exits remain |
| `6ab2852b44` | 10 | 2 | Removed the inference that assigning a known function turns a replaceable slot into a direct call | Linked selector alternatives remain bounded by available exports |
| `219f0f1c9d` | 231 | 325 | Deleted the packet expression walker, packet value wrapper and its conversion path | Event scheduling, path binding and supported handler combinations remain constrained |
| `5a74ad6571` | 118 | 61 | Routed intrinsic projections and explicit calls through checked argument emission | The linked intrinsic catalog is still narrower than the distribution catalog |
| `6b6d7cb6a2` | 5 | 2 | Restored the two prelude set relations from their catalog entries after the intrinsic change | General module and catalog resolution remain distinct |
| `946867e802` | 344 | 105 | Carried operand steps, primitive identity and result representation into arithmetic and ordered scatter. Removed overload reselection for checked arithmetic | Mixed-representation updates and general dynamic layouts remain limited |

From `ce6b77b561` through `946867e802`, the net diff spans 42 files with
2,780 inserted and 1,759 deleted lines. Production crate sources under
`src/*/src` account for +2,239/−1,693. The `typed_*.rs` group accounts
for +648/−968, a reduction of 320 lines. These totals stop at the last arithmetic migration. Later changes are
listed separately below. Reproduce with
`git diff --shortstat ce6b77b561 946867e802` and the respective pathspecs
`src/*/src/*` and `src/engine/src/source_semantics/typed*.rs`.

### Where the frontend still splits

* The runtime still invokes `requires_environment` and `lower_linked_types`.
  Reachable typed imports participate in discovery. There are still separate
  ordinary and linked semantic entry points. The full frontend migration
  remains open in [#1034](https://github.com/mech-lang/mech/issues/1034).
* Ordinary declarations still use `DocumentFunctionPlan`,
  `function_kinds.rs`, `numeric_boundaries.rs`, `emit_operator` and
  `resolve_declared_call_context` for some choices also made by the linked
  checker. Linked scalar and aggregate traversal still examine expression
  forms. The verifier checks occurrence records and instance references but
  does not prove every edge, witness scope, place version and ownership exit.
* Tick, packet and straight-line setup still differ. Tick lowering still
  separates writers and pure work. Text writers, context policies, effectful
  calls and recursion need general control and substitution support. The
  packed resident optimization is distinct from the source collection plan.

## Observed outcomes

The starting observations below came from loading the programs with the
public runtime. A compiler refusal is distinct from a provider admission
failure and a failed turn. The final tests are in
[platform_composition.rs](../../../src/runtime/tests/support/platform_composition.rs),
[review_composition.rs](../../../src/runtime/tests/support/review_composition.rs)
and [writer_parity.rs](../../../src/runtime/tests/support/writer_parity.rs).
The shared harness builds fresh runtimes for source, a detached compiled
artifact and decoded bytes, with graph optimizations disabled and enabled.
Required static errors are asserted before artifact creation.

| Program | Starting observation | Current observation |
|---|---|---|
| 01 · Mixed-scale row | Compile refusal, mixed-scale matrix arithmetic | Publishes `[1.25 2.5]` then `[1.25 2.75]` meters. Local and imported helpers agree |
| 02 · Pure callback in comprehension | Compile refusal, missing member length for a | Same two rows, including imported callables |
| 03 · Generic map inside retained record | Compile refusal, unsupported scalar expression or recursive call | `[1 2]` → `[1.25 2.25]` → `[1.5 2.5]` meters |
| 04 · Fallible element return | Compile refusal, unsupported aggregate expression | Commits `[6 5]` meters, then arithmetic failure twice. Both attempts leave both lanes intact and stage no effects |
| 05 · Incompatible dimensions | Checking rejected arithmetic on different dimensions | Same diagnostic, also through a callback |
| 06–07 · Ordinary counter, with and without an unrelated unit | Both published 9007199254740993 on turn one | Exact u64 also with a transitive typed import |
| 08 · Arithmetic unit and intermediate store | Distinct binary64 results | Direct 80.48 cm and via meters 80.47999999999999 cm. Raw bits checked with closed and live operands |
| §10.1 · Imported scan | Internal compiler error, kind declaration has no name | Width 1,080, first reading 2 mm after transfer. Reject stale access, inspection, private construction, plain row argument, width 1,079 and 30,001 mm |
| §10.2 · Generic rate | Exact 5/1 | Caller unit preserved in the quantity fixture |
| §10.3 · Complex impedance | Compile refusal, unsupported scalar representation | Open. Exact complex rational graph operations are missing |
| §10.4 · Clock and scene with a supplied scene value | Host refused admission, time provider unavailable | Open. A counted clock and scene provider is required |
| §11.9.1 · Writer and checked division | 10 → 5, one delivery, second turn aborted | Ordering, retry and grant controls pass. Combined owner, isolated preparation, interrupted cleanup and durable uncertainty remain open |
| §11.9.2 · Linked replacements | Silent activation and steps issued no sends | Nine combinations of quiet, limited and open slots with echo, log and twice have linked selection tests. Arbitrary host replacements remain open |
| §3.5 · Local filter into fixed state | Failed turn, lexical integrity | Two failed turns preserve the original three lanes. Independent dynamic rectangular axes and tuple witnesses remain open |

Additional checks compare `row_length` with `sequence/length(row)`, mixed-scale
row replacement with compound stores, one-based scatter with repeated
addresses, and an explicit floating selector refusal. Repeated addition at
indices `[1 1]` produces `[1.75 2]` from `[1 2]` meters and `[25 50]`
centimeters. A packet helper fails after a staged send on two attempts and
recovers on a valid retry. The selected writer must remain dynamic after a
slot assignment. A runtime test exposed an extra early delivery during this
migration and the selector fix restored its expected order.

The matching-unit comparison in §12.3 uses two column inputs of size 3 × 1.
Both compiled and decoded graphs contain F64 storage, one `math/add`, one
`core/require-finite` and no rescaling operation. The ordinary binding has
one additional `core/assign`. Machine-code inspection and independent
standalone execution of this pair remain unverified.

### Further checks after the arithmetic migration

Commit `f188e16dc9` adds 54 test lines. One static extent depends on a
second equation being solved first. The tests cover both parameter
orders, multiple instances of one function, fractional and underdetermined
inversion, and a 2 × 3 versus 3 × 2 mismatch with the same element count.
The fixed-axis test exercises a compile refusal. Dynamic rectangular
measurements still need expanded graph support. Commit `36cb9becf6`
adds three lines and removes two in the build guard and an assertion.
Commit `4b4b7a3f97` adds 30 lines and removes two in the patched native
fixture. Neither patch changes arithmetic selection.

## Test evidence for this series

The counts are per invocation, including overlapping controls. Do not sum
them as separate specification cases. Tests were run incrementally over
the commits above on an Apple M3. Counts from earlier runs are identified
separately from later additions.

| Profile | Observation |
|---|---|
| Core without default features | `no_std` check passed |
| Syntax with compiler and serde | 603 tests passed |
| Core full library | 475 passed |
| Compiler-only engine | 396 library, 86 memory and 29 source tests passed |
| Resident engine | 1,000 library, 170 semantic, 22 structure and five EKF tests passed |
| Runtime | 895 library passed, one manual profiler ignored. 69 source-acceptance and 28 graph tests passed through the size additions |
| Standard library | 15 managed-function and three profile tests passed. [Hosted owner passed](https://github.com/mech-lang/mech/actions/runs/52220174313/job/161484140380) |
| CLI and host | 158 library, 12 Draft 16 and 31 CLI host tests passed. Includes compact standalone scalar and fixed-table executables from both input forms after deleting inputs |
| Backend boundary controls | `checked_call_boundaries` passed for all four configurations in both optimization modes through the mixed-row and scatter changes |

The boundary harness reset the backend counters before each load. Its last
table case recorded one binary64 division. The interpreter reported one host
lane with no kernel dispatch. Resident CPU, Cranelift JIT and Apple M3 Metal
each reported one dispatched lane. Metal reported one device readback.
These counters describe the eligible operation. The host still coordinates
input, scaling, effects and publication. Backend selection alone cannot
prove a value ran on hardware.

The independent Python calculation verified the fixture digest and compared
49,152 EKF components. Maximum absolute error was 2.4869e−14, with
1.42109e−14 at the final state versus the manifest. The two N-body models
differed by at most 8.88178e−16 over three turns of 60 components. This
is a formula check. The latency figures read by that script belong to
the previously recorded CSV. No new latency claim is made. The synchronous
4,096-frame Metal qualification, standalone physics AOT and device-resident
scheduling remain separate work.

## CI controls

At the start, the [base same-binary job](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607946)
and [starting head job](https://github.com/mech-lang/mech/actions/runs/52207827567/job/161444430959)
had 62 and 63 passes respectively, ten failures each and two ignored each.
The ten failed tests matched individually after normalizing compiler line
numbers. The leading diagnostic is recorded below. Shared failure messages
do not establish identical underlying causes.

| Test | Leading message or observation on both revisions |
|---|---|
| `factory_linkage::generated_launcher_references_individual_factories_and_pins_profile` | called `Option::unwrap()` on a `None` value |
| `thin::native_matches_optional_string_pairs_and_checks_decimal_parsing_with_recursive_sets` | source-semantics/incompatible-function-argument: function argument does not satisfy its declared kind |
| `thin::standalone_accepts_typed_count_sort_and_checked_arithmetic_on_original_and_decoded_artifacts` | left: (9, 1) vs right: (2, 1) |
| `thin::standalone_builds_delimited_pair_indexes_and_filters_their_counts` | source-semantics/incompatible-function-argument: function argument does not satisfy its declared kind |
| `thin::standalone_emits_dynamic_ranges_and_each_ordered_stdout_line` | left: (11, 2) vs right: (10, 2) |
| `thin::standalone_emits_input_sized_indexed_updates_and_read_only_walks` | source-semantics/invalid-range-endpoint-kind: range endpoints require a range-endpoint kind |
| `thin::standalone_emits_nested_indexed_updates_and_copies_observable_aliases` | source-semantics/incompatible-function-argument: function argument does not satisfy its declared kind |
| `thin::standalone_fuses_split_rows_with_numeric_pair_and_label_consumers` | source-semantics/incompatible-local-kind: local value does not satisfy its occurrence annotation |
| `thin::standalone_reuses_pair_projection_sets_and_private_membership` | source-semantics/invalid-range-endpoint-kind: range endpoints require a range-endpoint kind |
| `thin::standalone_unwraps_and_destructures_tuple_rows_in_generators` | source-semantics/incompatible-local-kind: local value does not satisfy its occurrence annotation |

The base and initial head public CLI jobs listed the same 101 ignored test
names. Replaying the public selection checker reproduced the mismatch
against the three selected names. On the base and the intermediate
integration branch, the native codegen checker produced matching output,
the distribution check rejected the same u64 features and the three
specific mutation tests below failed on both. These remain open.

On the standard-library command below, the base stopped at six warnings
in the engine's text helpers. The starting head reached the inventory
assertion and failed on `text/split`, `text/split-once`, `text/replace`,
`text/byte-length` and `number/format-radix`. The repaired inventory and
profile tests passed locally. The base result alone cannot attribute the
inventory failure.

[Run 52220174313](https://github.com/mech-lang/mech/actions/runs/52220174313)
exposed a new feature-boundary error in the isolated full-source and
standard browser builds. Both treated the unused checked emitter as an
error. Commit `36cb9becf6` made its compilation condition identical to its
caller's. The hosted native checkout also timed out after two minutes.
The longest tracked path on both starting revisions was 280 characters.
This host cannot independently reproduce Windows checkout behavior. The offline [native registry job](https://github.com/mech-lang/mech/actions/runs/52220174313/job/161484140123)
failed to select serde ^1.0.228. An isolated cache containing the fetched
workspace archives reproduced exit 101 because Cargo excluded the yanked
1.0.229 for a fresh solve. Seeding metadata from the workspace lock succeeded
with the same cache. The patched fixture now reconciles the new root offline
and builds with `--locked`. The original generated manifest stays unpatched.
Windows checkout, distribution, formatting and policy checks remain separate
from compiler conformance.

## Review and issue links

The ledger keeps all 307 source locators, including context, examples and
deferred experiments. Suffixes split compound requirements. Rows beginning
with `P-` record narrower executable probes. Counts of rows cannot be read
as test counts or a passing percentage. A related test in an unverified row
is a starting point for investigation. A named case covers only the
observation in its evidence column. Required language refusals and current
compiler limitations have separate stages.

Keep the [identifier migration](https://github.com/mech-lang/mech/issues/1028),
[restricted views](https://github.com/mech-lang/mech/issues/1009) and
[interval work](https://github.com/mech-lang/mech/issues/865) tied to the
corresponding acceptance cases. The tracker separates the following groups.

### Required language, qualification and CI work

* [#1033](https://github.com/mech-lang/mech/issues/1033) · Verify canonical Platform notation, names and formatting through decoded interfaces
* [#1034](https://github.com/mech-lang/mech/issues/1034) · Verify checked specializations before graph emission and remove semantic routing differences
* [#1035](https://github.com/mech-lang/mech/issues/1035) · Complete body-independent checking of nominal and generic modules
* [#1036](https://github.com/mech-lang/mech/issues/1036) · Preserve independent axis and tuple size witnesses across specialization and return
* [#1037](https://github.com/mech-lang/mech/issues/1037) · Provide explicit dimensional library contracts for points, angles, levels and transforms
* [#1038](https://github.com/mech-lang/mech/issues/1038) · Validate typed provider views, read sharing and grants across every call boundary
* [#1039](https://github.com/mech-lang/mech/issues/1039) · Track affine fields, valid remainders and live owner versions through control flow
* [#1040](https://github.com/mech-lang/mech/issues/1040) · Integrate prepared participants and recoverable decisions with resident turns
* [#1041](https://github.com/mech-lang/mech/issues/1041) · Persist uncertain delivery and hold dependent actions across restart
* [#1042](https://github.com/mech-lang/mech/issues/1042) · Generalize callback substitution, bounded summaries and host replacement
* [#1043](https://github.com/mech-lang/mech/issues/1043) · Qualify numeric rounding, refinement and failure boundaries across record and collection uses
* [#1044](https://github.com/mech-lang/mech/issues/1044) · Qualify public Platform source, bytecode and compiled numeric lowering against the conformance ledger
* [#1045](https://github.com/mech-lang/mech/issues/1045) · Share checked arithmetic across live scalar and matrix lanes
* [#1046](https://github.com/mech-lang/mech/issues/1046) · Lower checked iteration, callables and returns inside Platform comprehensions
* [#1047](https://github.com/mech-lang/mech/issues/1047) · Compose retained records, field projection and generic maps in the graph
* [#1048](https://github.com/mech-lang/mech/issues/1048) · Execute the opaque affine scan across a separately compiled boundary
* [#1049](https://github.com/mech-lang/mech/issues/1049) · Carry complex rational quantities through live operations and checked approximation
* [#1050](https://github.com/mech-lang/mech/issues/1050) · Exercise the typed clock and scene exchange with a counted provider
* [#1051](https://github.com/mech-lang/mech/issues/1051) · Closed after local and hosted checks. Classify all maintained text and radix functions in standard compiler tests
* [#1052](https://github.com/mech-lang/mech/issues/1052) · Restore native code generation and mutation policy checks
* [#1053](https://github.com/mech-lang/mech/issues/1053) · Restore standard distribution feature closure
* [#1054](https://github.com/mech-lang/mech/issues/1054) · Restore full CI checkouts across Windows and hosted native jobs
* [#1055](https://github.com/mech-lang/mech/issues/1055) · Reconcile standalone same-binary failures and native CLI selection
* [#1056](https://github.com/mech-lang/mech/issues/1056) · Reproduce registry resolution for the native build owner
* [#1057](https://github.com/mech-lang/mech/issues/1057) · Restore the static architecture formatting gate

### Later work

* [#1058](https://github.com/mech-lang/mech/issues/1058) · Make semantic kind keys readable to users
* [#1059](https://github.com/mech-lang/mech/issues/1059) · Qualify standalone physics and sensor artifacts
* [#1060](https://github.com/mech-lang/mech/issues/1060) · Measure device residency and synchronous full-trace EKF separately
* [#1061](https://github.com/mech-lang/mech/issues/1061) · Keep optional resource and scheduling experiments separate from acceptance

Leave the draft open. In particular, a working two-party writer, a
resource estimate, or an engine-only oracle result cannot discharge the
combined §11.9.1 test. The missing sequence includes an affine successor,
a forwarded send, an isolated reservation, revocation on both sides of the
decision, cleanup exactly once and recovery after uncertain delivery.

## Reproduction

Use the pinned toolchain from the repository root. Populate the locked
dependency cache first if necessary. Run separate Cargo invocations to avoid
unifying compiler-only features with the resident test binary. The full-source
fixture has its own lock. Run each policy command independently to preserve
its failure report.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
cargo test --offline --locked --target-dir target/graph-tests -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --offline --locked -p mech-engine --lib --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --target-dir target/graph-tests --no-fail-fast
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --no-fail-fast
cargo test --locked --offline -p mech-runtime --lib --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests
cargo test --locked --offline -p mech-stdlib --test profile_contracts --test managed_functions --no-default-features --features standard_compiler
CARGO_BUILD_JOBS=2 cargo +nightly-2026-03-03 test --locked -p mech-build --all-features --test registry_generated_project
cargo +nightly-2026-03-03 run --locked --offline --manifest-path tests/fixtures/full-source-runtime/Cargo.toml
cargo check --locked --offline -p mech-wasm --target wasm32-unknown-unknown --no-default-features --features browser_project
MECH_REQUIRE_GPU=1 cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target --release -- --test-threads=1 --nocapture
python3 scripts/check_draft16_physics.py .
python3 -B scripts/build-wasm.py --profile browser-compute-canary --locked
python3 -B scripts/smoke-canonical-compute-browser.py --software-adapter
python3 -B scripts/check-native-codegen-contract.py
python3 -B scripts/check-distribution-contracts.py
python3 -B -m unittest scripts.tests.test_check_memory_planner.MemoryPlannerCheckerTests.test_38_rmw_call_transaction_stage_cannot_be_dropped scripts.tests.test_check_memory_runtime.MemoryRuntimeCheckerTests.test_83_dynamic_module_cannot_restore_private_output_scratch scripts.tests.test_check_memory_planner.MemoryPlannerCheckerTests.test_18_function_parameters_are_not_a_second_resident_estimate
```
