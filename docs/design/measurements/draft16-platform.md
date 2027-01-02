# Draft 16 on the Platform compiler

## Compiler merge tracker

**Goal** · Land one verified compiler on `integration/v0.4`. PR #1030 remains a draft.

**Tested compiler** · `eb0ba8940cb62d87388828fc22950606728c1c57` · January 1–2, 2027
on the combined source, tree `a637911c6f0d85dbb71d03d644d236baac353e39`.
Local Phase 4 covers 22 temporal cases and 12 activation cases under C-0603.

**Next** · Phase 5 platform qualification. Keep #1030 in draft. Leave review,
GitHub CI and landing on `integration/v0.4` for the owner.

### Temporal inference and activation qualification

The pre-array #1030 component at `fe2bc16295` passed 68 graph controls. The
same 68 passed on the combined compiler with #1031 array lowering, including
repeated scatter. The new runs cover all 150 controls named in the brief and
its supplement. The ledger preserves the earlier observations by revision.

A versioned absent optional value used to satisfy a protected observation.
The resident coordinator now requires a payload. A present empty row still
qualifies. A failed use leaves the previous state available for retry. Import
preflight retains the selected occurrence, dependency, export and alias
through application to the current snapshot. The separate verifier, wire
checks and live grants remain independent.

The 552 observations comprise 144 plain and qualified flight and physics
runs, 24 stale-flight runs and 384 arithmetic and tag selections with a
second cycle. Source, compiled and decoded loads agree across interpreter,
resident, native JIT and Metal selection with optimizations off and on.
Apple M3 Metal dispatched in 42 eligible observations. The 96 integer
selections on that executor used zero kernels. Flight performed 16 live
checks versus zero without clauses. EKF and array orbits performed none.

The runtime-only client reopened eight decoded products across 48 process
launches. Compact executables built independently from source and bytecode
printed `60` for each scalar program and `3 1 5 7 9` for the column sum
with both compiler inputs removed. The [state restriction](#standalone-matching-unit-columns)
still applies to compact builds. Stateful execution used the resident runtime.

The separate Phase 3 comparison retained 990 native passes and the one
ignored diagnostic, including all 47 earlier improvements among the passes.
All 528 citations for 216 requirements have matching reruns. The six compiler
products passed 60 route checks including 14 hardware and four runtime-only
processes. These selections overlap. Local logs, commands, per-case results
and cost measurements are indexed in the Phase 4 handoff.

### Historical checkpoints

**Phase 3 compiler** · `a897b16b5bccfc0abc3a2183a2d7729a694258e0` · January 1, 2027
on the combined branch, tree `31e4151d6274365e25820d603e3b41bb7bba2a49`.
The [local Phase 3 checks](#checked-calls-on-the-combined-compiler) recovered
all 78 native failures and verified §12.2 on this compiler.

**Phase 2 compiler** · January 1, 2027 · [shared compiler decisions](#shared-compiler-decisions)
at `9dbbafa3f9`. The five matrix contracts, 89 neighbors and
separate 309- and 16-name checks passed. The matched historical selection
still has 78 failures and one ignored diagnostic. Landing remains open.

### Historical combined review

**Historical compiler** · `9a4bbe41b0` · December 31, 2026 · local combined compiler checks

**Earlier review** · The local [PolyBench review](#polybench-review) for
[draft #1077](https://github.com/mech-lang/mech/pull/1077) is complete.
The candidate at `418688507e` has four local changes after `e988f5e8f1`.
Compressor development is outside this phase.

**Local result** · All 852 selected tests passed, including the 495
tests added by #1001. All 300 native objects emitted from source and
decoded inputs matched the 150 objects used for the January 1 measurements.

**Integration checks** · The [local native and checked-call review](#local-native-and-checked-call-review)
preserves the four #1077 fixes on separate detached checkouts.
The checked-call selection passed 468 tests on `1f40ee6491`.
The [combined follow-up](#checked-numeric-folds-and-cell-updates)
passed the previous 262 tests and 40 of 47 added tests on `6985165d1f`.

**Earlier next action** · Review the four fixes together on #1077. Keep GitHub checks
for the final stage. Publication, approval and landing remain open.

**Language recheck** · [Independent clients and callback choices](#checked-addresses-and-independent-clients)
passed the focused CPU runs. The conformance ledger still records 282 of
283 original groups, 22 partial temporal cases and 12 partial activation
cases. Results span several revisions. The remaining work requires one
fixed compiler.

**Where** · All six layers are on
`codex/v0.4-compiler-integration`. See the [branch comparison](#scope-of-the-compact-compiler-comparison)
and [component map](#recovered-checked-execution). Keep #1030 in draft.

### Remaining work

1. **Checked native execution** · [#1073](https://github.com/mech-lang/mech/issues/1073) · The combined build passed the five matrix contracts, all 89 neighbors and 93 additional checks. Preserve the [earlier library evidence](#checked-map-keys-and-independent-library-clients) separately.
2. **Native backend and CI** · [#1055](https://github.com/mech-lang/mech/issues/1055) · All 990 active historical cases passed. The diagnostic remains ignored. The [earlier hosted results](#hosted-inventory-and-first-layer-ci) and [first-layer review](#polybench-review) apply to other revisions. Hosted CI remains a final gate.
3. **Core type system** · [#1034](https://github.com/mech-lang/mech/issues/1034) · All 216 original §12.2 rows have current evidence. The C-0603 group still requires the 34 extensions below.
4. **Temporal inference and activations** · [#1032](https://github.com/mech-lang/mech/issues/1032) and [#1076](https://github.com/mech-lang/mech/issues/1076) · 34 partial.
   Complete all 22 temporal and 12 activation cases with arrays.
   Compare producer identity, pending state, deliveries and check
   counts through failures, retries, suspension, replacement and recovery.
5. **Full platform tests** · [#1072](https://github.com/mech-lang/mech/issues/1072) and [#1074](https://github.com/mech-lang/mech/issues/1074) · Awaiting a fixed revision.
   Compare source, compiled, decoded and standalone runs with
   optimizations off and on. Measure CPU and device work on GPS/IMU,
   EKF, array N-body, PolyBench, MachSuite and DEFLATE. Record
   unavailable routes and rerun affected tests after fixes.
6. **Review and landing** · [#1030](https://github.com/mech-lang/mech/pull/1030) · Draft.
   Publish the tested tree, component IDs, exceptions and results.
   Reconcile earlier branches and land one compiler on
   `integration/v0.4` after verification and review.

The original language percentage counts 283 groups. A group requires every recorded child.

### Historical evidence by milestone

See the [development results](#native-read-and-hosted-policy-rechecks), [recovered checked execution](#recovered-checked-execution) and the [earlier native results](#checked-encoder-and-borrowed-output) for [`7e6ff08499`](https://github.com/mech-lang/mech/tree/7e6ff0849960584abca43916c1cf5783b08dacec).

[Combined compiler `65acc3e996`](https://github.com/mech-lang/mech/tree/65acc3e99668bfc08d334561a5b7f8fa0999484f)
passed the same 1,608 engine library tests and 453 integration tests.
The focused native results and the unresolved whole-entry checks are
[recorded separately](#cache-carry-and-rewind).

[Combined compiler `203d267ede`](https://github.com/mech-lang/mech/tree/203d267eded973aa189e46ca3873cc422496d73c)
passed 1,608 engine library tests and 453 tests across six integration
suites. The same selection passed 1,607 and 452 on the
[Draft 16 branch at `31f7a438cb`](https://github.com/mech-lang/mech/commit/31f7a438cbd4e86591e76ddd5b752bd3f6375b1a).
The combined run kept all 2,020 prior passes by suite and test name.
It included 40 source completion tests and one new library test.
The three public standard library map tests also passed.
Both totals include the recursive matrix regression, the 5,000-cell
literal and the compiler expansion boundaries. See the
[commands and evidence](#recursive-calls-and-compression).

On [`2fbe259a35`](https://github.com/mech-lang/mech/tree/2fbe259a356b89e50bf1ba507f92aa3866802847),
1,607 engine library tests, 413 tests in five engine integration suites
and three public map tests passed. The run included all 2,018 prior
engine tests and two new regressions. All 20 previously failing tests
passed. The additions check alias storage and map membership.
See the [commands and counts](#checked-map-calls-and-aliases).

At `f4f1cb518e`, all 413 tests in five engine integration suites
passed. These covered activations (10), document state (171), collections
(13), source semantics (218) and type contracts (1). The engine library
had 1,585 passes and 20 failures. They concern borrowed record maps (7),
string matrix keys (7) and map keys (6). The same 20 tests failed at
`0a74bdc5d0` in this profile. All earlier library and document tests
were present with unchanged outcomes. Four new checks passed, covering
selected widths after decoding, incompatible arms, shared dimensions
and independent buffer layouts. These counts are separate from #1055.
The [test command and revisions](#checked-shapes-and-native-buffers)
identify the exact scope.


At `9ecf8eb4c7`, 506 core tests and 619 syntax tests passed. The core
build without the standard library passed. This focused run covers the
matrix parser change. Full platform results are still tied to the earlier revision.

At `6d6bbadf67`, 1,886 engine tests, 1,001 runtime library tests, 470
graph tests, 69 source acceptance tests and 64 selected M3 development
tests passed. Two tests were ignored across the engine and runtime suites.

### Current milestones

Rows marked historical retain their earlier scope.

| Milestone | Previous | Current | Finish line |
| --- | --- | --- | --- |
| Original regressions | 188 fixed | 188 fixed | Keep all 188 fixed and all 1,372 earlier passes |
| Standalone Boolean suite | 50 of 50 | 50 of 50 | Keep all 50 passing |
| Other standalone suites | 31 failures | 1,498 passed, 0 failures | Keep every case passing |
| Standalone switch | 31 failures in 1,542 tests | 1,548 passed on the public path | Keep every prior pass and every recovered case |
| Duplicate compiler paths | 3 files remain | 0 files and 0 flagged names | Verify one decision per operation across clients |
| Original language requirements | 282 of 283 | 282 of 283 | Qualify the 34 remaining C-0603 children |
| §12.2 core | Parent partial | 216 of 216 verified | Preserve all five parent controls and 215 child obligations |
| Native carry-in | 912 passed, 78 failed, 1 ignored | 990 passed, 0 failed, 1 ignored | Preserve all matched passes |
| Checked queue clients | CPU comparison | 56 in-process and 4 standalone passed | Retain the hardware and process evidence |
| Temporal coeffects | 0 complete and 22 partial | 0 of 22 complete, 22 partial and 0 unverified | Qualify T01–T22 on the combined array build |
| Activation triggers | New scope | 0 of 12 complete, 12 partial and 0 unverified | Qualify A01–A12 on the combined array build |
| Native engine library | 1,608 passed | 1,610 passed in development (historical) | Repeat on the final combined build |
| Native backend | 65 passed, 9 failed, 2 ignored | 74 passed, 0 failed, 2 ignored in development (historical) | Run both extended cases and repeat on the final build |
| Integration | Draft | Published for review, draft | Qualify the combined tree and complete review |

**Evidence** · Run `python3 -B scripts/draft16_progress.py --case C-0603`
for the individual tests and open requirements. The 22 temporal and 12 activation
extensions add no votes. All 34 still gate their parent, C-0603.

<!-- end compiler merge tracker -->

## Checked calls on the combined compiler

The January 1 Phase 3 run used `a897b16b5b` with
`nightly-2026-03-03` on `aarch64-apple-darwin`. The patch series starts
at `017deeb234`. The local handoff `mech-phase3-20270101` contains
`COMMANDS.md`, exact Cargo options, manifests, binary digests and logs.
The report commit changes documentation only.

**Native execution** · The [Phase 2 comparison](#shared-compiler-decisions)
used `9dbbafa3f9`. The new run preserved all 912 passes, including the 47
earlier recoveries. The same 78 failures reproduced on `017deeb234`.
The first observations split into two accounting failures, 40 product
observations and 36 others. Among the 40, the ordered checked recipe
recovered 30, seven needed additional checked-input or scalar work and
three needed compact view proofs. Of the 78 cases, 56 needed only
production repairs and 15 needed both production and fixture changes.
Five needed only finite success fixtures and two needed corrected
observations. The last two now count
emitted popcounts and check the measured owner charges at the funding
boundary. The earlier nested transpose example lacks a reproducer and
receives no credit.

The intermediate `9c7fac326b` recovered all 78 but lost two previously
passing map selections. The final compiler carries the actual packed
initializer result to its header. A declined loan leaves the checked map
available. A completed empty prefix borrows zero bytes and opens no second
loan. Both selections passed again in the full comparison.

At `ae0700744f` the native comparison passed. The host selection exposed
one incorrect refusal and three linked builds that denied an unused method.
The owner trace now follows a verified row opening to reject private
descriptors at the original Tail boundary. The query for checked product
steps builds only with its compact consumers. The original refusal, a
copied alias and all three linked executions passed on the final candidate.

The historical selection passed 990 of 991 with only
`diagnose_numeric_child_composition` ignored. The 32 closed fixtures
and ten additional mixed cases were excluded by name. Separate passing
selections cover the five matrix contracts, 89 neighbors, 93 controls,
309 host cases, 16 fixtures and 17 public matrices. These sets overlap.
All seven architecture checks and 47 artifact checker tests passed.
The three reduced GPU builds, runtime-only builds and source build passed.

**Call evidence** · The earlier C-0603 result at `88aff6d565` recorded
CPU checks, width refusals, conversion and retry. On the combined
compiler, `shared_expressions_have_one_meaning_in_source_compiled_and_decoded_programs`
distinguishes 0.5 from unsigned 2. `only_distinct_axes_need_a_width_check`
and `selected_index_guards_depend_on_the_tested_axis` distinguish alias
identity from equal current dimensions. The verifier rejects mutated
obligations in `call_extent_obligations_cannot_be_erased_or_redirected`.
The local `review/citation-results.csv` maps 528 citations to 472 distinct
controls across all 216 original rows. Earlier child citations retain
their own revisions.

**Execution** · `consumed_size_witness_precedes_the_call_and_commits_with_its_result`
exercised seven loads on interpreter, resident, native JIT and Apple M3
Metal with optimizations off and on. The two clients used the direct and
decoded interfaces. They handed their linked programs to checked emission
without rechecking. Changing the producer body with the same interface
changed only the relinked result. The earlier bytes kept their behavior.

All 14 hardware runs recorded two kernels and two readbacks each without
fallback. The host resolved effects and committed state. Four fresh
runtime-only processes consumed the same linked bytecode with no source
or compiler. All 60 routes denied insufficient grants before consumption.
They then committed reply 2, twice aborted reply 1 at its input width
check, and committed that reply once after selecting `main/increment`.
The serial stayed at 1 through both failures and advanced to 2 on retry.
Distance went from 1.25 m to 2.50 m with no pending effects. In-process
numeric work stayed unchanged on abort. The separate processes recorded
the guard and unchanged accepted-turn counts, without numeric lane counters.
`compact_scalar_units_execute_standalone_from_source_and_decoded_graph`
separately verified compact native executables. The effectful queue ran
as bytecode in the external host.

**Open qualification** · T01–T22 and A01–A12 remain partial despite
the focused controls. Broader hardware and standalone workloads remain
in Phase 5. No hosted checks or release actions ran.


**Where work happens**

- The [combined review branch](https://github.com/mech-lang/mech/tree/codex/v0.4-compiler-integration)
  carries the six layers together. Its base is [integration/v0.4 at
  b195551e26](https://github.com/mech-lang/mech/tree/b195551e263a777df5dc8d37855427d0b9000d54).
- The [Draft 16 branch](https://github.com/mech-lang/mech/tree/codex/type-system-draft16)
  carries the common language, engine and runtime fixes. The
  [acceptance ledger](draft16-platform.csv) tracks these independently.
  Keep [#1030](https://github.com/mech-lang/mech/pull/1030) in draft.

| Layer | Main locations | Review |
| --- | --- | --- |
| [#1077](https://github.com/mech-lang/mech/pull/1077) PolyBench and budgets, successor to [#1001](https://github.com/mech-lang/mech/pull/1001) | `hosts/gpu/examples`, `hosts/gpu/src/native_artifact` | [#1072](https://github.com/mech-lang/mech/issues/1072) |
| [#1029](https://github.com/mech-lang/mech/pull/1029) Native linking, decoder and DEFLATE | `src/engine/src/native_artifact`, `hosts/gpu`, `libraries/mechdeflate` | [#1073](https://github.com/mech-lang/mech/issues/1073) |
| [#1024](https://github.com/mech-lang/mech/pull/1024) Checked invocation, charging and history | `hosts/gpu/src/native_artifact/program/{compact,prepare,runtime}` | [#1073](https://github.com/mech-lang/mech/issues/1073) |
| [#1030](https://github.com/mech-lang/mech/pull/1030) Type system, temporal rules and activations | `src/syntax`, `src/core/src/type_system`, `src/engine`, `src/runtime` | [#1032](https://github.com/mech-lang/mech/issues/1032), [#1034](https://github.com/mech-lang/mech/issues/1034), [#1076](https://github.com/mech-lang/mech/issues/1076) |
| [#1031](https://github.com/mech-lang/mech/pull/1031) CPU and Metal arrays | `src/engine`, `hosts/gpu` | [#1074](https://github.com/mech-lang/mech/issues/1074) |
| [#1020](https://github.com/mech-lang/mech/pull/1020) MachSuite, loops, AArch64 and parser repair | `hosts/gpu/src/native_artifact/program`, `src/syntax` | [#1074](https://github.com/mech-lang/mech/issues/1074) |

### PolyBench review

[Draft #1077](https://github.com/mech-lang/mech/pull/1077) targets
`integration/v0.4` at `b195551e26`. The [previous run](https://github.com/mech-lang/mech/actions/runs/53076948599)
had 38 passes, four direct failures, two aggregate failures and one skip.
Five fixes through [`da209e7cc5`](https://github.com/mech-lang/mech/commit/da209e7cc58160df02558ead1f6c5e0b0be8e02b)
corrected module paths, batched the safety checks, verified the frozen
drivers and generated includes, and scoped two helpers to the generators
that use them.

[Run 53082877969](https://github.com/mech-lang/mech/actions/runs/53082877969)
checked out `2c98d4bdbd`. The checkout and PR head both have tree
`d1014743288f21bd0a628ff0d43950a48334fbc4`. Local selection agreed
with CI on 144,537 changed paths, 16 owner jobs, 11 contract families
and nine required check groups. All 23 unmatched
paths were in vendored Cranelift and triggered full validation.
The standard library job covers the machine implementation tests.
The robot arm package had no changed paths. The standard Linux and
Windows jobs, static contracts, browser checks, public native CLI and
canonical hosted applications passed. The dependent jobs started.
The PR gate was still open at this checkpoint.

On January 1, [`e988f5e8f1`](https://github.com/mech-lang/mech/commit/e988f5e8f1b9749bc2c6c962db6dade1877c81da)
and the corresponding merge checkout `247cbe63e2` shared tree
`16b009024a7851a079b641aea8533fa210773c87`. The five subsequent
repairs covered allocation imports for reduced builds, sequence-buffer
feature boundaries, offline dependency resolution for generated hosts
and dynamic modules, the named math export and matrix diagnostics.
The following local results use this January 1 commit.

On Apple M3 with nightly-2026-03-03, all 30 kernels at each of five sizes
preserved the artifact revision and native block count after decoding.
The 30 MINI kernels also ran in both forms. Each form matched all 29,482
reference values from PolyBench/C, retained input aliases and released
the tracked memory. Each emitted a nonempty object. The standalone
numeric CLI rejected nonfinite scalar and matrix inputs and preserved
negative zero and the smallest subnormal. Both host feature checks passed.

The standalone compact test linked both forms of every MINI case.
All 30 pairs had identical object hashes, reported code and stack sizes,
outputs and storage counters. The default worker called
`mech_compact_closed_v2` for 25 cases and a borrowed input entry for
2mm, 3mm, gemm, gesummv and mvt. In those five cases, relinking the
same objects to `mech_compact_closed_v2` reproduced the output hash,
shape, status and origin for both forms. The largest reported stack
was 42,992 bytes for deriche. The largest reported code size was 107,800
bytes for adi. These are diagnostic measurements. They do not establish
performance or qualify every checked entry and call limit.

All 150 release applications built through the public compact CLI.
The CLI and qualification driver used the locked Rust test profile.
Each application ran against strict double-precision PolyBench/C 4.2.1
beta twice, once at entry and once as a whole application. All 300 pairs
passed. Each path checked 323,586,972 values, including 53,539,925
bit differences within the absolute or relative tolerance. The two paths
reproduced the same input and output hashes for each implementation.

| Dataset | Entry | Whole application | Values per path |
| --- | ---: | ---: | ---: |
| MINI | 30 | 30 | 29,482 |
| SMALL | 30 | 30 | 244,370 |
| MEDIUM | 30 | 30 | 2,361,760 |
| LARGE | 30 | 30 | 61,276,760 |
| EXTRALARGE | 30 | 30 | 259,674,600 |

All 150 reported code sizes agreed with the object text sections.
Every selected entry symbol survived linking. Reported stack totals
agreed with the largest reported entry requirement. Separate product
tests checked compiled frames and the budgets immediately below,
at and above the required size. The local evidence archive
`mech-1077-e988f5e8f1-local.zip` includes the journal, emitted objects,
measurements, compiler patch and an independent record verifier.
The first pass recorded one observation per case and path. A second
pass reversed the order of Mech and C. All input and output hashes
matched across orders. The geometric mean of the Mech to C time ratios
was 0.5184 for entry and 0.4705 for whole calls. At entry Mech was
faster in 140 of 150 cases. For whole calls it was faster in 140,
tied in one and slower in nine. These are descriptive measurements
on `e988f5e8f1` from one balanced block of the 24-block protocol.

The local Rust selections passed 285 distinct tests. Two were ignored.
The table excludes plan comparisons, the 300 C comparisons and the
development checks during individual repairs.

| Selection | Passed | Ignored |
| --- | ---: | ---: |
| Numeric products, object limits and call cache | 32 | 0 |
| Compact compiler and benchmark policy | 126 | 0 |
| Frames, call chains and worker stacks | 6 | 0 |
| Admission, compiler limits, iteration and image binding | 39 | 1 |
| Workspace, scalar, iteration and matrix integration | 48 | 1 |
| PolyBench MINI | 30 | 0 |
| CLI builds and input validation | 4 | 0 |

The first four rows used the locked GPU library test executable.
The integration and MINI tests linked the checked-in Rust test sources
against dependencies from the locked CLI test build. The two ignored
cases require separate linked iteration and encoder setups. The
inverse-transpose regression below passes on this PR head.

#### Local candidate on January 1

The expanded compiler selection at `e988f5e8f1` exposed three failures.
The next four local commits replayed exactly on that base. The resulting
tree is `8864d6931f6fc3b71e50a7e92d439f469ce054c3`.

| Change | Independent check |
| --- | --- |
| `7362d00369` Ordered conditional folds | Linked strict and inclusive comparisons select different signed zeros on ties. A third computed value still prevents a fold. |
| `0cfd8ac2ce` Masked map accounting | A linked map selects zero, one, three or four columns. It reports the published cells and bytes, preserves its old matrix and retries after a failed read. |
| `a107bf3950` Worker stack accounting | Only a matching scoped dispatch may use the entry address. Direct calls, escaping addresses, wrong helpers or frames and missing evidence still fail. |
| `418688507e` Program-only scheduling | Both `canonical-native` and `canonical-native-program` compile independently. |

The candidate passed 852 distinct selected tests with zero failures or
skips, including the composition diagnostic. This total replaces the
earlier selection for this candidate. The suites overlap. The unsafe
boundary audit also passed.

All 30 sources at each size passed lowering in both forms. The compact
emitter used the default limits. Its object bytes and compiler metadata
matched the measured CLI objects, including code and stack sizes.
The CLI sets the host result tier separately after emission. The
candidate comparison did not rebuild or retime the full applications.
The local archive `mech-1077-418688507e-review.zip` contains the patch,
test mapping, both measurement orders and the verification script.

### Local native and checked-call review

January 1, 2027. The local #1077 head stays at `418688507e`.
The following checkouts preserve separate review and rollback points.
No shared branch moved during these checks.

| Local checkout | Result |
| --- | --- |
| `8d95e2c9d7` | The native compiler passed 243 selected tests across profiles. |
| `92017cbefd` | The artifact-only dependency fix passed six CLI and two generated registry cases. |
| `1f40ee6491` | The checked-call compiler passed 443 unit, 16 program and nine linked cases, with zero failures or skips. Windows GNU x86-64 compiled locally. |

On the checked-call compiler, late loop refusals retain the 41 reachable
blocks in the original and decoded reports. A certified one-cell range
fits its exact allocation budget. The nested collection checks include
the second child's allocation while the outer row remains live.

The widening reduction checks the complete compact array views on the
recursive edge and the exact scalar on return. The linked consumer
exercised 37 input lengths for each of three shifts in both forms.
Exchanging the two word views or changing the final scalar prevents
selection. Eleven source and decoded caller pairs used one runtime and
had matching executable hashes. The library transport case used a
separate 12-record layout and its own matching pair.

The combined trial at `42eae4673c`, tree
`38c6bf4f605a62e680dbc5f7471d61c782d5d8fd`, carries those fixes
and the earlier signed-zero, masked publication, worker stack and
catalog controls. Its results are separate from the layer totals.

| Combined selection | Passed | Failed | Ignored | Filtered |
| --- | ---: | ---: | ---: | ---: |
| Program and refusal checks | 16 | 0 | 0 | 567 |
| Runtime catalog visibility | 1 | 0 | 0 | 19 |
| Callbacks, activation and recovery | 102 | 0 | 0 | 383 |
| Native unit and linked controls | 65 | 6 | 0 | 2283 |
| Weighted sums, ranges and nested collections | 3 | 0 | 0 | 580 |
| Queue, writer and context consumers | 69 | 0 | 0 | 416 |

The combined selection passed 256 tests and failed six. A separate
finite-check experiment at `96cb6f9c7f` failed seven of 74 native tests.
The original six failures persisted and a previously passing resource
budget test failed. Cranelift rejected the emitted control flow.
The combined checkout excludes this experiment.

#### Checked numeric folds and cell updates

The detached follow-up at `6985165d1f`, tree
`c7bab9fd8529b4b42081d8c062ffb2e1665de310`, passed all 262 names
from the previous combined selection. It checks a computed fold term
before selecting a winner. Checked cell updates use the same scalar
arithmetic in prefixes and windows. A failed check resumes at the
original column before a store. Removing the guards failed three
direct overflow controls. All three passed on the clean compiler.

| Expanded combined selection | Passed | Failed | Ignored | Filtered |
| --- | ---: | ---: | ---: | ---: |
| Native units | 111 | 7 | 0 | 2240 |
| Program checks | 16 | 0 | 0 | 567 |
| Catalog | 1 | 0 | 0 | 19 |
| Public graph and client checks | 171 | 0 | 0 | 314 |
| Linked applications | 3 | 0 | 0 | 580 |

The 302 passes in 309 selections include those 262 earlier names.
All seven additional failures also failed on `42eae4673c`.
Three compact tests still lack a reflected update, a stack projection
or a pair of private row plans. Six-cell compiler examples reproduce
the Durbin state-root refusal and the Gram–Schmidt library refusal.
Deriche's two generator candidates decline a parent operation.

The other four failures used nonfinite inputs for successful writes.
The test-only change at `15250199e4` checks nonfinite rejection
separately, including unchanged output owners and successful retry.
It passed 14 of 16 fixture users and controls, including the four
earlier failures. The 6×1 column and 2×3 owned rectangle still
lack the expected maps. The old vector case had stopped earlier at
input admission. These tests are separate from the 309 selections.

#### Checked transpose results in native matrix phases

On January 1, 2027, the local compiler at
`5250abe8cdd65479fa3be24718e45d9e1aedc765`,
tree `b54f874d522cb0196682e9855c7703a137aa8875`, was compared with
`bbfb421f5468804b267f594e40521650552f6617` on Apple silicon using
`nightly-2026-03-03`. Each of the five focused names occurred once in
the benchmark-policy GPU library. All five failed at the pinned base
and passed together on the candidate. Source and decoded artifacts
select the checked result without removing the original failure path.
Only this tracker differs between `15250199e4` and the pinned base.

| Selection | Candidate result |
| --- | --- |
| Vector reversal | One map in both orientations for all seven kinds, with and without the initial store |
| Owned rectangle | Two maps with distinct owned banks for 2×3 and 3×2, no retained bytes after release |
| Reflected writer | One 40-element bank, 819 completed stores through the final valid cutoff, zero reflected stores on the overflowing first product |
| Ordered projection | One 160-byte stack map, refused for an independent later read |
| Row generators | Two roots with two distinct row views each, zero after changing the second projection to a column |

All 309 tests from the expanded selection passed, including the 118 host
native tests and three linked applications. All 16 fixture checks passed.
Four full names overlap between these selections. The neighboring
benchmark-policy run passed 88 of 89 unique names. The masked packed-tail
fixture still supplies NaNs and infinity as successful inputs. Ordinary
and optimized execution both reject the first input on each revision.
Both linked masked-map observers passed.

A checked masked column reads the entire result. Its four-cell regression
verifies initialization of the identity complement for empty, partial and
full selection, including a signed zero and a subnormal. In a separate
fault-injection build, a refusal after selection recorded nine attempted
cells, zero selected bytes published and a single ordinary delivery on retry.

The historical inventory includes 1,023 names. After excluding 32
compressor cases, 887 of 991 passed, 103 failed and one was ignored.

| Comparison for the same 991 names | Newly passing | Newly failing | Failed on both | Ignored |
| --- | ---: | ---: | ---: | ---: |
| Historical ledger to candidate | 97 | 0 | 103 | 1 |
| Pinned compiler to candidate | 47 | 0 | 103 | 1 |

One historical abort is included among the 97 newly passing cases.
No selected case was missing or aborted on the candidate. The ignored
diagnostic remains excluded from passes. The owner handoff contains
the full names, binary hashes, first failures and exclusions. These counts overlap with other selections.

Two failing cases reach later assertions. The forward row generator now
rejects an infinite input during scalar execution. The certified projection
rejects a dependent second column at the original arithmetic operation.
Both cases expect success. Separate source and decoded probes preserve
the prior results and input bytes on refusal and succeed on retry.

All 182 targeted engine tests and 17 public matrix checks passed. The
CPU and native checked-call and floating-point probes both passed.
The signed-zero tie and worker-stack controls passed. The original
nested-comprehension reproducer was unavailable. Independent nested
probes showed zero transpose reuses for two rectangular results and
two for the square controls on both revisions. Standalone compact
U64 column and rectangle probes still decline the transpose on both.

The program-only library check passed. The lean build on both revisions
reports two unused coordinate helpers. Matching their feature flags to
their callers in the separate local patch `c5cc181e64` passed both
library checks. Hardware, standalone clients, full language qualification
and GitHub CI were not run in this pass. The existing C-0603, temporal
and activation evidence retains its scope.

#### Shared compiler decisions

The January 1, 2027 local compiler is
`9dbbafa3f99b4856743ec6b6b7e52c12f454a263`,
tree `9a8f18a9e677cb0cd9d38807776618cd0339552a`. The patch series starts
at `d2d404679e59cb109e8fa8ca31bdf2c45464a793`. Only the tracker
changed from the tested checkpoint `5250abe8cd` to that handoff.
The independent lean fix was still needed. This entry is a later
report-only change. The local evidence directory
`mech-phase2-20270101` records both revisions and the replay trees.

On Apple silicon, `nightly-2026-03-03` reported rustc 1.96.0-nightly
`ec818fda3`. The two-tail probe now derives one ordinary numeric
map layout instead of five. Four original and decoded preparations
kept identical sites, refusals and charged visit vectors. The separate
refinement counter was zero on that probe. Independent restore derives
one parallel layout and one map layout, down from two of each.
The mutable replacement probe recorded zero late name lookups, down
from six. Each independent loader and host admission still checks
its own evidence.

| Selection | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| Matrix cases with original and decoded controls | 5 | 0 | 0 |
| Checkpoint neighbors | 89 | 0 | 0 |
| Additional non-overlapping policy controls | 93 | 0 | 0 |
| Host selection including the earlier 262 | 309 | 0 | 0 |
| Separate host fixture selection | 16 | 0 | 0 |
| Public matrix selection | 17 | 0 | 0 |
| Matched historical policy inventory | 912 | 78 | 1 |
| Engine with native artifact | 55 | 0 | 0 |
| Engine with resident artifact | 55 | 0 | 0 |
| Runtime graph and provider controls | 15 | 0 | 0 |

Selections overlap. The previous 887 passes all remain, including
the 47 earlier improvements. A further 25 names passed after the
checked fixtures and controls were repaired. This includes the one
previously failing neighbor. No matched names were missing, aborted
or newly ignored. The historical 1,023 includes 32 excluded names.
The historical diagnostic `diagnose_numeric_child_composition`
remains ignored. One additional mixed visit-work test outside the
matched inventory was stopped after its fixture dependency was found.
The iteration reached is unknown. It received no pass. The additional
exclusions, all failures and the first diagnostics are recorded by name.

Two word-collection work mismatches need investigation. On the
small product-and-scale input, the epilogue walk stops at the finite
check before the scale operation. The private product-tree retry
reproduces the expected output but still misses the storage observer.
No prices or resource limits were relaxed. The original two-site nested
transpose reproducer is still unavailable. The public nested matrix
control passed. The linked masked-map checks exercised actual workers.

The final run used the locked cache with test symbols retained, two
build jobs, no incremental compilation and a 32 MiB test stack. The
local handoff has the exact Cargo arguments and per-binary selections
in `COMMANDS.md`, `review/candidate-binaries.csv` and
`review/candidate-results.csv`. The policy discovery command was

```sh
cargo +nightly-2026-03-03 test --locked -p mech-gpu -p mech-stdlib \
  --no-default-features \
  --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy \
  --lib -- --list
```

Only the selected full names ran with `--exact --test-threads=1`.
The three GPU profiles and the two reduced runtime profiles passed
separately. Six repository checks passed. The program-artifact contract
script produced the same 13 diagnostics on the handoff and the candidate.
Its expected flat fields differ from the grouped artifact model.

Hardware, standalone client evidence, the 22 temporal and 12 activation
cases, GitHub checks and landing on `integration/v0.4` remain separate.
C-0603 remains open and #1030 remains a draft.

#### Temporal, activation and recovery controls

On `6985165d1f`, all 153 mapped temporal and activation controls and
all five mapped C-0603 checks passed. No selected test was ignored.
Eighty-six names also appear in the earlier combined selection. The
control mapping does not close the release or language ledgers.

Both resident profiles reproduced the 48 activation C observations,
24 numeric records, 24 guard records and six abort and retry traces.
Lost acknowledgments, retry after proof of non-delivery and interrupted
cleanup have separate passing controls. Both memory traces returned to
zero with 256 commits, 255 aborts and one refused allocation each.

All three flight tests passed with a required Apple M3 Metal adapter.
The interpreter, resident, native and GPU routes ran 48 replays across
source, compiled artifact and decoded bytecode with both annotation
and optimization settings. The twelve GPU replays each dispatched
63 lanes in twelve frames and delivered nine results. Kernels and
readbacks were 63 each without optimization and 27 each with it.
Resident counters are independent of this hardware evidence.

These local CPU checks leave the full language ledger and device
qualification open. The permanent target remains at the locally
recorded `b195551e26`. The compiler source in this tracker checkout
still matches `9a4bbe41b0`.

### Selected read and function checks

The local combined branch contains three independent commits after
`e2e4d4416d`. They are outside #1077. At `15984cec87` the packed read
check retains the original index and rejects a coordinated change to
the guard, load and helper. The unchanged test failed before the fix.
An exact copy of a select is valid. Swapping arms, changing its predicate
or redirecting its source fails.

At `3b71e7832a` the compiler retains the inputs of nested unsigned minima
across instruction selection. Tests replace each input and change unsigned
to signed minimum at both levels and both read widths. At `9a4bbe41b0`
direct definitions use the selected evidence when publishing resource
facts. With an invented loop the prior recorder emitted an acceptance
and then a refusal. It now emits one refusal. A valid body gets one
acceptance.

On tree `9f995291d1691c26e3e1d08354e6c02267b57c29` all 179 focused
tests passed, including all 13 packed read tests. The wider compact suite
passed 351 cases and failed one. The two transposes after a nested
matrix comprehension selected zero reuse sites where the test expected
two. This failure also occurred on `15984cec87`. A wider GPU library
run on that earlier revision stopped to free build space after 1,345
passes, 31 failures and seven ignored cases. These overlapping selections
are separate from the first-layer results.

### Row ownership, checked initialization and callback selection

December 31 development update. The combined test revision is
`c9f24a94fc`, tree `8a133503efb10f07926b6fd9ec6f85acb437617e`.
Qualification is in progress. The earlier fixed marker still applies.

- **Current objective** · Verify row ownership and physical limits
  together, then repeat public Level 6 and Level 12 export, independent
  inflation and byte-preserving refusal on a reused context. The last
  two-level attempt at `d6759e2b9b` refused a selected word pack whose
  initialized window or alternatives had changed. Both release exports
  remain open. The assembled encoder is a separate control.
- **Native ownership** · `090f91c947` makes the selected row opening
  available to numeric preparation and last-use analysis. The first
  repair preserved the phase but missed a dead pin on the source of
  the conversion. Focused tree `5a60621e69` passed all 17 scan, stride,
  handoff and first-write tests. They distinguish a dead reference
  from an observable old result and check each helper, including the
  one conversion between reserve and the scan. The Linux projection
  adds two portable budget tests and the row witness, bringing the
  selection to 985. All 193 local CI contract tests passed. Actual
  Linux execution and Windows CI remain separate gates.
- **Checked arrays** · `01992e0c16` and `68063a51c4` preserve the
  required finite check at the velocity producer. The Apple M3 and
  four-worker CPU rejected checked factor-two overflow at zero turns
  and kept prior output intact. Removing the check, checking the copied
  position or deferring the check to the loop failed on both devices.
  The development runs included ten decoded schedules, IEEE controls
  and a valid retry. They used cached dependencies from `4361710575`.
- **Callbacks and artifacts** · `acf5abc702` carries ordered checked
  targets into the shared emitter. `1a718e284a` exercises the common
  finalizer with changed producer, selector and wire evidence.
  `23f30e30ee` preserves each tuple column's checked store instead of
  replanning a cast that truncated 2.5 to 2. Its isolated engine run
  passed 1,161 tests. The temporal and activation audit exercised 150
  of 153 mapped controls on tree `7511d8997c`. The three flight-program
  controls and the fixed-candidate repeat remain open. Keep C-0603
  and the 34 addendum cases separate.
- **Execution and review** · All three original timeout cases passed
  on repeat with the same `1d83dd8a6d` binary and limits. Source and
  decoded PolyBench planning passed 300 checked and IEEE combinations
  at `6c399f9f30`. The [isolated first layer](https://github.com/mech-lang/mech/pull/1077)
  at `2b2e9af78f` passed 150 checked plan comparisons, the generated
  CLI input test and 19 local contract selections. Kernel execution
  and performance still need qualification. [PR CI](https://github.com/mech-lang/mech/actions/runs/53072132627)
  is separate from the combined checks. The permanent target is
  `b195551e26`. Keep #1030 in draft.

### Hosted inventory and first-layer CI

December 31. Both clean checkouts used `c9f24a94fc`, tree
`8a133503efb10f07926b6fd9ec6f85acb437617e`, on Apple M3 with
`nightly-2026-03-03`. The respective 76 and 74 test names matched
the earlier inventories exactly. Each explicitly selected test ran
once. Both reports contained original and decoded results. These
runs used the pinned input. Full benchmark inputs and timing remain open.

| Build | Ordinary | Explicitly selected | Test binary SHA-256 |
| --- | --- | --- | --- |
| Policy | 74 passed, 2 ignored | Same-binary k-nucleotide passed in 1,182.99 s | `1df5f35c59b01bf1ee7525907e351e6c882f89211aa081abeac28b04e2352581` |
| Host | 73 passed, 1 ignored | Linked processes passed in 327.25 s | `3b45712313fe4d88efc8d612823057ae994a362dcadcb77195d7bc04c7264f7e` |

- **Composition** · The separate 1,023-case native inventory remains
  open. The first 351 selections yielded 326 passes, 24 failures and
  one abort in a test observer that indexed an absent key loan. The
  source plan places a checked matrix conversion between `map/keys`
  and a private pack. Other cases fail at duplicate input bindings,
  constant selectors, finite input admission and cell-prefix selection.
  Keep these results separate from the focused native passes.
- **First layer** · [Draft #1077](https://github.com/mech-lang/mech/pull/1077)
  targets `b195551e26`. [Run 53072132627](https://github.com/mech-lang/mech/actions/runs/53072132627)
  checked out `ff6eb25c20`, with the same tree as head `2b2e9af78f`.
  It recorded 35 successful jobs, nine failures including two aggregate
  gates, and one skipped job. The seven direct failures cover checkout
  time, Windows paths, source lint inventory, distribution contracts,
  offline registry resolution, runtime snapshot storage and Linux
  imports of Apple-only helpers. The revised standard and full contracts
  passed locally with four and eight additional `math/exp` factories
  respectively and one additional specializer each. Require a fresh
  workflow on the repaired layer before promotion.

### Checked map keys and independent library clients

December 31 development checks on Apple M3. The fixed marker is unchanged.

- **Map ownership** · `5c24b7fe17`, tree
  `8cf2213d0b362c01126bbd2e2efba6ae8c253a69`, follows the selected
  conversion from the one-row key matrix to the open matrix shape.
  The conversion checks the original loan and factory at its own
  visit. Late materialization can spend only the remaining allowance.
  A substituted conversion was rejected before charging. Output denial
  preserved the old schema and a retry matched the canonical bytes.
  All 1,627 engine tests passed. The focused 22 include the 20 reported
  map regressions. Native checks passed 40 ordinary cases, six explicitly
  selected cases and nine automatic-product cases.
- **Retained input** · The six cases use
  [related-post-gen.mec at fe16a02fef](https://github.com/mech-lang/benchmarks/blob/fe16a02fef0965f3bbf52096fa8c538a29c4a893/suite/applications/related-post-gen.mec).
  Independent original and decoded plan inspection found three
  constructions from two lexical sites. The adaptive route and its
  two fallback expansions have separate owners. The tests now pin
  all three in order. Full workload execution remains open.
- **Native inventory** · The complete 1,023-case selection on the
  earlier `c9f24a94fc` binary recorded 820 passes, 201 failures,
  1 abort and 1 ignored. That total includes failures retested on
  later builds. Keep it attached to its own binary. Rerun on one fixed
  candidate after the remaining numeric and collection repairs.
- **Library boundary** · An isolated development tree
  `5ccac7ff5dc3d852a21008eaa9a619793256d655` exported MechDeflate's
  existing stored-block routine with the default compact policy and
  unchanged compile limits. C++ and Rust produced identical streams
  at eight sizes from 0 through 131,073 bytes. Independent zlib
  inflation recovered every input. C measured work, stack and live
  memory boundaries at one below, exact and one above. Stack was 384
  bytes for this entry. Two backing refusals preserved the previous
  bytes and site 7. Releasing the result allowed a same-context retry.
  C and C++ linked the archive. Direct Rust static linkage crashed in
  `mi_free`. Rust passed with the runtime isolated in a dylib exporting
  the same six C functions. Static Rust linkage and both production
  compressors remain open.
- **PR CI** · [Run 53076948599](https://github.com/mech-lang/mech/actions/runs/53076948599)
  tested `c16b7164aa` through merge checkout `37bdfd0948`.
  Static distribution and architecture checks failed. The local
  successor `13d46332a9` fixes two module paths, pins 169 archived
  drivers and checks the 163 generated include references in 155
  frozen copies. Mutations of the contents, paths and supplied
  children fail. The combined tree also needed the new numeric host
  generator digest from `d6759e2b9b`. All 23 retirement tests and
  the source scan passed at `cea6da85c6`.
- **Current objective** · Recover the exact selected address of the
  four-byte read at site 630 in the Level 12 release build. Repeat
  both production exports and their independent consumers. Keep
  [#1030](https://github.com/mech-lang/mech/pull/1030) in draft.
  No layer has landed on `integration/v0.4`.

### Machine frames and compiler decisions

December 31 development checks. Keep the last fixed marker above until
the replacement passes the complete run.

- `4361710575` accepted a stack cap of 8,239 bytes on the four-matrix
  input. The Apple Silicon disassembly showed a 288-byte wrapper and
  an 8,368-byte packed child live together. The 8,240-byte ordinary
  helper and the 336-byte fallback run separately. The peak is 8,656
  bytes. Six symbols use 23,724 bytes. Alignment adds 200 bytes to text.
  The single-product replay control peaks at 448 bytes.
- `e8f0aaa93c` uses retained machine frames, call edges and aligned
  object text to admit compact numeric exports. On `0802ef7ca4`, 36
  focused tests passed.
  The independent Apple Silicon object reader agreed with the reported
  8,656 stack bytes and 23,924 text bytes. Source and decoded products
  refused the cap one byte below each limit and accepted the exact
  limit and one byte more. Changing the calculation to take the larger
  of the parent and child frames failed the test at 8,368 versus 8,656.
- An explicit run of the ignored encoder profile on `0802ef7ca4`
  stopped at source identity. Benchmark recipe `d57e243e04` for
  `word-mismatch-order` pins the earlier codec (`653597f08f` SHA-256).
  The production library has changed (`5ac618919d`). This leaves
  historical profile replay open independently of public export.
- The shared copy helper regression passed on `0802ef7ca4`. Two thin
  flow tests failed before emission. The checker rejected a matrix
  element change and a missing binding in the graph reduction.
- On `4361710575`, 28 nested table and match tests and ten linked
  native tests passed. The linked runs included bytecode, retained
  output after denial and successful retry. Repeat these after moving
  checked, thin and managed admission to the common frame calculation.
- In isolated array builds the four-worker CPU and Apple M3 Metal
  rejected the overflowing checked velocity at zero turns. The tests
  caught removing the check, checking the copied position and delaying
  the check to the first iteration on each device. The local SDK needed
  the declaration workaround described below.
- In the isolated frontend the checker rejected missing, reversed,
  stale and differently specialized callback evidence before graph
  emission. Reversing only the emitted order changed GPS outputs from
  11, 22, 11 to 22, 11, 22 for source and decoded artifacts.
- On `1d83dd8a6d` the runtime with recovery and compute passed 1,001
  library tests, 52 constant binding cases, 479 graph tests and 69 source
  cases. One library test was ignored. The hosted policy binary passed
  74 ordinary tests with two ignored. Its explicitly selected k-nucleotide
  test hit the 900-second build deadline in the first client. A retry
  with a populated build cache is separate evidence.
- On the same revision, Apple M3 Metal passed nine F64 tests.
  Conformance had 487 passes, six ignored cases and three turn
  duration failures in the orbit and temporal comparisons. The
  repeat is recorded above.
- Checked entries (`31026c3eb0`), thin and hosted entries (`bcb207f4ed`)
  and managed, scalar, match and iteration entries (`dfa6a4f307`) now
  measure the live call chain from retained machine definitions. An
  isolated build using dependencies from `4361710575` passed 87 of 96
  focused tests. All 61 checked entry tests passed. The managed object
  reader agreed on 272 stack bytes and 19,040 text bytes. The nine
  remaining failures concern a missing numeric phase for a nested row.
  An append refines the row to one by n before the caller opens it again.
- On `6c399f9f30`, all 174 selected native tests passed. This run
  precedes the shared frame changes. On `7a31ea289c`, the native codegen
  contract, 102 CI contract tests and 22 progress tests passed.
- The ordinary hosted process suite on `1d83dd8a6d` passed 73 tests
  with one ignored. Selecting that case separately exposed a generated
  launcher reading private schema metadata. Prebuilding the policy
  launcher reproduced the same access error. Both launchers now share
  the descriptor's schema arena (`7a31ea289c`). The isolated repair on
  `d3f70c48f8` passed all nine generated library tests, including a
  separate run of the exact eight hosted tests. The two long linked
  cases and Windows CI remain open.

### Production export and admission checks

December 31 development results. The fixed-candidate rerun remains open.

- At `4361710575` the default Level 6 assembly reached 71,881 blocks and
  43,645 values. Under the Level 6 shipping limits the first refusal was
  loop 98, backedge 99 → 98. Of 269 nested regions still uncertified,
  255 lack an enclosing or sibling proof. The rest cover seven header
  writes, five tally spans, one stored block and one guarded read.
  The writer report separately identifies the deferred probe at 4017,
  relative token writer at 15409 and short parser at 49001.
- The public command also rejected the saved profile name at line 248.
  `2cb633f149` quotes literal keys and symbols containing underscores so
  they cannot be parsed as projections. The configuration now loads.
  Check both packages with the rebuilt parser.
- `6590444677` counts history work in the runtime tests. In the isolated
  89-test run a fresh call, retry and reuse each joined two workers,
  installed a page and consumed one group of four tokens. A stale floor
  installed a page but consumed no groups. One successful application
  also consumed two groups of eight tokens total. A linked production
  run still needs to demonstrate actual history use.
- The retained object measurement in `d6759e2b9b` gave 8,656 bytes of
  peak generated stack and 23,724 bytes of function code in the isolated
  source and decoded product probe. Both rejected the 8,239-byte cap.
  Recheck exact and adjacent limits in the full suite.
- The initializer change in `416b5924c0` passed six isolated example
  tests and 40 checks on CPU and physical Apple M3 Metal with the SDK
  declaration workaround below. Both zero and one step refused overflow,
  including the last lane, without replacing the prior output.
- In each of checked and IEEE modes 100 of 150 PolyBench programs reached
  the native plan in both artifact forms. Across all five sizes nine
  machine-local writes and the Jacobi-2D state payload failed per size.
  This is a compilation inventory. Execution comparisons remain open.

### First checked Level 12 object

December 31, 2026. These results describe development builds.

- The production Mech source, default parser and shipping
  `native-compile-limits.json` reached a single emitted object on
  Apple Silicon with the route dump enabled. The compiler at
  `65aa6edd7b` emitted 146,432 bytes of function bodies and 13,605 bytes
  of constant data. The object was 173,776 bytes. The guarded quotient
  now belongs to the exact general edge of the matrix read. The 67
  focused tests include changing its divisor and moving it before the
  guard. Both mutations lose that proof.
- `4361710575` requires object emission in the source and decoded block
  scan regression. The integrated negative test for dependent sources
  and returned rows passed at this revision. The frontend admitted both
  private comprehension widths and native planning rejected the ambiguous
  reaching origin. The assembled inventory remains a separate control.
- The 560 parser library tests, six incremental cases, 24 Draft 16 syntax
  cases, 14 streaming complexity tests and five streaming resource tests
  all passed after the bounded lookahead change.
- Both older #1030 hosted jobs reported the same ten failures. All ten
  ran and passed in the ordinary 74-pass development profile. The
  resizable recursive word-sequence and direct-set test already passed
  on the recovered baseline, leaving nine to repair. The new full
  Windows workflow enables long paths before checkout and compiles the
  portable iteration tests. All 102 local workflow contract tests passed.
  The Windows job still needs to run.
- The live source heads, PR bases and draft flags for 21 compiler PRs
  matched the review snapshot. For #1031 the historical base
  `ce6b77b561` and the live merge base `5f73cd70a4` differ by 256 commits
  already shared with #1030. The first array commit after that common
  history is `f991bb4e23`. Check the rehearsed resolutions before
  promoting any layer. The target remains `b195551e26`.

### Admission and hardware reproductions

- On `4361710575` the automatic product of four F64 matrices admitted an
  8,239-byte stack cap even though its arithmetic helper alone used
  8,240 bytes. Both original and decoded builds reported only the
  288-byte wrapper frame and its 2,104 code bytes. Check the peak live
  frames and distinct retained symbols before admitting an object.
- Isolated input-reader controls admitted all six nonfinite scalar and
  matrix cases. After `93aa020904`, both reader tests passed including
  signed zero and the smallest subnormal. Generated executables still
  need the same comparison.
- At zero iterations, the experimental checked FP32 ordered stream
  accepted twice 1.8e38 and twice 2e38 on CPU and Apple M3 Metal.
  Original and decoded resident execution rejected both at the first
  arithmetic node. The 1.7e38 and zero-factor controls passed. The
  local Metal driver needed SDK declarations for the precise math options.
- `ff8e46126f` validates the complete graph and producer links at public
  finalization. Previously a protected sample without its producer could
  be finalized and encoded, then failed decoding. `177063c11d` preserves
  derived payload units while a rendezvous is pending. Eleven isolated
  activation tests passed, including refusal on a change from centimeters
  to meters and reset with new inputs. Six focused graph checks passed
  with the same changes, including lazy selection and the guarded wire
  control. Repeat these cases in the full builds.

### Checked addresses and independent clients

December 31 development runs on the integration branch.

- The focused native suite passed 66 tests, including a folded SSA
  comparison at a matrix join and the terminal output lease. The
  production Level 12 source passed the address checks and then stopped
  on unsigned division. At `65aa6edd7b` the verifier identifies the
  selected quotient on the general edge of that same guarded read.
  The divisor, placement and destination must agree with its proof.
  Recheck object emission and execution before crediting the export.
- Five joined-text collection tests and all 11 hosted JIT example tests
  passed after the shared text consumer repair. The ambiguous returned row
  in `rejects_dependent_sources_and_returned_child_rows` failed with
  incompatible match result kinds. This does not establish the required
  checked-entry refusal.
- Profiling Level 6 preparation on 71,881 blocks and 43,645 values
  showed repeated full validation for map and reduction children.
  `c8e6d6d767` shares the current plan facts and derives one child
  inventory per forest. The production run still needs verification.
- The T15 callback selection and C-0603 runtime selection passed 79
  tests in 57.94 seconds. A separate 16-test client rerun passed in
  7.34 seconds. A GPS-dependent target returned 11, 22 and 11 through
  direct, aliased and inline calls. A constant timing claim failed.
  Independently compiled clients checked conversion, read and consume
  grants, and reply restoration across two refusals. Retry advanced
  the owner from serial 1 to 2 once. See `601047dea1` and `88aff6d565`.
- The formatted development checkout at `1d83dd8a6d` passed 506 core
  tests. Across development runs, 119 of 121 distinct test names in
  the 35 open rows have a passing observation. The two flight cases
  are outstanding. Name coverage alone does not qualify a route.

### Linked collection and recovery rechecks

December 31 development runs used the combined tree while work was
in progress. The two linked programs used different runtime builds.
Repeat them on the fixed candidate.

| Check | Observation |
| --- | --- |
| [Linked collection accounting](https://github.com/mech-lang/mech/commit/1d25deb5f9) | All 41 observations matched between source and bytecode. These covered 32 successful calls, six failures, two extent overflows and a skipped range. Neither linked executable included the parser or Cranelift. |
| Denial at site 23 | Both forms charged 100,684 work per failed call. The second child allocation refused with 63 bytes of payload headroom. Growth refused with 64. The calls freed all 1,432 and 1,512 temporary bytes respectively, preserved the prior 64-byte output, retried the same input and released the replacement. |
| [Suspension and recovery](https://github.com/mech-lang/mech/commit/6b4a3804c5) | All 1,152 engine library tests passed. The two-root test restored queue order after a second yield. It rejected missing and reordered roots, conflicting state, invalid positions and epochs, and missing or mistyped captures before installing a frame. |
| [Temporal and activation cases](https://github.com/mech-lang/mech/commit/69aee01e1a) | The 68 focused graph tests passed in 41.49 seconds. The 29 recovery tests passed in 38.48 seconds. These selections overlap. The activation, document state and Draft 16 syntax suites passed 10, 175 and 24 tests respectively. |
| A11 choice costs | The 16-input scalar chain requested 230,768,002 bytes in total and the fixed-row chain requested 586,965,988. The full isolated debug test peaked at 207,880,192 resident bytes. The macOS peak memory footprint was 182,862,448 bytes. Both process measures include setup and all tree sizes. |
| [Standalone timing and pattern matching](https://github.com/mech-lang/mech/commit/635342b1c4) | The isolated regression passed in a focused harness. A false match produced 60 twice with the same output schema in a document, an expression and constant, fixed and tick-bounded declarations, including bytecode. Undeclared GPS producers failed with matching diagnostics and ranges. The full standalone repeat is pending. |

The [public C tests](https://github.com/mech-lang/mech/commit/484b88b94e)
now read the two stack limits from the package manifest. They check the
exact limit, a one-byte shortfall, refusal with a one-byte memory budget
and reuse of the previous result as a prefix. Package execution is pending.

### Parser and dependent call rechecks

These are December 31 development runs. Each link identifies the change
under test. Repeat the affected gates after combining the changes.

| Check | Result |
| --- | --- |
| [Production parsing](https://github.com/mech-lang/mech/commit/7e3d8c7901) | Level 12 fell from 4,062,187 to 3,849,603 parser steps. Level 6 fell from 3,433,996 to 3,204,683. Both sources parsed without recovery under the original 4,000,000-step and 1,000,000-event limits. All 24 Draft 16 syntax cases passed. |
| [Nested accounting](https://github.com/mech-lang/mech/commit/1d25deb5f9) | The source test measured a 48-byte second owner descriptor. With 63 bytes of payload headroom the second child allocation failed. With 64 bytes the growth failed. The two calls released 1,432 and 1,512 bytes respectively and each retained the previous 64-byte result. Each spent 100,684 work. |
| [Dependent checks and counted calls](https://github.com/mech-lang/mech/commit/f50af6021f) | The verifier now reconstructs the expected size checks from the declaration. It rejects a removed pair or a redirected witness. All 66 selected CPU graph cases passed, including the consumed witness, retry and counted-stage timing. |
| [Recursive capture](https://github.com/mech-lang/mech/commit/91643e1a40) | The first full graph run passed 474 of 475. The indexed recursive argument had captured the initial row. The source checker now includes slice stems in free-variable analysis. The regression passed in isolation and all 475 CPU graph tests passed in 693.67 seconds on the repeat. |
| [Workflow contracts](https://github.com/mech-lang/mech/commit/3ce3f55229) | 231 local Python checks passed after four initial failures. This includes a Windows checkout regression. The [native policy split](https://github.com/mech-lang/mech/commit/478d4c83b1) added a separate deadline check. All 232 local tests passed on the repeat. |

See the [case ledger](draft16-platform.csv) for the per-case evidence.
A CPU graph run exercises source, compiled and decoded inputs with
optimization off and on. The standalone and device measurements are separate.

### CI and hosted execution rechecks

The December 31 development runs passed both distribution contracts,
560 syntax library tests, six incremental document tests and 24 Draft 16
syntax cases. The streaming stress tests are separate.

- The [safety audit](https://github.com/mech-lang/mech/commit/58118c55b5)
  passed after the [terminal lease](https://github.com/mech-lang/mech/commit/4f0d0479a7)
  stopped relying on a manual thread-safety assertion. Negative tests
  cover forbidden operations in files with approved unsafe boundaries.
- The [hosted benchmark](https://github.com/mech-lang/mech/commit/4de0195f1d)
  now uses the resident executor for its reference results. The separate
  register interpreter and generated dispatch table were removed.
  Repeat the example and check the linked hosts before qualification.
- The [Linux composition selection](https://github.com/mech-lang/mech/commit/5e8e2e0891)
  now checks 691 composition tests and 169 control-flow cleanup tests
  within 982 selected tests. The previous count was 655. Declaration
  and target-feature checks agree. Linux execution is still pending.

### Native read and hosted policy rechecks

December 31 development runs used the combined working tree. The links
identify the changes tested. The runs below do not qualify a single tree.

| Change | Observation |
| --- | --- |
| [Checked byte extents](https://github.com/mech-lang/mech/commit/482e15b71c) | 63 focused passes. A lower bound on the initialized count can establish an ordinal while leaving byte overflow unresolved. The optimizer now retains the comparison in that case. The library probe reached machine code and refused the selected matrix translation at read 2025. |
| [Record row conversion](https://github.com/mech-lang/mech/commit/eff756a30f) | All 10 template checks and 1,610 engine library tests passed. A fixed row requires identical record cells and independent open axes. |
| Assembled Level 12 encoder | Both forms lowered 44,935 blocks and 24,277 values. The inventory test passed with 125 local cursor proofs, 108 proved entry extents and 341 uncertified nested regions. It requires refusal of the unsupported plan. It does not exercise the library consumer. |
| [Native backend](https://github.com/mech-lang/mech/commit/7fff3103e1) | All 24 thin cases passed. The full hosted run retained all 76 names, all 65 prior passes and the same two ignored extended cases. The nine recovered cases cover option rows, tuple unpacking, pair indexes, recursive sets, aliases and dynamic ranges. |
| [CI contracts](https://github.com/mech-lang/mech/commit/3ce3f55229) | The code generation scan passed. The local workflow checks cover the pinned checkout, 13 shape witnesses, exact CLI selection and the new conformance test jobs. Hosted execution is pending. |
| [Trigger grammar](https://github.com/mech-lang/mech/commit/d5616025b4) and [shared observers](https://github.com/mech-lang/mech/commit/46e095328a) | 22 syntax tests passed. The CPU graph test checked equal arrivals in both orders and both observers firing together. Full executor and recovery qualification remains open. |

The hosted executable had SHA-256
`5a20eaf4edd7a58337a5721fe7d77ccf242aaaf2b643b7807ee57903fbe300cc`.
It ran with one test thread and the canonical native benchmark policy.

### Recovered checked execution

[Merge `6b043e1a21`](https://github.com/mech-lang/mech/commit/6b043e1a210a590225ce4ab3549b55c94285009e)
retains [the published tracker](https://github.com/mech-lang/mech/commit/0b91351a6a614560b2546c3d9af762cabadedd26)
and all eight commits through [`69678d73e0`](https://github.com/mech-lang/mech/commit/69678d73e0811bd3d68d676d70425333268d961f).
Its tree is `8389e08bad3709a1ed2b021bff11526023b20b24`. Only the tracking
documents differ from the recovered code. The following results are
from the recovered revision.

| Check | Result |
| --- | --- |
| Selected reads, operand proofs, guard ranges, row layouts, UTF-8 and loops | 62 passed |
| Linked and inventory suite | 8 passed, 2 failed |
| Invocation and append | Both forms charged 147 work per scalar call. Denied append freed all 1,368 infrastructure bytes. Dropping the retained output released its six bytes. |
| Filtered children | The child growth refusal occurred 32 bytes earlier than expected. |
| Assembled encoder | Both forms stopped at node 0 before the admission inventory. |
| Library encoder | The compiler could prove at least 547 initialized elements at site 3424. It could not reestablish the selected offset and four-byte extent together. |

### Checked encoder and borrowed output

The [combined revision `7e6ff08499`](https://github.com/mech-lang/mech/tree/7e6ff0849960584abca43916c1cf5783b08dacec)
has tree `8cf41d459c35729129186d007ba73f1f4ad366e1`. This series changes native checking and tests.
The engine, Mech source and native limits match `65acc3e996`.

| Full encoder proof | Earlier combined revision | Current result |
| --- | --- | --- |
| Loop bounds | 40 of 83 at `65acc3e996` | 83 of 83 |
| Effects | 325 of 653 at `65acc3e996` | 653 of 653 |
| Whole row transfers | 28 unresolved at `379901b6d7` | 1,817 of 1,817, including 40 views |

The checker follows the original row through checked shape conversions,
bounded parser replay and the initial zero row. It verifies each selected
field and owner lane against the compact layout. A private JIT slot is
no longer required to locate an embedded row. An absent current extent,
substituted owner or shifted projection still fails admission.

The 28-test native run at [`379901b6d7`](https://github.com/mech-lang/mech/commit/379901b6d7a837055f8b7707629e45d60b945b24)
had 27 passes. Its only failure was the missing whole-entry source
certificate. [`c135a3215d`](https://github.com/mech-lang/mech/commit/c135a3215d1330be6190750d1ace4449fd41e3f0)
passed that regression on original and decoded artifacts. The eight
invalid programs in the same test all reached the expected refusals.
That certificate permits code generation. The compiler must still
verify the selected reads before it can publish a runnable object.

At [`c26923d118`](https://github.com/mech-lang/mech/commit/c26923d11887bcfaa0d782998ff1220323e77c58),
all 40 focused library tests passed. They include the changed owner
lanes, the shifted projection and the difference between a comparison
and an arbitrary unsigned byte. The UTF-8 fixture now binds a local
name distinct from its input. It keeps the original input names,
output checks, failure origins and retries.

The original and decoded full encoders both stopped at site 5181 at
`c26923d118`. The same selected range proof now applies to the limit
on the success edge. The index must be at most the selected limit,
which can be 7, 14 or 15. All three are below the initialized length of 17.
An inclusive maximum of 16 passes. A maximum of 17 fails.

At [`09ef8df453`](https://github.com/mech-lang/mech/commit/09ef8df45309b0d533a4e92cce17052a7e032490),
41 focused library tests passed. The full encoder reached the read at
site 5163 in the source probe. The compiler reported a changed matrix
translation. This remains a compile refusal. No encoder executable,
throughput result or cost reduction is claimed.

The same candidate passed three borrowed destination tests. The compiler
checked the selected operand, output, byte element and shape before
carrying the owner's current status through an open row view. The view
adds no growth or write. Fourteen unsafe cases in each artifact form
were rejected at their original obligations, including stale owners
and a borrowed result. The harness also checked input roles after
renaming, definition table refusal and a successful retry.
The linked test progressed from `frame` to a failure on `plain`,
where a reserve changes the available private frame layout.

[`7e6ff08499`](https://github.com/mech-lang/mech/commit/7e6ff0849960584abca43916c1cf5783b08dacec) resolves
the loop's input from the ordinary pack and projection operations.
This removed the `plain` refusal. Both original and decoded programs
pass the reserve test. Replacing the payload on the backedge causes
the expected refusal. Prefix tests passed with renamed ports. The
source driver emitted all eight objects, including the stored-block
compressor. Check linking and execution separately. The repository
module layout check passed.

Use the [native test function and profiles](#commands-for-this-revision)
with these selections.

```sh
native_tests checked_nested_byte_table:: \
  mechdeflate_level6::mechdeflate_level6_prefers_a_longer_match_one_byte_ahead
cargo +nightly-2026-03-03 test --locked --offline -p mech-gpu --no-default-features \
  --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,canonical-native-benchmark-policy \
  --lib --no-fail-fast -- --test-threads=2 --nocapture production_reads::tests:: \
  joined_row_layouts_require_the_selected_owner_and_projection unsigned_guard_facts:: utf8_classes::tests::
native_tests compact_checked_destinations::payload_invariance_survives_reserve_but_not_a_substituted_backedge \
  compact_checked_destinations::borrowed_destinations_refuse_unproved_paths \
  compact_checked_destinations::public_roles_and_growth_come_from_the_program \
  compact_checked_destinations::inventory::typed_definition_permission_is_explicit
native_tests compact_checked_invocation::linked_source_and_decoded_checked_calls \
  compact_checked_destinations::linked_generic_and_stored_destinations
```

### Cache carry and rewind

The [combined compiler](https://github.com/mech-lang/mech/commit/65acc3e99668bfc08d334561a5b7f8fa0999484f)
has tree `8b76b88fc38b407ebe3302b702c22813ddc62214`. It includes
[the engine change from #1030](https://github.com/mech-lang/mech/commit/6572a9923d7702680dabcd924f76d29492f69d2e).
The compiler uses the same lookup for a tuple item and a constant
record field in the owner and data analyses. Data provenance alone
grants no private buffer ownership. The tests cover ordinary and
private field reads, a join with different row extents and guarded
variant payloads, on original and decoded artifacts.

A local experiment that removed the checked seed conversions
exceeded the native comparison budget on the longer match. It
required 1,050,593 units against a limit of 1,000,000. The candidate
keeps the conversions and the original budget. The scan follows the
row view to its initializer and verifies ordering before use.

The earlier 28-test run at `203d267ede` passed 26. Both failures
were in `checked_block_scan`. One stopped at the full encoder assertion.
The other stopped at the deliberately broken slide schedule.
The focused follow-up checks use the [engine and native commands](#commands-for-this-revision)
below, with the following native filters.

```sh
native_tests checked_block_scan_executes_cache_and_progress_witnesses \
  mechdeflate_level6_prefers_a_longer_match_one_byte_ahead
native_tests checked_block_scan_production_premises_follow_the_public_caller
native_tests checked_block_scan_keeps_unproved_cache_payload_and_cursor_closed
```

The first command passed both tests. The original and decoded
artifacts agreed on the 258-byte cap, full block (12) and rewind
(8, 7, 2, 1). The second command passed all 11 mutations in
both forms. It deliberately changed caller positions, append limits,
cache carry, slide scheduling, rewind and allocation. Each change
caused the expected refusal. The third command still failed at
line 272 because the encoder lacked its whole-entry certificate.

On the unmodified encoder, the checked compilation report for
`scanned_cursors[14]` now records `entry_premises_discharged = true`.
Collection 1 finishes at 165 before the cache view at 289. The write
bound is 1,500,513 entries. The checkpoint write is at 2334. The
carry loop reads at 8280 and writes at 8295. The rebase schedule
retains the next slide and caps the first slide at 32,768.

The whole-entry assertion still requires `closed_row_scan` before
its negative controls can run. The first incomplete scope in
`production_resources[14]` is loop 31. Visit counts, effect bounds
and ownership remain separate obligations. The focused checks do
not replace the full native suite or hardware qualification.

### Recursive calls and compression

The common compiler change is [#1030 at `31f7a438cb`](https://github.com/mech-lang/mech/commit/31f7a438cbd4e86591e76ddd5b752bd3f6375b1a).
The [combined candidate `203d267ede`](https://github.com/mech-lang/mech/tree/203d267eded973aa189e46ca3873cc422496d73c)
has tree `a3a5269e75285a9eaf6d1d046f6fd6ed2340f762`. All seven changed
engine files match across the two branches. The combined candidate
also updates the checked native compiler and Mech DEFLATE library.

A multi-argument recursive match can reuse its subject as the frame.
A fixed matrix may fill an open matrix parameter only with the same
element kind and matching axes. The resident binder also checks the
resolved dimensions and dense storage. The new test enters the same
two-arm match on original and decoded artifacts with optimizations
off and on. It checks successful calls, depth failure and rollback.

The compiler previously counted operand visits, inlining and generated
sites against one 4,096-unit counter. It now checks three separate
limits across all handlers in the entry. Ordered expansion and
projections share 4,096 sites. Calls and operands use the existing
control ceilings of 65,536 and 262,144. This changes compiler admission.
The runtime work and memory limits are unchanged. Tests cover the last
admitted unit, a refused request, switching handlers, and a 5,000-cell
literal. Only the embedded whole-library tests double parser fuel
and event capacity to include unused declarations.

The native checker tracks the row definition behind a checked width
conversion. The frequency, permutation and pricing checks share the
rule that the loop and bounds checks must both precede the read.
The terminal arm must return zero. Mutations cover a stalled index,
a substituted row, a terminal read and nonzero terminal values.
Level 6 now shares artifact construction with the other embedded tests.
The obsolete small-input functions and the duplicate guarded-read
checks were removed.

The block scan execution test passed on `203d267ede`. The original
artifact and the decoded program both returned 12 for the full block
and (8, 7, 2, 1) for rewind. The unmodified full encoder failed a
separate assertion in `checked_block_scan_keeps_unproved_cache_payload_and_cursor_closed`.
The report lacked `whole_entry.source_certificate = closed_row_scan`.
That test stopped before running its mutations. No whole-entry or
full Level 6 round-trip pass is claimed.

#### Commands for this revision

Use separate target directories for the two branches and for the
native policy profile. Set `CARGO_INCREMENTAL=0`,
`CARGO_PROFILE_TEST_DEBUG=0` and `CARGO_PROFILE_DEV_DEBUG=0`.
The engine command applies to both revisions.

```sh
cargo test --offline --locked -p mech-engine \
  --features full_compiler,serde,native-artifact,sequence_buffers,mech-core/full \
  --lib --test canonical_source_completion --test canonical_document_state \
  --test activation_resident --test canonical_source_collections \
  --test canonical_source_semantics --test canonical_type_contract \
  --no-fail-fast -- --test-threads=2
```

Run the following on the combined candidate. The last command runs
the longer Level 6 round trip independently.

```sh
cargo test --offline --locked -p mech-stdlib --features full_compiler,native-artifact \
  --test source_map_lookup_contract --no-fail-fast -- --test-threads=2
native_tests() {
  cargo +nightly-2026-03-03 test --locked --offline \
    -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu \
    --no-default-features \
    --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy \
    --test canonical_artifact_program --no-fail-fast -- --test-threads=1 --nocapture "$@"
}
native_tests checked_nested_byte_table:: \
  mechdeflate_level6::mechdeflate_level6_prefers_a_longer_match_one_byte_ahead
native_tests mechdeflate_level6::mechdeflate_level6_roundtrips_blocks_and_preserves_prefix
```

#### Native policy results

The local 76-case run on [`812cd8e177`](https://github.com/mech-lang/mech/tree/812cd8e177bc8b08a8d8fa0c7f7c7efe1cc5f424)
had 65 passes, nine failures and two ignored. The word-set conversion
and open-matrix length cases passed. Seven failures were source
refusals. Two object metadata tests disagreed on storage slots.
Inventory used nine with two expected. Dynamic ranges used eleven
with ten expected. The output line counts matched. The two ignored
tests cover extended k-nucleotide runs.

At `203d267ede`, all nine failures reproduced with the same diagnostics.
One more program failed before execution. The standalone emitter
rejected the conversion from a fixed row to a recursive parameter with
open dimensions. This run had 64 passes, ten failures and two ignored.

At [`6a51dfeee0`](https://github.com/mech-lang/mech/tree/6a51dfeee02f1fca5bfade20cba08028cc65260c),
the compact and standalone emitters share one check for an unchanged
row element kind and two independent, unrestricted target axes. The
standalone emitter then uses its existing ownership-aware copy. The
recursive row test passed with its original assertions. The suite
returned to 65 passes, nine failures and two ignored. All nine failing
names and diagnostics match `812cd8e177`. The new tree is
`3fbb977e10be6c1420f5794e50c4f507af5329ad`. Only three native
code generation files changed from `203d267ede`.

On the same revision the production encoder reached the scan with
the ordinary and caller checks present. The first missing proof was
the match cache allocation. The checker looks for the cache directly
among collection outputs. Verify the underlying initializer and its
ordering through the checked conversion before authorizing the
write bound. The complete encoder remains unqualified.

```sh
mkdir -p target/native-plan-logs
python3 -B scripts/run-native-plan-stage.py --stage canonical-policy-compile --timeout-secs 1080 \
  --record-test-executable canonical_hosted_artifact \
  --test-executable-file target/native-plan-logs/canonical-policy-executable -- \
  cargo +nightly-2026-03-03 test --locked --offline \
    -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu \
    --no-default-features \
    --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy \
    --test canonical_hosted_artifact --no-run --message-format=json-render-diagnostics
python3 -B scripts/run-native-plan-stage.py --stage canonical-policy-contracts --timeout-secs 480 \
  --test-executable-file target/native-plan-logs/canonical-policy-executable -- \
  --test-threads=1 --nocapture
```

### Checked map calls and aliases

[Combined compiler `2fbe259a35`](https://github.com/mech-lang/mech/tree/2fbe259a356b89e50bf1ba507f92aa3866802847)
has tree `155decc7090bad9844f1be40c1c1c74e7f7cde52`.
All 11 engine files changed in [#1030 at `301afb9ac2`](https://github.com/mech-lang/mech/commit/301afb9ac268abad65ffdcc4fa35f4680e69684b)
match the combined copy. The source checker evaluates the key before
the map, binds both to `map/contains-key` in formal order and checks
the extra `logic/not` for `∉`. An annotated destination supplies the
types of an empty `map/new()`. Named and inline records agree on
dynamic map sizes and retain independent array dimensions.

| Suite | At `f4f1cb518e` | At `2fbe259a35` |
| --- | --- | --- |
| Engine library, native profile | 1,585 passed, 20 failed | 1,607 passed |
| Activation, document, collection, source and type integration | 413 passed | 413 passed |
| Standard library map lookup with decoded execution | Outside the comparison | 3 passed |

Comparing the 2,018 prior engine tests by suite and name found zero
missing, ignored or newly failing cases. The two added tests check
that an alias retains collection cardinality and that the verifier
rejects changed argument order, missing negation and the wrong operator.
The public cases include empty maps, a wrong key type, signed zeros and
a state machine that counts substrings at seven widths.

Use the [engine command below](#checked-shapes-and-native-buffers) at
`2fbe259a35`, followed by the standard library test in the same checkout.

```sh
cargo test --offline --locked -p mech-stdlib \
  --features full_compiler,native-artifact --test source_map_lookup_contract \
  --no-fail-fast -- --test-threads=2
```

These tests leave #1055, C-0603, both reactive ledgers, hardware
qualification and review open.

### Checked shapes and native buffers

The [combined source](https://github.com/mech-lang/mech/tree/f4f1cb518e9ea021351405a9799f0b1629cda46b)
includes the [#1030 change](https://github.com/mech-lang/mech/commit/85c26de4bd7a3f51af79b7abd9e02ff394397c01).
The source tree is `a951695c04e59b39e6939da775dd7205c410f458`.
Run the following from the combined checkout.

```sh
cargo test --offline --locked -p mech-engine \
  --features full_compiler,serde,native-artifact,sequence_buffers,mech-core/full \
  --lib --test canonical_document_state --test activation_resident \
  --test canonical_source_collections --test canonical_source_semantics \
  --test canonical_type_contract --no-fail-fast -- --test-threads=2
```

The comparison at [the previous candidate](https://github.com/mech-lang/mech/tree/0a74bdc5d027ca60564b032b83db15e44c8d97a3)
used the same feature set with `--lib --test canonical_document_state`.
It had 1,583 library passes, 20 failures and 169 document passes.
The new document tests exercise live widths of 2, 3 and 2 in order and
reject incompatible closed shapes and element types. Neither run
qualifies standalone execution, hardware or the full temporal ledger.

### Scope of the compact compiler comparison

The six layers above and these 15 earlier PRs account for the 21 compiler
PRs in the review. Compared with [#1024 at `0dcba62963`](https://github.com/mech-lang/mech/tree/0dcba629630551a7a63a104ece57eb891c66a26a),
eight earlier heads are ancestors and seven have diverged. The checked
invocation work shares the same native plan and entry implementation as
the other compiler layers. Verify capabilities in the combined build
before closing or retiring a branch.

| PR | Reviewed head | Scope | Commits outside #1024 | Matching patches among those commits |
| --- | --- | --- | ---: | ---: |
| [#1002](https://github.com/mech-lang/mech/pull/1002) | [`479ec57243`](https://github.com/mech-lang/mech/commit/479ec572434ccdd4722d4fbd241723f7aad79c96) | Own compact function IR through machine publication | 0 | 0 |
| [#1003](https://github.com/mech-lang/mech/pull/1003) | [`fe844d6aa0`](https://github.com/mech-lang/mech/commit/fe844d6aa04c46ca8b92e5f102e790610f6a8183) | Resolve compact compiler settings as typed choices | 1 | 0 |
| [#1004](https://github.com/mech-lang/mech/pull/1004) | [`4b1de1d321`](https://github.com/mech-lang/mech/commit/4b1de1d321e5cfc6266be1fd3001893a6a6c0c74) | Expose typed compact requests with v3 input identity | 3 | 0 |
| [#1005](https://github.com/mech-lang/mech/pull/1005) | [`11657e7c5e`](https://github.com/mech-lang/mech/commit/11657e7c5e8b8bf182a7f0aaa910266bf9854055) | Qualify compact policy on numeric phases and the encoder | 4 | 0 |
| [#1006](https://github.com/mech-lang/mech/pull/1006) | [`1efa577980`](https://github.com/mech-lang/mech/commit/1efa577980073c85a6c2ceef0c89e16031988fa9) | Save Mech compiler profiles and package compact artifacts | 6 | 2 |
| [#1008](https://github.com/mech-lang/mech/pull/1008) | [`5d7baf815a`](https://github.com/mech-lang/mech/commit/5d7baf815a028e2034140833fca1836568141bc5) | Bound compact native heap backing with a shared memory account | 11 | 7 |
| [#1010](https://github.com/mech-lang/mech/pull/1010) | [`22813a3056`](https://github.com/mech-lang/mech/commit/22813a3056089bf3bddb228d2714e8759608ffe9) | Add checked compact invocation for finite scalar and byte programs | 15 | 9 |
| [#1013](https://github.com/mech-lang/mech/pull/1013) | [`14714fe187`](https://github.com/mech-lang/mech/commit/14714fe1872ae62231a381490bd5aa5a666fc37a) | Support bounded byte loops in checked compact invocation | 24 | 17 |
| [#1015](https://github.com/mech-lang/mech/pull/1015) | [`53249669d0`](https://github.com/mech-lang/mech/commit/53249669d0b12e049f9cb00209c91b242c8a1b4a) | Support borrowed byte destinations in checked compact programs | 0 | 0 |
| [#1016](https://github.com/mech-lang/mech/pull/1016) | [`fc862aaca3`](https://github.com/mech-lang/mech/commit/fc862aaca3e2a39da56f64722867704992e418c5) | Admit checked byte comprehensions and counted ranges | 0 | 0 |
| [#1017](https://github.com/mech-lang/mech/pull/1017) | [`ac0eb42c60`](https://github.com/mech-lang/mech/commit/ac0eb42c60784cc42413fb5e46e06c9271a446bb) | Admit checked unsigned row collections | 0 | 0 |
| [#1018](https://github.com/mech-lang/mech/pull/1018) | [`d2a2d39741`](https://github.com/mech-lang/mech/commit/d2a2d39741ee2ce98a9416c859305e7b7b463746) | Compose checked collection bounds and ownership | 0 | 0 |
| [#1019](https://github.com/mech-lang/mech/pull/1019) | [`8fd7ad1082`](https://github.com/mech-lang/mech/commit/8fd7ad10821c53fbeeff4a95fa2f641edbd94b5f) | Prove checked countdown Tails around private collections | 0 | 0 |
| [#1022](https://github.com/mech-lang/mech/pull/1022) | [`d1ada136d3`](https://github.com/mech-lang/mech/commit/d1ada136d378cb15ce6e28ee577600a1653211da) | Prove compact table, history and writer bounds from the input program | 0 | 0 |
| [#1023](https://github.com/mech-lang/mech/pull/1023) | [`5b4f0adeab`](https://github.com/mech-lang/mech/commit/5b4f0adeab2fb21efc732fdc3358d3a4d708bc37) | Compile byte-call work formulas and reuse one charged registry per context | 0 | 0 |

All seven divergent heads are ancestors of or equal to #1013.
Of its 24 commits outside #1024, 17 have matching patches and four
are merges. The other three changes are accounted for as follows.

| Commit | Disposition in the combined compiler |
| --- | --- |
| `fe844d6aa0` | [Updated both lockfiles](https://github.com/mech-lang/mech/commit/43f644b965) to pin-project-lite 0.2.19. The locked offline dependency tree resolves. |
| `4b1de1d321` | [Restored the shallow checkout](https://github.com/mech-lang/mech/commit/3ce3f55229) for the static mutation job. |
| `22813a3056` | The shared host driver supplies invocation origins through `write_driver_with_constants`. The compiler already includes the corresponding preparation change. |

The counts overlap across PRs. An identical patch establishes a source
match only. Track checked export, budget refusal, charged repetition,
history reuse and the second compressor under [#1073](https://github.com/mech-lang/mech/issues/1073).
Check ownership and array scheduling in the same build under
[#1074](https://github.com/mech-lang/mech/issues/1074).

[Current evidence](#activation-triggers-and-pattern-matching) ·
[Checkpoint history](#compiler-checkpoint-history) ·
[Shared compiler work](https://github.com/mech-lang/mech/issues/1034) ·
[Native failures](https://github.com/mech-lang/mech/issues/1055) ·
[Draft PR](https://github.com/mech-lang/mech/pull/1030)

Run `python3 -B scripts/draft16_merge_progress.py --status` to read this
checkpoint and check the source revision. At each checkpoint, move the last
measured result to **Previous**, update **Current**, name the next test or
decision and link the evidence. Mark any aborted suite as incomplete.
The Boolean and other standalone rows add up to the standalone switch row.
Each remaining milestone has its own finish line.

## Measurement scope

[PR #1030](https://github.com/mech-lang/mech/pull/1030) is a draft. The
[tracker](https://github.com/mech-lang/mech/issues/1032) and
[case ledger](draft16-platform.csv) separate reproducible outcomes from open
requirements. This comparison starts at `ce6b77b561` on
`codex/type-system-draft16`. The base is `2c084ec712` on
`codex/clbg-native-unification`. Both matched the reviewed revisions when
fetched. The specification date is 21 December 2026. MechScript is deferred.

See the [compiler merge tracker](#compiler-merge-tracker),
[verification percentage](../draft16-implementation-plan.md#work-list-for-pr-1030),
[source and serialized clients](#source-and-serialized-clients),
[measurements across suspension](#measurements-across-suspension),
[powers of measured values](#powers-of-measured-values),
[measurements as collection keys](#measurements-as-collection-keys),
[dependent intervals across calls and turns](#dependent-intervals-across-calls-and-turns),
[checked intervals and measurement contracts](#checked-intervals-and-measurement-contracts),
[ordered calls and optional inputs](#ordered-calls-and-optional-inputs),
[integer ranges and live failures](#integer-ranges-and-live-failures),
[owners, callback versions and suspension](#owners-callback-versions-and-suspension),
[consuming inputs](#consuming-provider-inputs-in-a-resident-turn),
[exported call obligations](#what-a-client-can-check-without-the-body),
[kind arguments and lexical captures](#kind-arguments-and-lexical-captures),
[public sizes across opaque calls](#public-sizes-across-opaque-calls),
[matrix storage and numeric receivers](#matrix-storage-and-numeric-receivers),
[provider assignments and shared observations](#provider-assignments-and-shared-observations),
[counted calls and recursive observations](#counted-calls-and-recursive-observations),
[ordered evidence and linked source identity](#ordered-evidence-and-linked-source-identity),
[shared result checks and ordered presentation](#shared-result-checks-and-ordered-presentation) and
[restart and recovery checks](#restart-after-a-lost-reply) for the latest results.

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
construction and execution. Bytecode remains version 1. Graph revision 19
carries opaque outputs and state. Graphs without this metadata retain their
earlier revision. See [nominal publication and checked quantities](#nominal-publication-and-checked-quantities).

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

This section records the earlier migration. See the [current compiler
routes](#standalone-expressions-and-state-machines) for the later removal
of the separate expression walker.

* The public checker and runtime share the canonical root collector and
  dependency resolver. `needs_type_environment` and `lower_linked_types`
  still select the semantic path for the closure. Both paths use the same
  [enum schema and constructor routines](#nominal-identity-and-enum-declarations).
  General match and payload coverage remains open in
  [#1034](https://github.com/mech-lang/mech/issues/1034).
* Ordinary declarations still use `DocumentFunctionPlan`,
  `function_kinds.rs`, `emit_catalog_operator` and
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
| §10.1 · Imported scan | Internal compiler error, kind declaration has no name | Width 1,080, first reading 2 mm before and after transfer and from a second owner. Reject stale access, inspection, private construction, plain row argument, width 1,079 and 30,001 mm |
| §10.2 · Generic rate | Exact 5/1 | Caller unit preserved in the quantity fixture |
| §10.3 · Complex impedance | Compile refusal, unsupported scalar representation | Exact `(11/5, -2/5)` ohms, then `(2.2, -0.4)` after explicit approximation. A live zero current aborts twice and leaves the old result visible. |
| §10.4 · Clock and scene with a supplied scene value | Host refused admission, time provider unavailable | Snapshot and driven inputs yield 67.5° and 73.5°. Missing scene authority prevents reads and delivery |
| §11.9.1 · Writer and checked division | 10 → 5, one delivery, second turn aborted | Ordering, retry and grant controls pass. See the [combined owner and restart tests](#restart-after-a-lost-reply) for later evidence |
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
one additional `core/assign`. For closed columns, see the [standalone code
inspection](#standalone-matching-unit-columns). The compact target
still refuses the retained initializer.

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


### Authority, calls and ordinary declarations

| Commit | Added | Removed | Removed or consolidated | Still separate or limited |
|---|---:|---:|---|---|
| `2e84bf8ce6` | 269 | 0 | §10.4 counted host test for a snapshot and two driven frames | Test provider supplies the scene |
| `b4d7366e22` | 33 | 0 | Five bit-level scaling checks and four cancellation forms | Does not cover every representation |
| `d3b42756b8` | 102 | 7 | Aligned seven design references | Documents alone establish no runtime behavior |
| `662fa08bd7` | 88 | 51 | Formatting limited to changed hunks | Repository-wide formatting still fails |
| `19beaac9d1` | 193 | 159 | Deleted positional writer recognition and a packet argument walker. Reused checked target identity and the current slot environment | Tick effect boundaries and text emission still have separate handling |
| `057ca3d91e` | 160 | 0 | Paired compact and named syntax across delimiters, formatting and body-free imports | Nested forms need more negative coverage |
| `f229f4a0a1` | 353 | 215 | Shared context-input validation. Removed permission pooling across bindings to the same resource | Provider registration, grant admission and revocation remain separate runtime duties |
| `b55a2fd95a` | 450 | 78 | Shared integer edge checks and core bound arithmetic. Deleted the linked scalar endpoint calculation | Ordinary argument and operator planning still differ from checked calls |
| `4ee91e5efd` | 149 | 40 | Reused callable resolution for immutable aliases and shared represented-kind validation | General runtime reification remains open |
| `15c856319b` | 167 | 48 | Checked lambdas use existing specialization and body emission | Captures must be closed constants. General closure conversion remains open |
| `0d9bf55d99` | 56 | 26 | Both routes consult the selected catalog. Removed the linked fallback to declarations outside the selected build | The linked checker still supports a smaller set of signatures |
| `be3332a9e3` | 101 | 0 | §11.1 production controls and a specific local transfer-marker error | Outcome parity does not imply identical diagnostic spans |
| `96d3f84600` | 24 | 10 | Formatted the six remaining touched regions | Unrelated formatting excluded |
| `72550dbfc1` | 39 | 13 | Moved resolved operator lookup into the existing arithmetic builder. Operator and named-call paths share overload validation | Operators can use the maintained inventory. An explicit named call requires a visible export |
| `3e26ed111a` | 104 | 17 | Shared executor setup for floating boundaries and call parity | Provider and decoded nonfinite input validation needs separate coverage |
| `cb62f90f9c` | 60 | 0 | Exercised each width and unit at four argument sites | The callback form uses a named alias |
| `0c99994624` | 133 | 30 | Unified module fixture resolution for positive and negative cases. Tested constructor authority separately from inspection | Publishing an opaque result remains unsupported |
| `ca205ca3ca` | 109 | 28 | One SemanticBuilder helper records the program result and its public output index. Deferred interactive tick publication and removed hand-built result descriptors | Packet-only handlers still have separate binding and scheduling |

Commit `dde2fd5d59` adds one feature guard without removing lines.
It limits the external callback selector to builds containing the routing
API. The change does not alter type decisions.

Across the implementation from `ce6b77b561` through `dde2fd5d59`,
83 files changed (+6,220/−2,393). Crate sources under `src/*/src` changed
by +3,427/−2,261. The `typed*.rs` group changed by +856/−1,169, a net
reduction of 313 lines. The migration keeps a single execution graph.
Separate frontend decisions listed above still need to converge.

| Reproduction | Observed before repair | Production control after repair |
|---|---|---|
| Omit a context input and send to `@out` inside a function | Plain source accepted the call with zero effects. A unit declaration changed admission | Called and unused functions fail before provider planning with or without a unit |
| Send through a read-only binding | CLI printed `hi` with one effect | Rejected before access. A sibling with a wider view cannot grant a missing right |
| Add 8 and 3 from `u8:1..=10` inputs | Ordinary activation failed with `InvalidOutput` even for the unconstrained sum | Bare sum yields 11. A receiving upper bound of 10 rejects at compilation. Two failed live stores preserve the prior 6 |
| Alias a concrete function with `g := double` | Ordinary call failed with `unknown-function` | Direct, chained and annotated aliases return 6 for input 3 |
| Store `<string>` in `<<u8>>` | Ordinary compilation accepted it | Represented-kind mismatch rejected |
| Apply `y => y * 2` to 3 | Missing checked function argument | Direct, named and forwarded cases return 6. Live captures refused |
| Add an unrelated length to a call of disabled `math/tan` | Linked compilation admitted an unavailable catalog export | Both reject in the limited CLI build. Enabled math operations remain available |
| Call a logger directly or move its context parameter | Unknown scalar `@out` or unsupported signature | Direct and reordered calls retain grants, ordering and replacement checks |

The first export check also applied to operator syntax. That broke the
compiler-only and full engine comparison with an empty catalog. At
`be3332a9e3` both rejected `a + b` as an unknown `math/add`. The
corrected test `closed_quantity_graphs_share_the_f64_operator_only_at_identical_scale`
checks the linked and ordinary arithmetic graphs together with an explicit
call to an unavailable named function. The compiler still validates
the overloads before emitting an operation.

### Additional production cases

The §11.1 regression harness starts each example twice, alone and after
a length declaration. It checks both delimiters, generic identity, fixed
and repeated input axes, interval widening, receiver overflow, remainder,
returns, compound integer division, tuple patterns, explicit logger access,
function values and transfer diagnostics. The heading case checks the
constrained value 90. It does not prove that every redundant guard was
eliminated. Each negative case requires a type or authority diagnostic.
An unsupported graph operation is a separate outcome.

The §11.4.1 harness uses the same two length units with explicit arguments,
live bindings, selected row elements and a named function alias. Of 64
combinations, 32 require a lossless-call rejection. The 32 positive cases
check the stored binary64 bits on all three loading routes and both
optimization settings. Stored 1.3 feet gives `0x3fd95bff04577d96` meters.
A separate open literal test gives `0x3fd95bff04577d95`. The new floating
boundary controls also check each input bit pattern before executing a
turn. Halving the smallest negative subnormal yields negative zero.
Multiplying the greatest finite input by two gives an arithmetic failure
on two attempts, preserving the original publication.

A private kind, a kind-only export and a constructor export carry different
rights. The calendar tests exercise all three, including passing a valid
month to a function defined in the producer. To reproduce the original
publication failure at `0c99994624`, run `mech run app.mec` with the following input.

```mech
<month> ::= <u8:1..=12>
m<month> := 6
m
```

At `0c99994624` the final result fails graph emission with
`unsupported-checked-call` for publication of a private representation.
The same declaration followed by an explicit `raw<u8:1..=12> := m`
in its owner and a final `raw` returns 6. Importing only the constructor
does not authorize that unwrap. The current result preserves type identity
and keeps the payload private. See [#1062](https://github.com/mech-lang/mech/issues/1062).

### Result identity across loading and stepping

At `0c99994624` the checked counter printed `[0 0]` without a quantity
and `f64 1` after prepending `distance<m> := 1`. Omitting the final
reference or inlining the matrix had the same discrepancy. The initial
loader returns the first published output. The linked tick compiler
published interactive bindings before the program result. A query of
the already loaded result could miss the bug.

The compiler now publishes the checked expression or last accessible
value first. The common builder records the result's output index.
The output key follows that index and intermediate bindings remain
available by name. The new control compares the value returned from the
loader with the active result, checks the named length, and expects
`[0 0]`, `[1 2]` and `[2 4]` over activation and two ticks.
Recompile affected graphs. Older bytecode preserves the order it encoded.
The artifact schema and codec versions are unchanged.

## Nominal publication and checked quantities

This comparison starts at `46db3292cb` against the same `2c084ec712` base.
The change through `ed85b5dda5` is +1,904/−276 over 54 files including
tests. Within `src/*/src/*` it is +1,449/−205. The six changed
`source_semantics/typed*.rs` files contribute +155/−49. Individual commit
counts include changes to lines subsequently revised.

| Commit | Added | Removed | Decision now shared | Remaining boundary |
| --- | ---: | ---: | --- | --- |
| `2e6b1871a9` | 562 | 89 | Tick and ordinary outputs use one nominal identity rule. Publication retains the private value for equality and exposes its identity. | An affine value needs an owner transfer. Compact standalone outputs lack this interface. |
| `be1638f733` | 6 | 6 | The assignment traits use the same scalar feature gates as the assignment catalog. | Check smaller distributions separately. |
| `ecf39bd735` | 29 | 11 | The retained numeric token distinguishes an exponent from an integer suffix for both consumers. Removed the adapter-only decision. | Other literal context still differs between frontends. |
| `670bdf428c` | 871 | 60 | Constant encoding and resident storage share the scalar codec. Complex arithmetic uses the core representation and scaling rules, with one graph emitter for both frontends. | Complex arithmetic runs on the host. Matrix mapping currently needs fixed axes for scalar-only kernels. |
| `a2963c9abb` | 3 | 3 | Test the canonical exponent and reject a malformed suffix separately. | Syntax test only. |
| `ba18d004f0` | 201 | 63 | Borrowed inputs and decoded constants use the same recursive finiteness predicate. Complex operation outputs also pass the finite boundary. | Verify every provider and aggregate path in #1043. |
| `3efced0050` | 241 | 74 | Component lookup follows lexical resolution. Both graph paths use the selected component operation and shared emitter. | The broader catalog and substitution decisions in #1034 remain. |
| `3e05295004` | 18 | 8 | Check both observations independently and reuse the copyable input of `pack`. | Test only. General partial moves remain open. |
| `ed85b5dda5` | 24 | 13 | Use the same quantity feature for compiler support, resident registration and kernel binding. Removed the secondary per-representation feature veto. | Hosts linking only artifacts choose which operations to include. |

### What the new probes observed

| Program or input | Earlier stage | Current observation |
| --- | --- | --- |
| Direct `month(6)`, implicit constructor and imported forwarding | Private representation refused at emission | `<opaque>` with the same nominal identity for the same origin. A different month compares unequal. A different origin has a distinct key. Failed candidate updates preserve the old snapshot twice. |
| §10.1 scan client | Only the successor observation was asserted independently | Three public outputs each return 2 mm. Width 1,079, 30,001 mm, stale use, plain rows and both privacy violations fail before activation. |
| §10.3 exact impedance | `unsupported scalar representation` at `46db3292cb`. At `3e05295004` the full runtime passed but the CLI failed activation with `MissingResidentFactory` for `core/complex-add`. | The ordinary CLI prints `tuple (11/5, -2/5)` in both modes. `cr64` uses a pair of reduced rationals with a semantic key. A plain pair gains no arithmetic. The explicit `Ohm_c64` store rounds each component independently. |
| Live voltage and current | No executable graph at `46db3292cb` | Changing current to 1 A produces 3 and 4 ohms. Two zero-divisor attempts preserve the exact or rounded pair. Both real and imaginary overflow variants retain prior state and stage zero actions. |
| Nonfinite constants or host inputs | Two public fixtures allowed an infinite input or output | Reject at bytecode validation, host admission or the producing arithmetic operation. The signed-zero input still succeeds. Internal IEEE kernel tests remain separate. |

`on_modules` starts fresh runtimes from source, the detached artifact and
encoded then decoded bytecode, with optimizations off and on. Only the source
runtime receives module text. The tests compare the load result with the active
output and separately check expected values, raw component words or opaque
identity. The complex kernels execute on the CPU, including in a graph with
another selected arithmetic backend. No standalone complex AOT claim follows.

Graph revision 19 includes a revision check over the opaque slot and output
metadata. Changing or dropping those fields without a matching graph revision
fails decode. The revision check detects inconsistent wire data. A host must
still authenticate untrusted artifacts. Public output IDs and retained slots
are distinct since a slot can also feed a public accessor.

### Checks during the publication migration

The pinned Cargo profiles in [Reproduction](#reproduction) were run separately.
These counts describe the changes through `ed85b5dda5` at the point each
suite ran. They exclude the subsequent scatter and lane-conversion tests.

| Profile | Observed pass counts | Scope |
| --- | ---: | --- |
| Syntax | 603 | Library and five integration targets |
| Core | 475 | Full library. The separate `no_std` check passed. |
| Compiler only | 514 | 397 library, 88 source semantics, 29 memory |
| Resident engine | 1,200 | 1,001 library, 172 source semantics, 22 structures and 5 EKF closure |
| Runtime | 1,056 | 897 library, 52 constant binding, 38 graph and 69 source acceptance. One manual phase profiler ignored. |
| Standard library | 18 | 15 managed functions and 3 profile contracts |
| CLI and host | 205 | 158 library, 16 Draft 16 runs and 31 host tests, with `MECH_REQUIRE_GPU=1` |

The locked native build-owner standard profile passed `cargo check`.
Artifact-only checks passed with the minimal features and the three extra
feature combinations below. These are build checks. Runtime execution
is covered separately. The GPU comparison and the full trace have distinct
qualification requirements.

```sh
for features in resident-artifact resident-artifact,quantity-arithmetic resident-artifact,complex,rational resident-artifact,c64,r64
do
  cargo check --locked --offline --target-dir target/graph-tests -p mech-engine --no-default-features --features "$features"
done
```

## Checked receivers and native boundaries

From `46db3292cb` through `d93519ec67` the branch changed 87 files
(+3,543/−723) including tests and earlier documentation. The paths
`src/*/src/**` and `hosts/gpu/src/**` account for +1,887/−468. In the
six affected `source_semantics/typed*.rs` files the count is +322/−129.
These figures precede this report. The following per-commit counts
include the tests in each commit.

| Commit | Added | Removed | Shared decision or regression | Remaining boundary |
| --- | ---: | ---: | --- | --- |
| `0559b8aeba` | 83 | 34 | Complex rows use the planned operand conversion once. Removed the second application of the scale. | Exact and complex operations remain host kernels. |
| `93bf25e132` | 220 | 41 | Reuse the ordinary ordered fold for converted scatter. Homogeneous updates consume the resolved operation instead of picking another overload. | Direct indexed primitives remain available when lane and receiver agree. |
| `ad3bc3fd54` | 211 | 37 | Bind, budget and execute rational snapshot arithmetic under the quantity feature. Removed a second feature test that disabled the kernels in the CLI. | The selected distribution must register its catalog. |
| `4e24c46211` | 4 | 0 | Compile the text cleanup helpers with their native host caller. | The program-only build checks its own feature closure. |
| `33d7d22cce` | 211 | 102 | One native input admission pass replaces three loops in scalar, match and iteration entry. Managed input validates the complete snapshot before mutation. | The private word codec still represents all IEEE bits. |
| `af8fed7767` | 139 | 33 | Keep the graph's whole-number check in scalar native code and the native image. Preserve explicit cast semantics. | This adds an instruction to the native image, leaving the resident bytecode unchanged. Rebuild native images for older consumers. |
| `c70f0ee0a0` | 53 | 2 | Certify the existing finite and whole checks for binary64 collections by private operation identity and schema. Reuse the checked collection kernel. | Unrelated catalog entries cannot supply this witness. |
| `34bf3cbff8` | 175 | 61 | Resolve field selection on each specialized occurrence. Share projection across records, tables, calls and optional destinations. Removed the parallel field searches and the inference of table shape from nested indexing syntax. | General affine remainders still need analysis. |
| `8a1f60d92c` | 369 | 118 | Share the test provider between the EKF and live scalar probes. Exercise argument conversion before dispatch. | Host arithmetic counters cover only designated operations. |
| `d93519ec67` | 50 | 0 | Run dynamic maps and captured inputs through local and imported specializations. The existing collection builder already handled the cases. | Independent rectangular and tuple witnesses remain open. |

### Observable differences

* At `05be5c4d66` the second lane of `[1<m> 2i<m>] + [25<cm> 50i<cm>]`
  with concrete complex rational rows gave `401/200` in the imaginary component.
  It now gives `5/2` and becomes `11/4` after changing the second operand
  to 75 imaginary centimeters. Binary32 and binary64 agree on these values.
* Converted repeated updates previously stopped at graph emission with
  `scatter requires checked per-occurrence accumulator conversion`. Adding
  one meter twice at the same binary32 address starting at 16,777,216
  now leaves it unchanged. Two increments from −16,777,216 in the cancellation
  case yield 2. The overflow case fails on the first store even when the next
  increment would cancel it. Two successive whole-meter divisions yield 5
  from 20. Two failed attempts then preserve 5 and stage no actions.
* At `ed85b5dda5` the ordinary CLI could compile a sum in `m_r64` but
  activation refused `math/add` with `UnsupportedLayout`. The CLI now
  runs the rational arithmetic cases. The public runtime returns `1006/125`
  for 5 m plus 10 ft in either order. Incrementing the meter input by 1
  changes the live sum to `1131/125`.
* At `4e24c46211` a native cell read could ignore a NaN in an unselected
  cell. Admission now denies it and a finite retry succeeds. The ordinary
  integer destination check formerly lacked a native semantic witness.
  The scalar path now enforces integrality before range conversion.
  At `af8fed7767` nine matrix cases still lacked a witness and two tests
  expected results for invalid nonfinite values. The updated matrix suite
  includes overflow followed by an operation that could mask it.
* At `c70f0ee0a0` a retained record with an ID and a length row failed
  with `unsupported cell selection`. Its ID now advances from 1 to 2 to 3.
  The associated generic map returns `[1.25 2.25]` and `[1.5 2.5]` in
  meters. A shift in seconds fails at compilation. Nested records, a row
  inside a record, an existing optional value and a call returning a
  record all use the checked field path.
* A filtered two-lane row now has an explicit control for shrinking to an
  empty result. In a second control the input starts empty, with a live
  divisor of zero. The map performs no division. Growing to three lanes
  with divisor 2 gives `[0.5 1 1.5]`. Both cases passed on first execution
  in `checked_platform_composition`. Capturing mutable module state inside
  a function still fails during compilation.

### Verification of receiving boundaries

`host_scaling_at_binary64_limits` supplies raw words under a typed
provider contract. Both a direct call and a replaceable slot accept the
last finite input for centimeters or milliseconds. The next input of
either sign fails twice without changing the result. Supplying 1.25 then
commits 125 or 1,250 respectively. The guarded variant records zero
divisions for a skipped call and zero for overflow at entry. A successful
retry executes one division. The test also checks gradual underflow on
reverse scaling, both signed zeros, exact comparisons between units and
failure on live zero divisors. No affine argument participates in this
test. Transfer on a failing conversion remains open.

### Cross-checks on this series

At `8a1f60d92c` the compiler-only invocation passed 514 tests and the
resident engine passed 1,200. Runtime results were 897 library tests
(one manual profiler ignored), 52 constant bindings, 41 graph tests and 69
source acceptance tests. The initial source acceptance executable failed
to launch when the link exhausted temporary space. A clean link and run of
that target passed all 69. The counts are per target. The additional map
cases at `d93519ec67` ran in the existing graph fixture.

| Profile | Evidence | Limits |
| --- | --- | --- |
| Native program | 6 binary64, 4 cast, 4 cast lowering, 10 match, 12 iteration, 26 matrix | One separate clean-linked iteration executable ignored. These runs cover the changes through `c70f0ee0a0`. |
| Backend comparison at `8a1f60d92c` | 6 binary64, 28 Draft 16, 3 native lowering | Six opt-in tests ignored. Filtered out `gpu_source_and_bytecode`, which includes the long synchronous GPU physics path. |
| GPS/IMU in the debug profile | 25 passes, including replacement and replay under all eight executor and optimization combinations | Source and decoded execution. No new timing claim. |
| CLI and host at `80f2e48327` | 158 library, 17 CLI and 31 host passes | Includes seven closed compact programs compiled both ways and a separate live scalar. |
| Independent formula control | 49,152 EKF component comparisons with maximum difference 2.4869 × 10⁻¹⁴ and final manifest difference 1.42109 × 10⁻¹⁴. 180 N-body comparisons with maximum difference 8.88178 × 10⁻¹⁶. | Python and NumPy checked the equations. Synchronous full-trace execution remains a separate gate. |

The shared `checked_call_boundaries` run, repeated at `d93519ec67`, exercised
source, detached graph and decoded bytes with both optimization settings on
the interpreter, resident CPU, native JIT and Apple M3 Metal. All eight
combinations passed. For the designated final table division, the interpreter
reported one host lane, resident and JIT each dispatched one lane, and Metal
reported one device dispatch and one readback. `live_float_edges_all_executors`
also passed in all eight configurations. Provider coordination, rational
arithmetic and scaling still use CPU operations.

For the native program suite, run each target separately to limit temporary
link space. The GPS/IMU command below uses the same test profile as the
backend comparison.

```sh
for test in canonical_artifact_f64 canonical_artifact_cast native_artifact_cast_lowering canonical_artifact_match canonical_artifact_iteration canonical_artifact_matrix
do
  MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-program,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test "$test" --target-dir target/graph-tests --no-fail-fast -- --test-threads=1
done
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
```

### Standalone matching-unit columns

For §12.3 the closed counterpart of `same_scale_columns_erase_units_at_the_arithmetic_boundary`
uses two immutable 3 × 1 inputs. Building each unit variant directly and
from bytecode gives four standalone executables. At `80f2e48327`, all four
printed `3 1 5 7 9` after deleting both inputs. The Apple arm64 disassembly
of `_mech_compact_closed_v2` matched line for line across all four files.
The 179 lines included one scalar `fadd` and one two-lane `fadd.2d`, with
no added scale or rational operation in the meter version. Marking `a`
mutable in either variant led to the compact target's `state or initializers`
refusal. The graph test covers the retained variant with optimizations off
and on. The compact CLI build has no matching optimization toggle.

The following inspection assumes the CLI profile in [Reproduction](#reproduction)
and Apple's `otool`. The CLI regression checks outputs independently of
the instruction set.

```sh
cli="$PWD/target/graph-tests/debug/mech"
dir="$(mktemp -d)" || exit 1
(
set -e
cd "$dir"
: > inputs
for kind in m f64; do
  printf 'a<[%s]:3,1> := [1;2;3]\nb<[%s]:3,1> := [4;5;6]\nout<[%s]:3,1> := a + b\nout\n' "$kind" "$kind" "$kind" > "$kind.mec"
  "$cli" --no-config build --offline --emit bytecode -o "$kind.mecb" "$kind.mec"
  "$cli" --no-config build --offline --profile debug --backend compact -o "$kind-source" "$kind.mec"
  rm "$kind.mec"
  "$cli" --no-config build --offline --profile debug --backend compact -o "$kind-bytes" "$kind.mecb"
  rm "$kind.mecb"
  for route in source bytes; do
    program="$kind-$route"
    "./$program" inputs
    otool -tvV "$program" | awk '/^_mech_compact_closed_v2:/{body=1;next} body && /^[^0-9].*:$/ {exit} body' > "$program.asm"
    grep fadd "$program.asm"
    cmp m-source.asm "$program.asm"
  done
done
wc -l *.asm
)
echo "$dir"
```

### Resolving local declarations before the prelude

At `d93519ec67` the CLI in both modes evaluated `<span> ::= 3<ft>`
followed by `<ft> ::= 2<m>` as 1143/1250 meters per span. Reversing
the declarations gave 6. A nested row alias kept the built-in 0.3048
meter scale. Direct and mutual cycles with prelude names also compiled.

[The repair](https://github.com/mech-lang/mech/commit/e4b7659809)
reserves each module's local names before resolving any body. Collection
and definition now share declaration-head parsing. Pending names shadow
prelude units recursively, while a formal parameter shadows the module.
The change added 81 and removed 12 production lines, plus 111 test lines.
The preceding standalone column control at `80f2e48327` added 36 and
removed 19 test lines. Neither change modifies the wire format.

`unit_declarations_are_lexical_before_scale_resolution` runs the public
loader, compiled graph and decoded artifact with both optimization settings.
Both orders and an alias chain give exactly 6 m, even when the caller
defines a foot as 5 m. The nested element gives 2 m. Without a local
definition a span still gives 1143/1250 m. The cycles now fail at compilation
with `unresolved local kind`. Missing, duplicate and nonpositive definitions
retain distinct diagnostics. The same test checks miles per hour and bytes
per second against independent ratios.

At `e4b7659809`, the core library passed 476 tests and its standalone
`no_std` check. Compiler-only and resident engine profiles passed 514 and
1,200 tests. Runtime passed 897 library tests, 52 constant-binding tests,
69 source cases and 42 graph tests. One manual profiler was ignored.
`checked_call_boundaries` and `live_float_edges_all_executors` passed
again across the four executor configurations including Apple M3 Metal.
The final table division still issued one GPU dispatch in each mode.
The lexical-scope probe itself ran on resident CPU.

## Exact stores, argument checks and tuple positions

These probes start at `e4b7659809`. The positive receiver cases use fresh
runtimes for Platform source, a compiled artifact and decoded bytecode,
with optimizations disabled and enabled. The negative cases distinguish
compiler diagnostics from failed turns. See P-107 through P-117 and the
§11.3.2 rows in the [ledger](draft16-platform.csv).

| Revision | Added | Removed | Change in responsibility |
| --- | ---: | ---: | --- |
| `d2a4ebaab5` | 242 | 134 | Core decomposes the represented float and reduces its ratio with the scale. Dense and snapshot stores use that calculation. It replaces the separate scale cancellation and float refusal rules. |
| `713fed1215` | 201 | 111 | Literal parsing, checked rational arithmetic and snapshot sums share the reduced component limits. Removes a second greatest common divisor routine and the separate division reduction. |
| `688b4194fd` | 174 | 4 | The call checker collects independent receiver errors after specialization. It keeps original argument positions and visits each expression once. |
| `26ae0da94f` | 16 | 2 | Corrects an older engine test that allowed a result outside §4.5. It still supplies the wide matrix operand and checks both cancellation and refusal. |
| `dc6022fef2` | 303 | 69 | Canonical tuple packing, member conversion and selection consume the checked ordinal. Both position spellings share integer parsing. Removes the blanket tuple refusal and the separate handling of named tuples as matrices. |

Counts include tests. No extra executable operation or wire revision is
needed for these changes. The ordinary compiler still resolves routine
calls and signatures separately from linked specializations. The checked
module emitter still handles aggregate traversal and handler ordering.
Neither tuple packing nor grouped diagnostics removes those distinctions.

### What changed at the receiving edge

| Platform case | Earlier production behavior | Current result |
| --- | --- | --- |
| Store a live `1.25<m_f64>` in `cm_u32` | Compilation refused floating scaling into the integer receiver | 125 cm |
| Store live `125<cm_f32>` in `m_r64` | Unsupported live conversion | 5/4 m |
| Store live `1.25<m_f64>` in `m_r64` | Activation refused the conversion layout | 5/4 m |
| Store an already represented binary64 0.1 in `r64` | Ordinary declaration rejected as incompatible | 3602879701896397/36028797018963968 |
| Publish `1/9223372036854775808` | A value escaped with a denominator above the signed limit | Compile error. The numerator 2 control reduces to 1/4611686018427387904. |
| Update the input of a sum, difference, product or quotient to exceed the reduced denominator bound | A live invalid result could publish | Two attempts abort at arithmetic and preserve the earlier value. The matrix test also checks the second lane. |
| Pass `travel(100, 10)` to meter and second parameters | Only the first missing unit appeared | Both positions are diagnosed. A valid leading zero in the three-input case preserves positions 2 and 3. |
| Bind `p<(m, s)> := (3, 1)` and select `p.1` or `p[1]` | Tuple lowering or selector refused | Both give 3 m. A computed unitless sum in the same position fails during checking. |

The exact receiver acts on the stored magnitude. An open 0.1 can give
1/10, while binary64 0.1 m scaled to centimeters is exactly
90071992547409925/9007199254740992. Storing it as whole centimeters
must fail. The provider case injects each bad value twice, checks the
previous output and zero staged actions, then commits a valid sample.
Call representation containment remains a separate requirement.

The retained tuple control reads 1, 1.5 and 2 m from a centimeter member
on consecutive publications. Two fractional stores keep the previous
125 cm visible. A live index into a pair of meters selects 3 then 5.
Two attempts to select position 3 report `IndexOutOfRange` and retain 5.
A pair of meters and seconds requires a constant ordinal even though
both members use binary64. Reversing those units changes the semantic key.

The snapshot denominator field remains unsigned for compatibility.
A wide input can still cancel in an exact product. Multiplication by
one of 1 over 2⁶³ fails before populating the output, while multiplication
by two yields 1 over 2⁶². Rebuild programs that relied on accepting the
older literal or publishing an unreduced or out-of-domain result.

### Verification at dc6022fef2

The full runtime profile passed 897 library, 52 constant binding, 69 source
and 48 graph tests. One manual profiler was ignored. The separate
compiler-only and resident engine configurations passed 514 and 1,200.
The syntax suite passed 603 and the CLI and host checks passed 206.
At `713fed1215`, the core library passed 477 and its `no_std` configuration
compiled. The broader backend run passed 41 tests with six ignored and
one long GPU replay explicitly filtered out.

On `dc6022fef2` the two shared checks `live_float_edges_all_executors`
and `checked_call_boundaries` passed both optimization settings with the
interpreter, resident CPU, native JIT and Apple M3 Metal. The former includes
the tuple and numeric store cases. For the final live journey division the
interpreter used one host lane. Resident, JIT and Metal each dispatched one
kernel for one lane. Metal recorded one readback. Scaling, rational work
and tuple handling remain host work.

The CLI repeated the receiver cases with default settings and `--no-opt`.
Both rejected the oversized literal. The ordinary mutable rational product,
quotient, sum and matrix sum failed with `Arithmetic` at activation. For
the unit-bearing product and sum the linked checker diagnosed the bad
initial value during compilation. This difference in timing remains
part of [#1034](https://github.com/mech-lang/mech/issues/1034).

[CI at dc6022fef2](https://github.com/mech-lang/mech/actions/runs/52254503548)
ended with 18 successful, ten failed and two cancelled jobs. The failing
file lists for formatting
and native policy matched `46db3292cb`, as did 26 Windows checkout paths,
the distribution diagnostic, native application failure and the failing
test names in four mutation jobs. The public native CLI reported the same
selection list mismatch. The same-binary and native plan jobs were
cancelled. This comparison covers those diagnostics only.

## Checking axes through tuples and options

A function can promise that two rows share a width even when its caller
only reads the first. Specialization now records the member path along
with each axis. Before using a result, the graph checks the promised
equalities on the selected values. Receiver checks use the same paths.
The member paths are compiler information. The serialized graph contains
ordinary selection, length and assertion operations. Rebuild older artifacts
to add the checks. The bytecode version and graph revision are unchanged.

| Commit | All files +/− | Production +/− | Decision moved or removed |
| --- | ---: | ---: | --- |
| `9957b1fecd` | 205/62 | 139/62 | One recursive walk pairs signature and actual axes. It replaces three root-only matches for input, result and specialization evidence. |
| `5c24948b5a` | 55/23 | 42/23 | Apply store equalities at the checked member. The receiver no longer stops at the enclosing tuple. |
| `386115908c` | 192/38 | 89/38 | Both return checks consume size evidence from present values. Matrix cells use the same schema constructor for either placement of the option. |
| `24c438e661` | 69/4 | 0/0 | Test §11.7 values and compare decoded semantic keys with separate annotated controls. |
| `dd0f57ef92` | 76/17 | 32/17 | The ordinary constant check uses the catalog-selected representation and core arithmetic. It removes a second integer decoder and promotion decision. |

### Results before and after the checks

| Input or transition | Reproduced outcome | Required behavior now observed |
| --- | --- | --- |
| Return a filtered row and mask sharing `k`. Only the row shrinks to two. | At `dc6022fef2` the turn published `[1 3]` with a three-lane mask. | Two attempts fail with `LexicalIntegrity` and retain `[1 2 3]`. With matching masks the result can have three, two or zero elements. |
| Call an imported function, then select lane 3 from the first returned row. | The local case above lost the return check. | The size failure precedes indexing. Both attempts retain the prior scalar 3. Repeated input sizes and nested returned members have separate controls. |
| Store a filtered row in `v<tuple(bool,matrix(f64,1,n))>` with live `n` equal to 3. | At `9957b1fecd` the second position published two lanes. | Each attempt fails before publication. No actions are staged. |
| Return `_` as `option(matrix(f64,1,*k))`. | At `dc6022fef2` the CLI reported an unsupported scalar kind. | Checking reports an unobservable result size. Another present member can supply the same witness. |
| Initialize `p<[m]:1,2?> := [1 2]` or `p<[m?]:1,2> := [1 _]`. | Both were refused. Fixed absence also failed. | One present row or two independently tagged cells. An absent row stays absent through conversion. |
| Convert a live optional row in meters to whole centimeters. | Legal row initialization was unavailable. | Publish 200 and 125 cm. A second value of binary64 0.1 m fails the exact integer store on both attempts. The previous row stays visible. |
| Compute `1/4611686018427387904 * 1/2` with ordinary literal or immutable operands. | At `24c438e661` ordinary compilation succeeded. A unit declaration caused a compile-time refusal. | Both reject the product during compilation. A later factor of two cannot repair overflow in an earlier operation. A single product with `2/3` reduces to `1/6917529027641081856`. |

The quotient controls check that `6<m_u32> / 3<s_u32>` gives 2/1 in
rational meters per second. A plain `10u32 / 3u32` still gives integer
3 with the singleton interval. Both integer and rational units cancel in
one meter divided by one foot, leaving exactly 1250/381. A foot alias in
the generic rate case preserves the foot-per-second key. A bare zero or
time cannot bind the length unit.

### Signed arithmetic and range evidence

The first ordinary rational fix in `dd0f57ef92` exposed a regression.
`mech check` accepted `x<i8> := -128` followed by `y := x % -1`.
Execution failed at activation. The mathematical remainder is zero even
though the input pair makes signed division invalid. Testing only the
stored result cannot detect this.

| Commit | All files +/− | Production +/− | Change |
| --- | ---: | ---: | --- |
| `737c5eba2d` | 20/0 | 0/0 | Both CLI commands check width and dimensions for either presence tag. |
| `d22551ca87` | 121/16 | 20/16 | Bounds and represented magnitudes share the signed operand rule. Removed the second concrete check from binary planning. |
| `0146f9b9f1` | 38/0 | 0/0 | Verify the live operations through the public loader and the backend harness. |

The core regression covers the minimum paired with −1 for i8, i16,
i32, i64 and i128. The same values in a wider valid operation succeed.
For each of the signed i8 domains −128 through −124, −4 through 4 and
123 through 127, the test generates every nonempty interval. It tries all
75 × 75 pairs under five operators. Every successful result of the
independent checked integer operations must fit the inferred interval.
An entirely invalid combination must be rejected. The §11.4 examples
also exercise unsigned overflow and underflow.

With a live divisor changed from 1 to −1 or zero, both attempts fail with
`Arithmetic`. The quotient retains −128 and the remainder retains zero.
No intent is staged. An independent signed control gives −90 for
−450 % 360. These tests run with and without a neighboring unit.

For the CLI interval controls, initialize `x<u8:1..=10> := 8` and
`y<u8:1..=10> := 3`. The expression `z := x + y` publishes 11.
`z<u8:1..=10> := x + y` fails at the receiver. The same commands refuse
2 minus 7 with inputs in 2..=5 and 4..=7, and 255 plus 10 with inputs
in 200..=255 and 1..=10. Both optimization settings agree.

For the CLI remainder controls, set `x<u64>` to 0, 359, 360, 450 and
18446744073709551615. Both `x % 360` and `x % 360u64` yield 0, 359, 0,
90 and 15. The explicit `360<f64>` fails with `invalid-modulus-kind`.
To compare emitted operations, save the following as `heading.mec`.

```mech
heading(x<u64>) => <u64:0..=359> := x % 360.
~x<u64> := 450
~> tick { x = 360u64 }
out := heading(x)
out
```

Use `mech --no-config build --emit bytecode -o heading.mecb heading.mec`.
Repeat with `d<m> := 0` above the declaration and with `360u64`. In both
forms the bytecode inventory lists `math/mod`. Only the ordinary form
lists `core/quantity-integer` for the 0..=359 result. A narrower return
of 0..=99 includes that conversion on both paths. A plain u64 return
omits it on both. Running all twelve bytecode files in a directory with
no source files gave u64 90 for all 24 executions with and without
`--no-opt`. A reference in the inventory does not establish its dynamic
execution count. See [#1070](https://github.com/mech-lang/mech/issues/1070).

### Limits before the next two migrations

The tested live axes belong to rows. A rectangular change from 2×3 to 3×2
in a retained wildcard matrix still fails compilation with `unresolved
matrix axes`. Length cannot distinguish those rectangles. General live
rectangular and optional axes remain in [#1036](https://github.com/mech-lang/mech/issues/1036).
Ordinary and linked resolution, specialized handler scheduling and the
timing of checks on mutable initial values remain distinct. See
[#1034](https://github.com/mech-lang/mech/issues/1034).

### Verification through 0146f9b9f1

Use the [recorded commands](#reproduction) with separate feature sets.
The signed fix is `d22551ca87`. The following commit adds the live
test to the runtime and backend harnesses. The documentation commit
does not change executable code.

| Local configuration | Passed | Scope |
| --- | ---: | --- |
| Core | 479 | The separate no_std check compiled. |
| Syntax | 603 | Library, canonical syntax and parser controls |
| Engine, compiler only | 514 | Library, memory runtime and canonical semantics |
| Engine, resident | 1,200 | Library, canonical semantics and structures, EKF closure |
| Runtime | 1,072 | 897 library, 52 constant binding, 69 source acceptance, 54 graph. One manual source profiler ignored. |
| CLI and host | 208 | 158 library, 19 Draft 16 and 31 CLI host |
| Standard library | 18 | Profile contracts and managed functions |
| Backend | 2 | Focused test selection. The command filtered 46 other tests. |

The two backend tests ran the shared production cases with optimizations
disabled and enabled on interpreter, resident CPU, native JIT and Apple M3
Metal configurations. Each positive tuple, optional row, quotient and signed
division case uses fresh source, artifact and decoded runtimes. The last
live table division executed one interpreter host lane or one dispatched
lane on the other three executors. Metal recorded one readback for that
division. Scaling, exact arithmetic, guards and publication are host work.

```sh
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 --exact live_float_edges_all_executors checked_call_boundaries
```

This run includes the graph suite's EKF and orbit controls. The earlier
GPS/IMU run, unit-erasure comparison and longer hardware measurements
apply to their own revisions. No new full-trace Metal, standalone physics
or browser qualification is claimed here.

At [0146f9b9f1](https://github.com/mech-lang/mech/actions/runs/52260075505)
the native policy and architecture checks reported the same affected
file lists as `46db3292cb`. The 26 Windows checkout paths, distribution
diagnostic and hosted application failure also matched. This compares
the reported errors only. These checks still fail. The public CLI
selection and same-binary checks require separate results at the
current head.

## Integer receivers and initial values

The comparison starts at `7e6bf7f6fa`. In the [heading program](#signed-arithmetic-and-range-evidence)
the arithmetic is identical. Adding the unrelated declaration costs one
line and ten bytes. A declaration used to change which checks survived
compilation. The following counts are bytes for the same five-line
program and the six-line control. The tick assigns 360.

| Receiver | Neighbor | Source | Prior bytecode | Rebuilt bytecode | Remaining integer conversion nodes |
| --- | --- | ---: | ---: | ---: | ---: |
| 0..=359 | none | 105 | 4,881 | 4,250 | 0 |
| 0..=359 | meters | 115 | 4,458 | 4,458 | 0 |
| 0..=99 | none | 104 | 4,881 | 5,017 | 1 |
| 0..=99 | meters | 114 | 5,361 | 5,361 | 1 |
| u64 | none | 97 | 3,842 | 3,842 | 0 |
| u64 | meters | 107 | 4,322 | 4,322 | 0 |

The previous artifacts come from the earlier CLI controls. Each explicit
`360u64` spelling adds three source bytes, with the same artifact sizes.
The rebuilt programs ran with only their bytecode available. All 24 runs
gave 90 as u64. The narrow case now carries more type information and grew.
Artifact size includes schemas, source mapping and unused constants.

`proven_integer_receivers_keep_their_declared_range` checks both operation
inventories, the semantic identity on the result and the five §11.7 answers.
It changes the live input from 450 to 460. Both attempts to cross the 99
limit fail with `Arithmetic`, retain 90 and stage nothing. A changing
divisor keeps the check even if its initial value was 360. A chain through
multiplication and addition proves containment in 0..=183.

| Migration | All +/− | Production +/− | Removed or shared |
| --- | ---: | ---: | --- |
| `0e9d608ab0` | 502/116 | 375/116 | Use core operand domains in the ordinary graph, share semantic identity with linked operations and reuse the node remapper previously inside the text optimization. |
| `371b0bf4dd` | 105/65 | 105/65 | Coalesce a proven single-use view into the arithmetic result while preserving its declared snapshot schema. |
| `bf4bc12d2a` | 121/12 | 67/12 | Use evidence for an unconditional initial expression separately from constants valid across turns. |
| `8993c84397` | 73/0 | 0/0 | Add a paired bytecode measurement tool to the runtime examples. |

The first change exposed the base representation to interval snapshot
readers. Two unchanged `canonical_constant_binding` tests caught that
regression. The second change keeps the result schema. Shared producers
and conversions lacking containment evidence keep their independent
nodes. Runtime validation still checks the published integer against
the physical interval. A node count alone cannot establish a count of
executed comparisons.

On the starting compiler, `~x<r64> := 1/4611686018427387904` followed by
`r := x * 1/2` passed ordinary checking and failed at activation. The
unit-bearing variant failed during checking. After `bf4bc12d2a` all 16
CLI combinations of mutable or immutable input, neighboring declaration,
`check` or `run` and optimization setting fail during compilation with
`reduced rational exceeds r64`. A tick that overwrites the original seed
before multiplying can still commit 1/2. The new tests do not establish
equivalence of all frontend rules. In particular, catalog selection,
specialization and event handling still have independent decisions.

### Paired resident measurement

Both compilers received the following 104-byte source, including its final
newline. The input changes on every tick. The bytecode inventories share
`access/scalar`, two `core/assign` nodes and `math/mod`. The earlier graph
also contains `core/quantity-integer`. With the interval already on the
producer, the graph uses four top-level operations instead of five and
the artifact shrinks from 5,185 to 4,583 bytes (11.6%).

```mech
heading(x<u64>) => <u64:0..=359> := x % 360.
~x<u64> := 450
~> tick { x += 1u64 }
out := heading(x)
out
```

| Mech optimizations | Prior median µs/step | Rebuilt median µs/step | Median paired time reduction | Faster pairs |
| --- | ---: | ---: | ---: | ---: |
| None | 377.419 | 301.023 | 20.26% | 31/31 |
| All | 378.977 | 302.286 | 20.23% | 31/31 |

[Raw samples](draft16-heading.csv) contain integer mean nanoseconds per
step for each 500-step window, after two warmup pairs. Each setting uses
fresh instances. The order alternates. Committed output data is compared
outside each timed window. The same debug runtime on one Apple M3 loaded
both artifacts. Each sample covers the complete resident step. This measures
the graph change on a small program. Release performance, individual
instruction cost and device throughput remain unmeasured by this experiment.

For reproduction, use the CLI profile below in the starting checkout
(`7e6bf7f6fa`) and after `8993c84397`. The measured older file came from
the local CLI built before the interval migration. Its exact build SHA
was not independently embedded in the artifact. Save the source as
`live.mec`, use identical relative input names and run the following in
an authorized directory. Use the newer checkout for the comparison.

```sh
mech --no-config build --emit bytecode -o before.mecb live.mec
# Repeat with the newer CLI.
mech --no-config build --emit bytecode -o after.mecb live.mec
cargo run --locked --offline -p mech-runtime --example compare_bytecode_turns \
  --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --target-dir target/graph-tests -- before.mecb after.mecb
```

## Independent dimensions and live size expressions

These checks use ordinary Platform modules, the public resident loader and
fresh runtimes for source, the compiled artifact and decoded bytecode.
Each runs with both `Optimizations::NONE` and `Optimizations::ALL`.
The output checks compare the represented element kind, the physical
dimensions and the payload. Each failing turn runs twice and checks the
committed output and staged action count.

```mech
second(a<[*T]:*h,*w>, b<[T]:*r,*s>) => <[T]:h,w> := b.
~a<[f64]:*,*> := [1 2 3;4 5 6]
~b<[f64]:*,*> := [1 2 3;4 5 6]
~> tick { b = [7 8;9 10;11 12] }
out := second(a,b)
out
```

Changing the result to `r,s` permits the tick. The product of the axes
is six in both versions. The first axis alone changes from two to three
and the second from three to two. An equality on either one can fail.

| Case and test | Before | After |
| --- | --- | --- |
| Mutable matrix with both axes open, with and without a unit declaration · `rectangular_witnesses_follow_the_selected_version` | Compilation refused `unresolved matrix axes`. | The open matrix publishes 3×2. Receivers `2,*`, `*,3` and `2,3` retain 2×3 on a failed turn. |
| Dependent result in the program above · same test | Compilation refused the live axes. | Results promising `h,w`, `h,s` or `r,w` abort with `LexicalIntegrity`. A repeated input width and height fail before entry. |
| Two fresh tuple members promise equal axes, caller selects member one · same test | Retaining each axis first exposed `missing a direct size witness for 'h'` on return. | The return checks both members. Mismatches preserve all six initial values. |
| Filter result wrapped in `<[f64]:1,*?>` · `optional_rectangular_witnesses_come_from_present_payloads` | Compilation refused `a matrix payload without fixed axes`. | Presence preserves actual widths 0, 2 and 3. A receiver requiring width 3 aborts on the first two. Absence skips the check and remains absent. |

`6c4bc60f02` added 517 lines and removed 122 including tests. Core and
engine account for +365/−120. Checked lowering in `typed_*.rs` accounts
for +137/−66. Input and result inference share observable-axis collection.
The comprehension schema builder supplies independent turn-scoped axes for
matrix slots, including option payloads and event rows. Tick and document
declarations use the same retained-value binding. Option wrapping reuses
the canonical present constructor. The resident planner keeps a live
snapshot even when its seed could use a fixed dense layout.

The graph reads one current axis using `core/matrix-extent`. The existing
length operation still suffices if every other axis is statically one.
Neither operation binds an axis from capacity. The new operation reads
shape metadata on the host and requires a runtime with that registration.
There is no new wire field or evaluator. Recompile previously built
programs to acquire the checks. A successful decode of an old graph
cannot add a missing check.

### Size arithmetic

```mech
sized(n<u64>, x<[f64]:1,min(n + 1, 3)>) => <[f64]:1,3> := x.
~n<u64> := 3
~> tick { n = 18446744073709551615u64 }
out := sized(n, [1 2 3])
out
```

At `6c4bc60f02` this compiled and failed activation with
`OperationUnavailableForTarget(ResidentCpu)` and `MissingResidentFactory`.
`3f08526bac` added 153 lines and removed 31 including tests, with +95/−31
in the engine. It registers the existing `compare/min` and `compare/max`
contracts on the checked snapshot numeric kernel. Integer comparisons
and arithmetic share representation matching, broadcast, diagnostics
and work accounting. The new bindings cover signed and unsigned integer
lanes. They do not imply a native scalar code generation certificate.

`computed_witnesses_recheck_the_entire_expression` observes [1 2 3] on
activation. Both attempts at the tick fail with `Arithmetic` at the
addition. The same outcome holds for `min(2 * n, 3)`, `(n + 1) * 0 + 3`
and `max(3, (n + 1) * 0)`. Using the maximum u64 literal directly as
the input rejects each program during compilation with `does not fit u64`.
`n * 0 + 3`, `min(n, 3)` and `max(n * 0, 3)` still commit. A representable
size that disagrees with the row fails separately with `LexicalIntegrity`.
Inverting a live filter width through `2 * *k + 1`, `min(*k, 3)` or
`max(*k, 3)` fails at compilation for lack of a direct witness.

### Carrying sizes through returns and matches

```mech
pair-up(n<u64>, x<[f64]:1,2 * n>) => <[f64]:1,2 * n> := x.
~n<u64> := 3
~> tick { n = 2u64 }
out := pair-up(n, [1 2 3 4 5 6])
out
```

At `3f08526bac` the compiler rejected the function with
`missing a direct size witness for 'n'`. The caller had supplied that
witness. The return solver discarded it. At `a6a396d342`,
`result_equations_keep_the_input_witnesses` observes the six initial
lanes and rejects two successive attempts to change the witness. Both
attempts report `LexicalIntegrity`, stage zero effects and leave the
original row visible. The test reverses the parameter order, checks a
five-element return against the sum of two widths and rejects a four-cell
body. The five-cell body uses explicit selections. Concatenating whole
matrix values in a matrix literal remains a separate lowering gap.

At `3f08526bac` two top-level matches after a tick failed compilation
with `InvalidControl` and `noncanonical block identity`. The compiler
reset a block counter in individual emission paths. At `c91dade9e7`,
`selected_call_checks_run_only_in_their_own_block` publishes zero
when the invalid call is skipped. Both attempts to select it abort
without replacing zero. Correcting the witness before selection publishes
one. Artifact validation remains strict.

| Change | Total +/− | Source files +/− | Separate tests +/− | Shared decision |
| --- | ---: | ---: | ---: | --- |
| `6c4bc60f02` | 517/122 | 365/120 | 152/2 | Read each nontrivial axis from the current producer. |
| `3f08526bac` | 153/31 | 95/31 | 58/0 | Use the integer kernel for the catalog's min and max. |
| `a6a396d342` | 108/10 | 50/10 | 58/0 | Collect input size witnesses once for specialization and result solving. |
| `c91dade9e7` | 77/57 | 36/57 | 41/0 | Start a control tree in one builder method across ordinary and linked emission. |

Source-file totals include inline tests. Of the 50 lines added to core
in `a6a396d342`, 23 are test code. The seven `typed_*.rs` files still
exist. They grew from 4,754 to 4,797 lines between `7e6bf7f6fa` and
`c91dade9e7`. The retirement scan still finds 28 references to review.
Ordinary operand selection, module discovery, expression traversal,
callback dispatch and event lowering still need consolidation. The
missing-decision tests for a conversion, axis witness and function return
are separate gates.

### Verification through c91dade9e7

The following are local runs on Apple M3. Commands use independent
Cargo invocations, locked dependencies and debug builds without debug
symbols. The syntax run predates the final semantic changes. The
backend suite selected two tests and filtered 53. The runtime suite
ignored the manual document timing probe.

| Suite | Passed |
| --- | ---: |
| Syntax | 603 |
| Core full | 480 |
| Engine compiler only | 514 |
| Engine resident | 1,201 |
| Runtime library, constant binding, Draft 16 graph and source acceptance | 1,079 |
| Standard library profile contracts and managed functions | 18 |
| CLI library, Draft 16 run and CLI host | 208 |
| GPS/IMU binary with required GPU | 45 |
| Checked calls and floating boundaries with required GPU | 2 |

Core also passed the `no_std` build. The call harness uses fresh source,
artifact and decoded instances with both optimization settings under
the interpreter, resident CPU, native JIT and Apple Metal configurations.
The shape checks use host metadata. For the live journey's final division
the interpreter reported one host lane. Resident, JIT and Metal each
reported one dispatched lane. Metal read it back once. This run does
not establish standalone native, browser, full synchronous Metal trace
or integration-branch parity.

<details>
<summary>Reproduce these local runs on a Metal host</summary>

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_TARGET_DIR="$PWD/target/graph-tests"
cargo test --offline --locked --target-dir target/graph-tests -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --offline --locked -p mech-engine --lib --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --target-dir target/graph-tests --no-fail-fast
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --no-fail-fast
cargo test --locked --offline -p mech-runtime --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests
cargo test --locked --offline -p mech-stdlib --test profile_contracts --test managed_functions --no-default-features --features standard_compiler
MECH_REQUIRE_GPU=1 cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 --exact live_float_edges_all_executors checked_call_boundaries
```

</details>

### Verifier failures before graph emission

At `55f2f7fdaf`, deleting one conversion from a checked live call already
failed verification. Deleting an input witness or a return obligation let
a damaged plan through verification. Those two probes changed compiler
records in a test. They do not show a source program publishing bad data.

`01235b7a21` pairs each ordered size requirement with its witness. The
verifier checks both lists before iteration. A result axis is unavailable
while checking arguments. An axis of a tuple component or a reference in
a computed extent must belong to the appropriate source in this
specialization. Annotated receivers use the same checks. The five cases
P-139 through P-143 check the source range at rejection. This does not
detect erasing both halves of a requirement together. Completing the
ordinary frontend's checked records remains part of
[#1034](https://github.com/mech-lang/mech/issues/1034).

The verifier commit added 240 lines and removed 39, including 108 new
test lines. Of the production changes, +18/−7 were in the seven
`typed_*.rs` files, bringing them to 4,808 lines. The input, return and
receiver paths share the checked pairing and scope validation. This
changes compiler evidence only. The serialized graph format is unchanged.

The six `draft16::verify::tests` passed. The compiler-only engine commands
above passed 402 library, 88 memory and 29 source cases. The resident
engine commands passed 1,007 library, 172 semantic, 22 structure and five
EKF cases. The runtime commands passed 1,079 cases with one manual
profiler ignored, including all 61 graph cases.

The separate native-only command below failed on `2c084ec712` and
`01235b7a21` because `VALUE_RUNTIME` was imported without its compiler
feature. `23e8520ad3` gates the import with the feature of its only user.
The command passed at `1e5059f57f`. This is a build check only.

```sh
cargo check --locked --offline -p mech-gpu --lib --no-default-features --features canonical-native-program
```

## Remainder and checked operation identity

Three of 21 arithmetic probes changed their outcome when a unit declaration was
added at `f1c8416d95`. The ordinary compiler returned 1 for `5 % 2`,
`5.0 % 2.0` and `v % 2` with `v<f32> := 5`. The linked compiler rejected
all three with `remainder requires integers at the same scale`. Production
and core tests reproduced the discrepancy before the fix.

At `a0c8e7a624` (+124/−9) the operation catalog and quantity planner share
the admissible operand families before promotion. The exact evaluator retains
the sign of the dividend on a zero remainder. The graph keeps the existing
`math/mod` kernel. CPU checks cover source, compiled products and decoded
bytecode in both optimization modes. Each route checks binary32 and binary64
results, signed zero, a mixed integer and floating rejection and two live
zero-divisor failures retaining 1.5. The two frontends still use different
diagnostic labels for a mixed pair. Core passed 481 tests. The graph passed
62. Two focused backend tests passed on the interpreter, resident CPU, native
JIT and Apple M3 Metal with 54 other tests filtered out. The remainder runs on
the host. A selected executor alone does not establish device dispatch.

At `a0c8e7a624` the verifier accepted five deliberately corrupted records
(P-147–P-151). These are internal consistency tests. They do not demonstrate a
wrong publication from valid source. At `0f04cd5d1c` (+242/−65), all five
fail at the original source range. The checker keeps the selected comparison
in its operation record. Scalar and aggregate emitters use that identity
instead of selecting the operator again. Verification checks the primitive,
presence of an operand plan and the result before destination conversion.
The compiler-only profile passed 524 tests including all 11 verifier tests.
The runtime graph suite passed all 62 cases.

At that revision, the ordinary frontend still made its own operand and literal decisions.
Module discovery, function bodies, handler emission and all seven remaining
`typed_*.rs` units still need consolidation under #1034. The changes above
add no bytecode fields or new execution modes.

```sh
cargo test --locked -p mech-core --features full --lib remainder_keeps_the_operand_family_and_dividend_sign
cargo test --locked -p mech-engine --no-default-features --features full_compiler --lib draft16::verify::tests
cargo test --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --test draft16_graph remainder_obeys_the_same_operand_contract_in_both_environments
```

## Shared scalar decisions and numeric output identity

[#1034](https://github.com/mech-lang/mech/issues/1034) · §§1.5, 4.2.1, 4.4.1, 4.6 and 13.1.
The comparison starts at `76980263f5`. The operator changes are in
`376ddedd18`. The source-profile changes end at `45863ec51d`.

### Reproduced outcomes

I ran [97 CLI programs](draft16-numeric-pairs.csv) twice per revision,
once as written and once after prepending an unused `d<m> := 1`. The CSV
escapes newlines as `\n`. Each invocation used `mech run` with the program as
the first positional argument. A differing outcome means either only one
form succeeded, or both succeeded and printed different results.

| Observation | Starting point | After shared resolution |
|---|---|---|
| Published in both forms with the same display | 52 | 68 |
| Only the form with a unit published | 16 | 0 |
| Both refused to compile | 29 | 29 |
| Changed display for an already accepted invocation | — | 0 |

The 16 differences were six comparisons between a refined `u8` and an
integer and ten expressions pairing a real value with `1i`. The ordinary
compiler previously rejected them with `incompatible-comparison-kinds` or
`invalid-number-literal`. The 29 shared refusals still have different
diagnostics in some cases. Agreement alone does not prove a refusal is
required. The CSV preserves the diagnostics for separate review.

The tests in [review_composition.rs](../../../src/runtime/tests/support/review_composition.rs)
compare explicit expected values on fresh source, compiled and decoded
loads with optimization disabled and enabled.

* `refined_operands_use_the_checked_comparison` checks both operand orders,
  a live comparison changing from true to false, and refusal of `255u8 + 1u8`.
  A retained `1..=10` counter starting at 4 commits 7 and 10, then aborts
  twice. Each failure preserves 10 and stages no actions. Together with
  `refined_stores` these cover C-0401.
* `imaginary_literals_preserve_the_real_peers_precision` checks `r64`,
  `f32` and `u8` peers, both components and a chained live addition.
  Before the output identity fix the inferred exact result had the correct
  components but no semantic key. It now has the declared `cr64` key before
  and after encoding. Only the checked complex operation supplies that fact.
  A pair layout alone cannot authorize it.
* `changed_numeric_ports_are_rejected_before_emission` corrupts an operand
  promotion, an input scale, a residual scale, a comparison input kind and
  a comparison conversion independently. Verification rejects each before
  emission. Existing tests also delete an argument conversion, an input
  witness and a return obligation. These tests exercise internal records.
* `numeric_operator_rejects_catalog_observation_with_identical_types` previously
  compiled an observation in place of pure addition. It now fails at the
  operator with `incompatible-operator-contract`.

### Which code makes the decision

| Retired or narrowed code | Surviving owner | Scope still open |
|---|---|---|
| `open_operands`, `numeric_peer`, `Number::scalar_literals` and duplicated binary selection | Both `SemanticBuilder::infix_operands` and the linked checker call `CheckedOperation::resolve`. The core quantity planner selects peer representations and operand steps. | Dynamic and structural operands, bit operations and powers can still need a catalog decision. |
| `assignment_rhs` and three duplicate compound-call decisions in document lowering and assignment | `place_expression` evaluates the receiver and expression, applies the checked operator and leaves the store separate. | Indexed scatter has its own ordered update and receiving schema. |
| Inliner `schema`, `scale`, `rescale_f64`, `emit_quantity_lane` and comparison emission | `SemanticBuilder` in `numeric_emission.rs` consumes the checked kinds and steps. `verify_resolved_operator` validates the catalog contract. | Call and declaration planning still use `resolve_declared_call_context` and `DocumentFunctionPlan`. Collection and handler traversal remain separate. |
| Extraction of public output identities during interval fusion | `numeric_output_keys` preserves range or exact complex identity before `lower_integer_views` can fuse edges. Linked results retain their semantic units and nominal identities. | Other schemas and all verifier exits still need the checks tracked in #1034 and #1043. |

No graph operation, bytecode version or evaluator was added. Regenerate
existing graphs to obtain the new decisions. The original `typed_*.rs`
inventory at `7e6bf7f6fa` was 4,754 lines. This comparison starts at
4,795 and ends at 4,573 (+29/−251). The retirement audit still reports
seven files and 28 references to inspect. The compiler still selects a
linked environment for some documents.

| Commit | Production and manifests | Tests | Other |
|---|---:|---:|---:|
| `376ddedd18` | +1,006/−548 | +265/−21 | — |
| `0683f9a7a7` | +2/−8 | +29/−17 | — |
| `45863ec51d` | +8/−4 | +16/−30 | README +12/−10 |

The first test count includes 46 verifier lines within a production file.
The net comparison is +1,291/−591 over 24 files. Two later edits replace
intermediate profile-specific test assertions.

<details>
<summary>File counts for the code changes</summary>

```text
git diff --numstat 76980263f5 45863ec51d
2	0	hosts/gpu/tests/draft16_conformance.rs
64	37	src/core/src/type_system/quantity/operations.rs
4	2	src/engine/Cargo.toml
12	10	src/engine/README.md
34	17	src/engine/src/draft16/eval.rs
0	42	src/engine/src/draft16/instruction.rs
3	2	src/engine/src/draft16/mod.rs
86	1	src/engine/src/draft16/verify.rs
2	8	src/engine/src/intrinsics/define.rs
2	2	src/engine/src/numeric_storage.rs
78	0	src/engine/src/source_semantics/checked_numeric.rs
10	50	src/engine/src/source_semantics/document_assignment.rs
12	25	src/engine/src/source_semantics/document_lowering.rs
36	39	src/engine/src/source_semantics/frontend.rs
3	35	src/engine/src/source_semantics/integer_boundaries.rs
4	0	src/engine/src/source_semantics/mod.rs
353	47	src/engine/src/source_semantics/numeric_boundaries.rs
338	0	src/engine/src/source_semantics/numeric_emission.rs
1	7	src/engine/src/source_semantics/typed_aggregates.rs
28	244	src/engine/src/source_semantics/typed_scalar.rs
82	19	src/engine/tests/canonical_call_literal_context.rs
23	2	src/engine/tests/canonical_source_semantics.rs
4	2	src/runtime/Cargo.toml
110	0	src/runtime/tests/support/review_composition.rs
```

</details>

### Standard source builds

A clean isolated build at `76980263f5` failed with two unused variable
definition helpers under `source_default`. Both are now gated like their
semantic compiler callers. Once it built, the profile still rejected a
live `u8` store into `1..10` with `unsupported-live-interval-conversion`.
The standard engine and runtime source profiles now select the semantic
planner. This uses the same interval guards, literal rules and catalog
contracts as `full_source`. Tests require the same behavior in each.
In the full compiler four existing call tests also failed on the starting
revision. They assumed the last node was always the call and treated
whole-valued decimal tokens as fractional. They now check call inputs,
the order of finite guards, exact whole tokens and fractional controls.

`cargo tree -e normal,build` showed `semantic-compiler` and no bytecode
generator in the engine and runtime `source_default` profiles.
`runtime_default` in both packages, engine `resident-artifact` and runtime
`resident-routing` omitted the parser and semantic compiler.

### Verification of the shared scalar path

These are separate invocations. Some fixtures appear in more than one
configuration. The [reproduction section](#reproduction) contains the core,
runtime, engine, CLI and host commands. The focused commands below add
the source profile, call fixture and two hardware tests.

| Test selection | Result |
|---|---|
| Core with full features and separate `no_std` check | 481 passed and the check succeeded |
| Engine `source_default` and runtime `source_default` | 5 call and 86 canonical source tests passed. The runtime package check succeeded. |
| Engine `full_compiler` without defaults | 408 library, 5 call, 88 source and 29 memory tests passed |
| Engine with resident artifacts | 1,013 library, 172 source, 22 structure and 5 EKF artifact tests passed |
| Runtime | 897 library, 52 constant binding, 64 graph and 69 source acceptance tests passed. One manual profiler was ignored. |
| CLI and host | 158 library, 19 Draft 16 and 31 host tests passed |
| Hardware selection | `live_float_edges_all_executors` and `checked_call_boundaries` passed. 56 other tests were filtered out. |

The hardware and CLI runs exercised the operator changes before the
source-profile adjustment. Their compiler profiles already included the
semantic planner. For the final live table division, both optimization
settings used one interpreter host lane, one resident or JIT kernel,
or one Metal dispatch and readback on Apple M3. The refined integer
and exact complex checks run on the host. Selecting a GPU while running
those checks supplies no evidence of GPU integer or exact rational math.
This checkpoint covers neither standalone physics AOT nor all backend
tests.

```sh
cargo test --offline --locked -p mech-engine --test canonical_call_literal_context --test canonical_source_semantics --no-default-features --features source_default --target-dir target/graph-tests --no-fail-fast
cargo check --locked --offline --target-dir target/graph-tests -p mech-runtime --no-default-features --features source_default
cargo test --offline --locked -p mech-engine --lib --test canonical_call_literal_context --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --target-dir target/graph-tests --no-fail-fast
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 --exact live_float_edges_all_executors checked_call_boundaries
```

<details>
<summary>Replay the 194 CLI observations after the CLI build</summary>

Run this Python code in the repository root. For a baseline comparison,
use a separate build directory for each checkout and select the matching
CSV column prefix.

```python
import csv
import json
import re
import subprocess
from pathlib import Path

cli = 'target/graph-tests/debug/mech'
path = Path('docs/design/measurements/draft16-numeric-pairs.csv')
with path.open() as f:
    cases = list(csv.DictReader(f))
assert len(cases) == 97
for case in cases:
    for key, prefix in [('plain', ''), ('with_unit', 'd<m> := 1\n')]:
        src = prefix + case['program_with_escaped_newlines'].replace(r'\n', '\n')
        run = subprocess.run([cli, 'run', src], text=True, capture_output=True, timeout=15)
        display = ' '.join(line for line in (run.stdout + run.stderr).splitlines()
                           if 'Default filesystem' not in line).strip()
        if run.returncode:
            assert run.returncode == 1 and 'CanonicalProgramCompilationError' in display
            m = re.search(r'kind message: ("(?:[^"\\]|\\.)*")', display)
            assert m, (src, display)
            display = 'compile error · ' + json.loads(m[1])
        assert display == case['376ddedd18_' + key], (src, display)
print('194 CLI observations matched')
```

</details>

## Configured catalog calls and projections

The [production cases](../../../src/runtime/tests/support/catalog_parity.rs)
compare programs with and without an unrelated quantity declaration.
The starting CLI was `8bc6d980b8`. The first code change was `59e1ec0276`
and the second was `fd639d65b5`. In the table, both forms on the right
use the same installed library. The new tests use fresh sessions for
source, a compiled artifact and decoded bytecode under `NONE` and `ALL`.

| Program or observation | Original | Original plus a unit | After both changes |
| --- | --- | --- | --- |
| `math/add(3.0, 4.0)` | 7 | Unknown function | 7 |
| `+> stats` then `stats/sum([1.0 2.0 3.0])` | 6 | Unresolved import | 6 |
| `+> text` then byte length of `"µ"` | 2 | Unresolved import | 2 UTF-8 bytes |
| Rename `map/keys` to `labels` and use `counts_keys` | Row with a and b | Graph emission refused | The same row as `labels(counts)` |
| Select the first key, request a set, or name the row and take its length | a, set with a and b, 2 | Graph emission refused | a, set with a and b, 2 |
| `set/proper-subset({1,2}, {1,2,3})` | True | Graph emission refused | True, as for `⊊` |

The [CLI comparison](draft16-catalog-pairs.csv) contains 63 distinct
programs. Each ran as written and with `d<m> := 1` on a new first line.
Each cell records the last displayed result or the error category and
message. On `8bc6d980b8`, seven pairs succeeded in both forms and 32
succeeded only without the added declaration. On `fd639d65b5`, all 39
succeed in both forms with the same display. No previously successful
invocation changed its displayed result.

The other 24 pairs still fail in both forms. Three stop at document
indexing and 21 at compilation. The CSV retains diagnostic differences,
including shifted source offsets and different explanations for imports
outside the configured catalog. For example, importing `compare` as a
module yields an unknown-function-import error on one path and an
unresolved import on the other. These pairs measure agreement in
acceptance and displayed values. They do not establish the correctness
of the shared refusals or count toward the percentage on their own.

The spelling `counts_labels` fails even when `labels(counts)` succeeds.
A custom catalog supplies two qualified candidates and a legacy whole-name
binding for `counts_keys`. The diagnostic names both qualified candidates
before result conversion. Removing a custom export at graph construction
fails even if the operation still exists. The verifier independently
rejects a missing overload ID, input conversion or result.

The retained parser separates `counts_keys`, `m_f64` and the final
`_value` segment of a provider path. The provider grants just the exact
path. Two samples reach the output in order. Both forms of a function
input with or without the parameter name accept meters and reject
seconds. Declaration diagnostics identify the separator byte in value
names and in kind names written with either bracket style. The kind
diagnostic currently includes the offset in the diagnostic text.

### Who selects the call

| Commit | Git additions / removals | Responsibility that moved |
| --- | ---: | --- |
| `59e1ec0276` | +1,036 / −594 | Both import paths use the canonical import selectors and installed exports. Ordinary calls, checked value calls and receiver queries share `resolve_value_call`. Removed the linked catalog export switch and independent catalog signature builder. |
| `fd639d65b5` | +753 / −214 | Receiver projections retain the selected conversion and output rule. Shared builders pack set and map literals. Removed repeat selection for unary projections, separate set signature logic and the assumption that `map/keys` always produces a set. |

The totals include tests. Across engine, syntax and runtime source trees
the changes were +902 / −594 and +426 / −214. The seven `typed_*.rs`
modules grew by 184 lines overall to 4,757. Shared call selection removed
duplicate decisions but the migration has yet to shrink the adapters.
The checked record retains the export, declaration, operation contract,
overload and output rule. Graph construction checks the installed export
and contract before using the decision. Existing artifact operations and
the bytecode format are unchanged.

The common selection applies to supported pure value calls with one
output. Control arguments, source function signatures, ordinary function
compatibility, the type-name pre-scan and document routing still have
independent logic. The standalone checker without an installed catalog
still supplies intrinsic declarations. Sequence length, checked
combinatorial extents, effectful calls and event handlers still have
specialized handling. See [#1034](https://github.com/mech-lang/mech/issues/1034)
and [#1035](https://github.com/mech-lang/mech/issues/1035).

### Verification of catalog calls

Use the separate commands in [Reproduction](#reproduction) and the
additional checks below. For the CLI comparison, build the CLI test
profile there, then pass each unescaped program to `mech run` as one
argument. The CSV spells each line break as `\n`. For the focused hardware
test append `checked_call_boundaries` after the test arguments in the
combined backend command. Some suites share fixtures. Totals here are
per invocation and do not increase the denominator of the progress
measure. The compiler and runtime code is at `fd639d65b5`.

| Configuration | Result |
| --- | --- |
| Syntax and core | 605 syntax tests and 481 core tests passed. The separate `no_std` core check passed. |
| Compiler without default features | 409 library, 88 source and 29 memory tests passed. The artifact-only engine check also passed. |
| Engine with resident artifacts | 1,014 library, 172 source, 22 structure and 5 EKF artifact tests passed. |
| Standard source profile | 5 literal-context and 86 source tests passed. The runtime package check passed. |
| Standard library | 15 managed-function and 3 profile tests passed. All 19 projection tests passed after restoring the conflicting-output-rule diagnostic. |
| Runtime | 897 library, 52 constant binding, 73 graph and 69 acceptance tests passed. One manual profiler was ignored. |
| Focused backend checks | `checked_call_boundaries` passed with both optimization settings on the interpreter, resident CPU, Cranelift JIT and Apple M3 Metal. The live addition counted one add per step, on the host for the interpreter and dispatched for the other three. The final live table division recorded one kernel and one readback on Metal in each setting. |
| Independent formulas | NumPy checked 49,152 EKF components and three N-body turns. Maximum absolute differences were 2.49 × 10⁻¹⁴ and 8.88 × 10⁻¹⁶ respectively. This check does not execute a backend. |

```sh
export CARGO_TARGET_DIR="$PWD/target/graph-tests"
cargo test --offline --locked -p mech-stdlib --no-default-features --features full_compiler --test underscore_addressing
cargo check --locked --offline -p mech-engine --no-default-features --features resident-artifact
cargo test --offline --locked -p mech-engine --test canonical_call_literal_context --test canonical_source_semantics --no-default-features --features source_default --no-fail-fast
cargo check --locked --offline -p mech-runtime --no-default-features --features source_default
python3 -B -m unittest scripts.tests.test_draft16_progress
python3 -B scripts/draft16_progress.py --by-section --since 8bc6d980b8 --check
```

## Stored functions and argument order

Seven more groups have evidence at `6b5117ddea`. They cover arity and
argument names, callback substitution, dependent indices, contextual
specialization, a size witness following a row, function storage and
transfer modes. The [ledger](draft16-platform.csv) counts these as
S-0622, S-0636, C-0400, C-0402, C-0403, C-0461 and C-0462. The
[work list](../draft16-implementation-plan.md#work-list-for-pr-1030)
moves from 131 to 138 of 283 groups (46.3% to 48.8%). The additional
checks P-161 through P-165 have no weight in this score.

### Reproductions and controls

[44 distinct CLI programs](draft16-call-pairs.csv) ran with and without
a leading `d<m> := 1`. The baseline column identifies the build used for
each pair. We collected 31 on
`1456026ebe` before the specialization changes and 13 on `55063dfb98`
before changing argument binding. To repeat,
decode each literal `\n` in the first column as a newline and pass the
result as one argument to `mech run`. For the second run prepend the
declaration and a newline. The final columns give the exit outcome and
printed result or diagnostic on `6b5117ddea`.

| Acceptance of the two forms | Baseline | After |
| --- | ---: | ---: |
| Both run with equal printed results | 13 | 30 |
| Both run with different printed results | 0 | 0 |
| Only one runs | 4 | 0 |
| Both refused | 27 | 14 |

Two duplicate-parameter programs previously ran in the ordinary compiler.
Both now fail even if the function is unused. The other differences were
`diff(b: 3, a: 10)` and `diff(b: 3, 10)`. Adding the extra unit triggered
`unsupported Platform node BoundCallArgument`. All four executions now
give 7. Fifteen other programs previously refused in both forms now run.
Several refusals still have different diagnostics. The CLI comparison
includes an invalid unspaced `x+1` name and measures agreement only.

| Production probe | First observation | Checked behavior |
| --- | --- | --- |
| Stored and forwarded generics | Three graph cases stopped at `incompatible checked callback target`. The variance control passed. | A typed alias of `same` retains its instance. An untyped alias still needs specialization. A stored `zeros` returns widths 2 and 3 on separate calls. A later row argument supplies the specialization for `map(same, xs)`. |
| Imported generic observation | After removing an illegal primitive unwrap from the fixture, the unchanged compiler reported `an imported generic lacks evidence for a borrowed affine argument`. | Observation followed by consumption publishes 8. A producer that attempts to move the observation fails during linking. A cached request fails again on a second link. |
| Argument evaluation | Names were lost in the syntax adapter. | The writer test evaluates `first(b: log(@out,"B"), a: log(@out,"A"))` inside a final log. Delivery order is B, A, A. The verifier refuses a missing mapping before graph emission. |
| Mutable packet rows | Five GPS/IMU tests failed after the first change. An empty initializer restricted a live row to width zero. | Activation uses the retained receiver for state. All 62 GPS/IMU tests passed after the repair. The expanded suite passed 64 on the final code. |

The seven tests in [specialization_parity.rs](../../../src/runtime/tests/support/specialization_parity.rs)
and the [writer checks](../../../src/runtime/tests/support/writer_parity.rs)
exercise the public loader, a compiled artifact and a decoded artifact
with optimizations disabled and enabled. Compile refusals end before
activation. The engine tests cover a deliberately missing argument map,
a cached producer request after a failed link and a decoded signature
with parameter labels, tuple roles, dependent width and index bounds.

### Compiler changes and remaining overlap

| Commit | Added | Removed | Shared decision and superseded code |
| --- | ---: | ---: | --- |
| `55063dfb98` | 442 | 89 | A selected function carries its declaration and concrete signature. Stored calls no longer reconstruct the target from a name. The producer checks borrowed generic instances at link time in place of the blanket refusal. |
| `565e3ff141` | 22 | 16 | One binding lookup selects the retained kind in both tick and packet code. It removes two independent choices based on the initializer. |
| `f13b9baf15` | 260 | 190 | Both compilers use the core callback variance and bound check. A document declaration plan supplies result kinds and parameter names. This removes the separate substitution test and repeated header scans during body emission. |
| `6b5117ddea` | 485 | 151 | A single argument order maps written positions to formals for calls and effects. It replaces the ordinal searches and retains source order for evaluation. |

The four commits change 29 files (+1,200/−437 including tests).
The seven `typed_*.rs` files remain (+98/−46). The cache is scoped to
the defining module and keyed by declaration and concrete signature.
Reusing a checked body also replays its transitive link requirements.
The slot's public signature remains separate from the selected target.
The wire format is unchanged. Recompile to pick up new source checks.

Document environment selection, declaration collection across all
loading routes, some schema conversions and handler lowering remain
separate. Recursion with changing widths, partial owner moves, foreign
effectful callbacks and durable recovery still need production evidence.

### Validation on the call changes

On Apple M3 the final code passed 482 core tests, 530 compiler-only
engine tests, 1,217 full engine tests, 1,098 runtime tests (80 graph
cases, one manual source profiler ignored in the library), 208 CLI and
host tests, 92 source-default engine tests and 18 standard-library tests.
The core `no_std`, artifact-only engine and source-default runtime builds
passed. Counts are per command and overlap across profiles.

Both focused backend tests passed. The first run exposed an overly
specific diagnostic assertion. The compiler reported `shape mismatch: expected 2, found 3` at the expected phase. The rerun checks the actual
shape failure. In the live table control the interpreter executed one
division on the host. Resident CPU, native JIT and Apple M3 Metal each
dispatched one lane in both optimization settings. Name resolution,
linking, argument checks and effect delivery stay on the host. The
complete backend suite, long synchronous Metal trace and standalone
physics binaries have no new qualification from this run.

The [incoming CI run](https://github.com/mech-lang/mech/actions/runs/52365364179)
on `1456026ebe` had 17 passes, ten failures, two cancellations and one
unfinished native-plan job at the 28 December check. Affected jobs
included Windows, native code generation and policy, architecture,
distribution and mutation contracts. This observation establishes no
cause. CI results and verification coverage are tracked separately.

<details>
<summary>Commands run separately on the final code</summary>

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR="$PWD/target/graph-tests"
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --offline --locked -p mech-engine --lib --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --target-dir target/graph-tests --no-fail-fast
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --no-fail-fast
cargo test --locked --offline -p mech-runtime --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests
MECH_REQUIRE_GPU=1 cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 --exact live_float_edges_all_executors checked_call_boundaries
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
cargo test --offline --locked -p mech-engine --test canonical_call_literal_context --test canonical_source_semantics --no-default-features --features source_default --target-dir target/graph-tests --no-fail-fast
cargo check --locked --offline --target-dir target/graph-tests -p mech-runtime --no-default-features --features source_default
cargo test --locked --offline -p mech-stdlib --test profile_contracts --test managed_functions --no-default-features --features standard_compiler
cargo check --locked --offline -p mech-engine --no-default-features --features resident-artifact
python3 -B -m unittest scripts.tests.test_draft16_progress
python3 -B scripts/draft16_progress.py --history --check --since 1456026ebe
```

</details>

## Declarations and decoded interfaces

**56.9% verified** through `fb9ee7cfad`. The [case ledger](draft16-platform.csv)
adds evidence for 23 groups since `9443d6d586`, from 138 to 161 of 283.
Twenty groups are partial and 102 remain unverified. Some new tests
confirm behavior that already worked. Five additional probes (P-166 to
P-170) record narrower checks and have zero weight in the percentage.
The [work list](../draft16-implementation-plan.md#work-list-for-pr-1030)
describes the calculation. The release issue count and CI are separate.

### Observations from the public compiler

[55 paired CLI programs](draft16-module-pairs.csv) record both the output and
the first compiler diagnostic on `9443d6d586` and `51b1692057`. Execute each
program twice with `mech run`, once as written and once with
`d<m> := 1` on its own line first. The CSV escapes line breaks as `\n`.
The next two commits change only tests. The final compiler change shares root
node extraction between the full and smaller compiler profiles. Repeating
all 110 invocations at `4baebbb4a7` reproduced every outcome and diagnostic
in the last two columns.

| Default CLI outcome | Before | After |
| --- | ---: | ---: |
| Both versions execute with equal output | 17 | 24 |
| Both versions execute with different output | 0 | 0 |
| One version executes and the other fails | 5 | 3 |
| Both versions fail | 33 | 28 |

Across 110 individual runs, 14 refusals changed to successful execution.
Two invalid successes became compile errors. Both involved a function and a
binding claiming the same name. An unrelated unit now leaves those decisions
unchanged. No program that succeeded in both builds changed its printed value.
A pair of refusals can still have different diagnostics. For example, a
cycle of transparent aliases is diagnosed as a cycle in the document checker
and as unresolved local kinds by the linked checker.

All three remaining acceptance differences contain the declaration below.
The other two also contain disabled code. The plain program prints `:0`.
Adding an active unit still fails at `unsupported Platform node EnumDefine`.
This is an integration gap in [#1034](https://github.com/mech-lang/mech/issues/1034).
It does not count as an expected type rejection.

```mech
<signal> := :idle | :busy
out<signal> := :idle
out
```

The [module cases](../../../src/runtime/tests/support/namespace_parity.rs)
use fresh source, compiled-artifact and decoded-bytecode loaders with
optimizations disabled and enabled. Graph loading of the latter two uses
no producer files. A successful type-only check uses
[the interface suite](../../../src/engine/tests/draft16/kind_interfaces.rs).
Its consumers see decoded contracts without implementation bodies.

| Boundary | Initial observation | Required outcome observed after the change |
| --- | --- | --- |
| Name collisions | At `9443d6d586` both orders of a local function and variable could compile. Other duplicates could mention just one site. | Both orders identify the two lines and byte ranges. Constructor conflicts identify the originating declaration and suggest an explicit alias. A function and a kind alone can coexist. |
| Code blocks and virtual imports | At `b7da5ecb09`, an executable fence failed with `SectionElement`. A resolver exposing just `calendar` failed with `unknown-function-import`. | Root and hidden code publish 8. A module split across fences gives 7. Both the exact name and the sibling file resolver independently give 6. |
| Scope | At `30585bb470` an alias in a disabled fence hid `m` and produced `unknown scalar or declared kind`. | Named and disabled aliases before and after a declaration leave 1.5 m intact. An active alias for u8 publishes 7. |
| Dependency ambiguity | At `30585bb470` two decoded interfaces under the same module name were accepted with different kinds. | Conflicting u8 and u16 contracts fail before selection in either order. Equal duplicates check successfully. |
| Opaque identities | Forwarding, re-export and distinct declaration checks passed before the import rewrite. | The alias of a private result is forwardable. Only its defining module can unwrap the exact representation. The navigation example returns 90. A tag with identical physical u8 storage has a different public key when its defining module, first argument, second argument or size changes. |
| Family diagnostics | At `3021962409` a wrong type argument printed the internal nominal representation. A size in a kind position was an unknown name. | The message compares visible `tag(f64, u8, 3)` with `tag(f64, u16, 3)`. The wrong role reports `expected a kind, found size '3'`. A valid 3 by 3 alias uses the producer's f64 and its second linear element is 4. |
| Context and function contracts | Earlier checks already covered the two spellings and the nested effect limit. | Decoded read and write atoms preserve scope, path and payload. Removing either colon fails. The two zero-limit forms agree across aliases and decoded imports. A nonfunction operand fails at checking. |

### Changing widths on recursive entry

For C-0463 in §11.8, the following program must publish `7f64`. Run
`mech check` and `mech run` on the source with and without `--no-opt`.

```mech
step(v<[*T]:1,*n>, done<bool>) => <f64>
  ├ (*, true) => 7.0
  └ (*, *) => step([1 2], true).
out := step([4 5 6], false)
out
```

At `102865bb57` the direct call reached `unsupported scalar expression or recursive call`.
For mutual recursion, copy the declaration under `back`, leaving its call
to `step` intact. Have `step` call `back([1 2], false)` in its second arm.
Graph emission failed with `missing checked
specialization of main/step`. No artifact was available in either case.
See the [repair and reruns](#recursive-calls-with-changing-widths) for [#1035](https://github.com/mech-lang/mech/issues/1035).
Neither refusal counts as a correct result.

The [CLI regression](../../../tests/draft16_run.rs) isolates the other
half of the rule. With width fixed at three, changing the kind from f64
to bool or the length unit from meters to feet fails on recursive entry.
The diagnostic identifies the call on line 4 or 7. Both nonrecursive
controls publish `7f64`. At that checkpoint the negative tests alone left the group partial.

### Removal of duplicate work

| Commit | All additions / deletions | Production additions / deletions | Decision retained and prior code removed |
| --- | ---: | ---: | --- |
| `b7da5ecb09` | 497 / 157 | 267 / 157 | One declaration check records namespaces, role, origin and locations. It replaces the late duplicate-binding check, the linked symbol insertion check and the document function-import map. |
| `30585bb470` | 469 / 458 | 401 / 439 | `CanonicalSourceFrontend::check_module` uses the existing document collector. Removed `CanonicalTypedModule`, `lower_typed_module`, `Module::from_statements` and the parallel runtime dependency walker. Import requests retain referrer and intent. The sibling file is tried only on absence. |
| `b7bd8be90d` | 209 / 33 | 53 / 33 | One root traversal checks extension syntax and local shadowing. Removed the second descent through all fences. |
| `3021962409` | 176 / 141 | 138 / 136 | Source and catalog selectors use the original module, alias and path nodes. Removed the reconstruction of group strings and their later split on commas. |
| `51b1692057` | 188 / 8 | 30 / 6 | Reused scoped kind formatting at scalar and aggregate failures. Core kind application reports reversed argument roles. |
| `73515fe90c` | 65 / 0 | 0 / 0 | Compare the same retained subtrees before and after adding imports or aliases. Check both bracket styles and the initializer boundary. |
| `7e1e3967ac` | 1 / 1 | 0 / 0 | Assert both reported kind values at a rejected store. Removed the assertion on an internal Rust variant name. |
| `4baebbb4a7` | 26 / 26 | 26 / 26 | Extract source nodes during the shared root traversal. The smaller source profile and full compiler select from the same nodes. Removed the second match in the module checker. |
| `fb9ee7cfad` | 49 / 0 | 0 / 0 | Check recursive substitutions through both CLI commands. No change to production dispatch. |

The combined nine-commit diff covers 31 files (+1,624/−768). Production
changes cover 19 files (+860/−742). The totals exclude later ledger and
documentation changes. `typed_module.rs` is gone. Six `typed_*.rs` files
remain. The retirement audit still requests review. Its 28 matches fell
to 23, including environment selection, graph entry points, text and writer
handling and artifact guards. No new executable representation, backend
rules or wire revision were introduced. Remaining independent decisions
are listed [above](#where-the-frontend-still-splits).

### Verification of the declaration changes

Counts below refer to separate invocations, with overlapping tests. The
[reproduction commands](#reproduction) use the locked, offline profiles.
The backend rerun uses the full command below. Its six ignored cases
are the four long synchronous EKF traces, a latency run and the separate
hardware replay.

| Suite | Passed | Ignored | Evidence |
| --- | ---: | ---: | --- |
| Syntax | 608 | 0 | Six targets including the retained syntax and isolation cases |
| Core | 482 | 0 | The separate `no_std` check also passed |
| Smaller source compiler | 92 | 0 | Five call tests and 87 source tests. The `source_default` runtime and standalone `resident-artifact` engine checks passed. |
| Standard library | 18 | 0 | Managed functions and profile contracts |
| Compiler only | 533 | 0 | Library, memory and canonical source |
| Full engine | 1,220 | 0 | Library, source, structures and resident EKF artifact closure |
| Runtime | 1,111 | 1 | 897 library, 52 constant binding, 93 graph, 69 source acceptance. The manual admission profiler was ignored. |
| CLI and host | 209 | 0 | 158 library, 20 Platform CLI including standalone compilation and 31 host |
| GPS/IMU at the previous full compiler build | 77 | 0 | Existing graph, source and decoded controls with the hardware adapter required |

The two source profiles, compiler, runtime and CLI counts include the
shared extraction at `4baebbb4a7`. The CLI count includes `fb9ee7cfad`.
The 77 GPS/IMU tests ran before the final extraction change. Its repeat
and the long backend suite were still in progress at this checkpoint.
Neither is counted as a completed repeat.

The added cases in `checked_call_boundaries` reached the graph for
source, artifacts and decoded bytecode with optimizations off and on.
The recorded final table division took one interpreter host lane. Resident
CPU, native JIT and Apple M3 Metal dispatched one lane each. Metal recorded
one readback. The separate live journey adds 100 feet before dividing.
It executed **two** arithmetic lanes per tick, including one division.
Its Metal runs recorded two dispatches and two readbacks. The host
performed table conversion and publication. These observations describe
placement and provide no latency comparison.

```sh
MECH_REQUIRE_GPU=1 cargo test --locked --offline -p mech-gpu -p mech-stdlib --no-default-features \
  --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu \
  --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance \
  --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1
```

At `7e1e3967ac` the smaller source profile refused an unused field on
`ResolverDeclaration`. Sharing the extraction of retained nodes fixed both
builds without changing warning policy. The runtime suite had one transient
failure at `b7da5ecb09`. The workspace poll expected no events. The same
binary passed ten isolated repeats and later library runs passed.
At `51b1692057` the runtime graph and three backend tests still expected
`expected Meta`. All reached the intended rejection before activation.
The shared assertion now requires `expected <<u8>>, found <<string>>`.

The [previous CI run](https://github.com/mech-lang/mech/actions/runs/52371873266)
at `9443d6d586` reported 18 successes, 11 failures and one cancellation.
The ten [same-binary failures](https://github.com/mech-lang/mech/actions/runs/52371873266/job/161990274761)
matched the names and leading diagnostics in [#1055](https://github.com/mech-lang/mech/issues/1055)
after removing timestamps and normalizing whitespace and Markdown quoting.
Each remains open. This comparison covers only that job. Browser and Wasm
qualification, a fresh stack rehearsal and CI on the integration candidate
are outstanding.

`python3 -B scripts/draft16_progress.py --history --by-section --by-issue --check`
reproduces the work list. The issue table assigns the vote to the primary
assertion when its setup or subcases link elsewhere. The 161 completed
groups have 224 evidence rows at 24 revisions. All 24 resolve to commits
in this branch's history. The seven counter tests include a reopened group
and a setup attached to a different issue. Run them with
`python3 -B -m unittest scripts.tests.test_draft16_progress`.

## Recursive calls with changing widths

C-0463 in §11.8 bundles two obligations. New widths are valid on each
visit. A recursive call must preserve the type and unit arguments of
the active declaration. The two outcomes count once in the ledger.

### Reproductions on the production compiler

The [earlier example](#changing-widths-on-recursive-entry) failed at
compilation on the starting branch (`102865bb57`, compiler `4baebbb4a7`).
A second control used the same Boolean arms and no row parameter.

| Source variation | Before | After `b96e0f5104` |
| --- | --- | --- |
| Direct call with a 3-element seed and a 2-element recursive argument | Unsupported scalar expression or recursive call | Returns `7f64`. |
| Mutual call through `back`, generic element | Missing checked specialization of `main/step` | Returns `7f64`. Both the generic and the fixed-element programs work. |
| Fixed Boolean parameter, direct call | Ordinary source returns 7. Adding an unrelated meter declaration prevents compilation. | Both return 7. |
| Same parameter, mutual calls | Ordinary source rejects the cycle. Adding a meter declaration produces an unsupported-call error. | Both declaration orders and both entry points return 7. |
| Callback named like its enclosing function | Both return 4. | Both still return 4. The local parameter shadows the function. |
| Change `f64` to `bool`, or meters to feet, on recursive entry | Rejected while checking the binding. | The checker still identifies the change on line 4 or 7, before artifact creation. |

The CLI comparison used `check` and `run` with and without `--no-opt` for
nine row programs, plus eight ordinary and unit-bearing scalar controls.
The [production test](../../../src/runtime/tests/support/specialization_parity.rs)
also imports `step` from a separate producer. A fixed-element call reads 8
from the replacement pair `[8 9]`. Two length probes read 2 and 1,
including a generic length unit in feet. A cached body accepts a second
client of a different width. Two links with a changed element kind fail
without installing that client.

One live turn selects the second lane of the pair and adds one, yielding
10. Selecting index 3 is legal on the seed. On **both** attempts the
recursive visit fails with `IndexOutOfRange { index: 3, upper_bound: 2 }`
before addition. The previous 10 remains visible, no effects are staged
and restoring the valid selector produces another successful addition.

### Shared frame and remaining scope

The declaration collector and the checked module use the same call-target
walk and cycle test. The compiler records the actual input dimensions on
the call and keeps the size parameters open on a recursive body. An entry
in a mutual cycle can refer to a body that is still being checked. The
defining module records that association before returning to the caller,
so either function can serve as the root of the cycle.

Ordinary expression and statement bodies now share one frame decision.
The old rejection of all mutual cycles and the second reconstruction of
the argument tuple on each recursive edge are gone. Checked calls reuse
the same parameter locals, match blocks and recursive instruction. The
existing artifact checks the enclosing target and carrier. The bytecode
format and resident execution loop are unchanged.

Commit `b96e0f5104` adds 610 and removes 265 lines. Of those, 129 added lines
are in separate test files, and the engine changes include a link-time cache
test. The `typed_scalar.rs` change adds 104 lines of wiring. The retirement
audit on both `102865bb57` and `b96e0f5104` returns 1 with the same six files
and 23 matches for review. Those include the document routing decision, graph
entry, text and writer calls and handler segmentation. The adapter for checked
operands still has to construct frame
schemas and bind their edges to the lexical scope. The broader frontend
migration, functions passed around a recursive cycle, effects, transfers
and recursion across comprehensions need separate coverage. The result
here concerns value arguments and changing widths.

### Running the recursion checks

```sh
cargo test --locked --offline -p mech-runtime --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests -- recursive_frame --nocapture
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --test canonical_source_completion --no-fail-fast -- recursive
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 checked_call_boundaries recursive_frame_rebinds_each_argument
```

The first GPS/IMU run against the enlarged test set used the intermediate
compiler and reproduced the ordinary mutual-call refusal (77 passes and
one failure). The focused `draft16_conformance` rerun on the shared
implementation passed both tests. It includes the recursive case in
`checked_call_boundaries` on four executors, plus a resident-only run.

Across source, compiled artifact and decoded bytecode, with optimizations
disabled and enabled, the first valid live visit recorded one addition
in each of 24 combinations. The interpreter counted one host lane.
Resident CPU, native JIT and Apple M3 Metal each dispatched one lane,
with one readback on Metal. Selection, frame handling, bounds and
publication still use the shared runtime. The failed accesses caused no
additional arithmetic dispatch. These observations do not qualify
standalone native compilation of this program.

The compiler-only engine profile passed 534 tests. The resident engine
profile passed 1,259 including the 38 `canonical_source_completion` tests.
The CLI and host passed 209. The core `no_std` check passed.

## Nominal identity and enum declarations

**57.6% verified** with evidence through `8b2d1910ef`. S-0121 brings the count to 163 of 283.
A refined `u8` equal to 6 stays an integer. A client can construct a month
from it explicitly. Both forms of construction and a type alias preserve
the identity of `calendar/month`. The client cannot substitute a bound
number, a day or another module’s month. The starting CLI already enforced
the local distinction. The new test follows the result through independent
modules and decoding.

### What an unrelated unit changed

```mech
<signal> := :idle | :busy
out<signal> := :idle
out
```

On `3ffd4d76fe` the CLI printed `:0`. Adding `d<m> := 1` above the program
failed at compilation with `unsupported Platform node EnumDefine`. The same
failure occurred on line 6 with either disabled fence in the
[55 paired programs](draft16-module-pairs.csv). On `8b2d1910ef` all three
pairs print `:0` in both forms. A bare atom also used to fail with
`unsupported Platform node Literal` on the linked path.

| Paired CLI outcome | `3ffd4d76fe` | `8b2d1910ef` |
| --- | ---: | ---: |
| Both run and print the same result | 24 | 27 |
| Both run and print different results | 0 | 0 |
| One runs, one is rejected | 3 | 0 |
| Both rejected | 28 | 28 |

Read the first CSV column, expand escaped newlines, then run
`mech --no-config run "$source"` with and without the leading declaration.
These 110 runs compare acceptance and printed values. Two refusals can
still have different causes. In the graph tests, the output key must
identify the defining module and the variant order must match even
when two enums print the same ordinal.

### What changed in the compiler

The retained document supplies enum definitions to the existing declaration
collector. Both paths resolve payload schemas through `enum_schema`, choose
variants through `DocumentTypes::resolve_tag` and construct values through
`SemanticBuilder::pack_tag`. This removes separate arity checks and
the split between constant and live constructor selection. A checked tag
records the selected variant and payload kind per occurrence. The linked
builder passes the converted edge to the same packer. Bytecode keeps the
existing declaration table and schema encoding. Exported interfaces can
now contain the two additional kind variants described in the
[migration notes](../type-system-draft16.md).

Two additional checks failed during development and passed after repair.

* Reusing a catalog argument type for an aliased payload dropped the
  interval. A `u8:1..=12` payload accepted 13. The declaration projection
  now keeps the interval. Both the alias and direct spelling accept 12
  and reject 13 during compilation.
* The decoded result had the right ordinal and key, but the declaration
  table only contained root definitions. It now retains declarations from
  the linked modules. The decoder test checks the producer path and key.
  Duplicate variants in a serialized kind or exported return are rejected.

P-171 through P-173 track these extra probes without adding votes.
The compiler change added 1,315 lines and removed 398, including
+913/−379 in production crates and +47/−3 in the six `typed_*.rs` files.
The retirement audit still returns 1 with six files and 23 matches. Alias
dependency resolution and function planning still differ between the
document and linked paths. Unit-bearing enum payloads and general match
lowering remain open in [#1034](https://github.com/mech-lang/mech/issues/1034).

For example, both paths currently reject `:data<m>` as an unknown scalar
or declared kind. The range rejection reports an interval violation
in the document path and `value outside interval 1..=12` in the linked path.

### Verification of the enum changes

The [catalog census correction](https://github.com/mech-lang/mech/commit/58a3637932)
accounts for `math/exp` by name. On the starting head the test counted
121 retained entries against 120 expected. On `2c084ec712` the identical
command first stopped on dead code in `MatrixEqual` and `line_shape`.
Allowing only those warnings in a temporary build reproduced 121 against
120. The corrected test checks the 120 retained entries and every named
addition, 152 in total. No operation was added to the catalog.

| Local run | Result |
| --- | --- |
| Core and standard library | 482 core tests and 18 standard-library controls passed. Core `no_std` and resident-only engine checks passed. |
| Engine | 535 passed in the compiler-only profile and 1,260 in the resident profile. |
| Runtime | 1,145 passed, including 98 graph tests. The manual source-admission profiler was ignored. |
| CLI and host | 209 passed. |
| Four executor configurations | Five focused tests passed in `draft16_conformance` with hardware required. The filter excluded 87 tests. |
| Syntax | 608 passed. |
| GPS/IMU | 82 passed. Source and decoded graph checks passed on all four executors in both optimization settings. The adapter reported Apple M3 (Metal). |
| Progress tool | Nine tests passed, including grouped setup and subcase lookup. |

Each positive namespace case ran from retained source, compiled artifact
and decoded bytecode with optimization off and on for interpreter,
resident CPU, native JIT and Apple M3 Metal. Schema checks and enum
construction run on the host. In each optimization mode the separate
live table division reported one host lane for the interpreter and one
kernel with one lane on each other executor. This run did not qualify
the entire backend suite or standalone physics AOT.

The independent NumPy check compared 49,152 EKF components with maximum
absolute difference 2.49 × 10⁻¹⁴. The two N-body calculations differed
by at most 8.89 × 10⁻¹⁶ over three turns of 60 components. These are
formula checks. The script reads previously recorded latency data.

<details>
<summary>Commands for this checkpoint</summary>

```sh
export CARGO_TARGET_DIR="$PWD/target/graph-tests" CARGO_INCREMENTAL=0
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=4
cargo test --locked --offline -p mech-runtime --lib --test canonical_constant_binding --test canonical_call_visibility --test canonical_declaration_handoff --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --no-fail-fast -- --nocapture --test-threads=1 checked_call_boundaries a_refinement_is_not_a_nominal_declaration enum_
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --no-fail-fast
cargo test --offline --locked -p mech-engine --lib --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --no-fail-fast
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast
cargo test --offline --locked -p mech-core --features full --lib
cargo check --locked --offline -p mech-core --no-default-features --features no_std
cargo test --locked --offline -p mech-stdlib --test profile_contracts --test managed_functions --no-default-features --features standard_compiler
cargo test --offline --locked -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu -- --test-threads=1 --nocapture
cargo check --offline --locked -p mech-engine --no-default-features --features resident-artifact
python3 scripts/check_draft16_physics.py .
python3 -B -m unittest scripts.tests.test_draft16_progress
python3 -B scripts/draft16_progress.py --check --case S-0121 --case C-0559 --since 3ffd4d76fe
```

The physics script requires NumPy. For the census comparison run
the runtime command with only `--test canonical_call_visibility` and
append `-- configured_catalog_census_rejects_unbound_names_before_arguments --exact`.

</details>

## Matrix operations and tick publication

At `ac110d6721`, the [case ledger](draft16-platform.csv) supports 171 of
283 groups (60.4%). The eight additions cover §§4.1, 4.2.1, 5.3.1, 5.4,
11.7 and 11.9. They include tests of behavior that already worked.

For example, the seven valid pairs in C-0434 produce a scalar and a row
in both operand orders. The fixture repeats those cases with an unrelated
unit, three loads, two optimization settings and four executor
configurations. **All of that evidence earns one group.** A refusal
can earn credit too. C-0435 requires rejecting four lossy combinations at
compilation and permitting an explicit conversion before addition.
No configuration count can satisfy a missing rejection.

### Production observations

The [CLI cases](draft16-promotion-pairs.csv) use `mech --no-config run`
with the recorded source as one argument. Replace each `\n` in its source
column with a line break. The paired run prepends `tag<m> := 1` on a
separate line. Entries show the exit code and final value or diagnostic.
The final 21 rows are single controls. Replaying the source column
reproduced all 129 recorded observations on the new CLI. The test harness checks storage
kinds and raw bits independently of the printed output.

| Observation | At `356f13fb2b` | At `ac110d6721` |
| --- | --- | --- |
| 54 distinct pairs | 27 gave equal values, 16 rejected both and 11 differed in acceptance | 39 gave equal values and 15 rejected both. Rejection text can still differ. |
| `[u32] < [f32]` on `[1 2]` and `[2 2]` | `[true false]` or a missing lane plan | `[true false]` with either declaration environment |
| Row plus column | The linked path refused the axes | The two axes of a 1 × 3 row and a 2 × 1 column produce 2 × 3. Index 2 is 5 for the sum and true for the comparison. Incompatible 2 × 3 and 3 × 2 operands fail at compilation. |
| `[f64] + [c32]` | Ordinary CLI activation could not bind the kernel. The runtime harness already passed the real-only pair in its own profile. | Both CLI forms and the graph harness produce a complex row. A live replacement leaves 16777217 in the real part and 3 in the imaginary part. |
| Subtract 2 from `[1 2]` in `u32` or store `[5 7] / 2` in `u32` | Ordinary activation failed. The linked check rejected the program earlier. | Both fail during compilation, for integer underflow and fractional conversion respectively. |
| Two neighboring inch values against 0.1778 meters | Both CLI forms lacked the lane plan | The results change from `[true false]` to `[false false]` after a live update. |
| 21 independent unit and interval controls | 13 ran and eight failed | Unchanged exit codes and outputs |

The 11 acceptance differences were nine ordinary-only successes and two
linked-only successes. The comparison that previously failed both ways
accounts for the twelfth newly executable pair. The CLI counts and the
additional P-174 to P-177 regressions do not add extra groups.

`arithmetic_unit_survives_store_and_call_boundaries` uses 0.5 meters and
one foot. An unannotated sum stores `0x3fe9c0ebedfa43fe` in meters. A
centimeter output, field, parenthesized initializer or either update
stores `0x40541eb851eb851f`. Passing the sum to a centimeter parameter
or multiplying the sum by one before storing it yields
`0x40541eb851eb851e`. One binary64 step distinguishes the latter two
results.

### Compiler changes and remaining decisions

- `0466c6564d` (+138/−27 with tests) replaces separate tick placement
  decisions with `activation_entry`. The new live row test first exposed
  stale publication while the numeric changes were in progress. A small
  control with `~x<u32> := 1` and `product := x * 2u32` before a tick
  incrementing `x` read 2 on the first tick instead of 4. After the change,
  the independent equation yields 2, 4, 6. When the handler reads the
  equation directly or through another binding the sequence is 2, 2, 4.
  Only the trailing independent equations move past the handler.
- `ac110d6721` (+951/−288 with tests) removes the linked fixed-matrix cast
  loop and separate operand conversion from scalar lowering. Ordinary
  numeric matrices use the core promotion and comparison decisions too.
  The shared builder uses `CheckedOperation`, `MatrixLanes` and existing
  graph operations to apply the selected conversions, comparison and
  arithmetic. The verifier checks both result axes. Known failures in
  small immutable arrays are checked before activation. A row with scalar
  peers can use an ordinary comprehension at its current width. Widths
  zero, two and three are tested in both operand orders.
- Across both changes the engine source changed +637/−315. The
  `typed_*.rs` subset changed +35/−194. There is no new bytecode,
  interface version or executor. Rebuild old source to pick up the
  revised plans. The retirement audit still exits 1 with six files and
  23 matches. Ordinary and linked resolution still have separate entry
  points, environment discovery, operand collection and diagnostic
  construction. A single successful differential set does not establish
  parity for the language.
- When a kernel accepts only scalar inputs, converting two live matrix
  operands or a rectangle with live extents still has limits. Fixed
  expansion consumes the specialization budget of 4,096. Unsupported
  operations fail explicitly. This work leaves #1034 and #1043 open.

### Qualification of this change

The production fixture is `src/runtime/tests/support/promotion_parity.rs`.
`checked_call_boundaries` ran the positive probes on interpreter, resident
CPU, native JIT and Apple M3 Metal with optimizations disabled and enabled.
Each used fresh source, artifact and decoded loads. With a live `u32`
updated to 16777217 and an `f32` peer of 1, the tests reset the counters
before each step and required host lanes on the interpreter or dispatched
lanes on the selected backend for each of `+`, `-`, `*` and `/`. The
separate live table division reported one host lane on the interpreter
and a one-lane dispatch on each other executor, with one readback on
Metal. Integer, exact comparison, conversion, publication and transaction
work can remain on the host. The checks do not establish whole-program
GPU execution or standalone native parity.

| Local command group | Passed | Scope |
| --- | ---: | --- |
| Compiler-only engine | 536 | Separate Cargo invocation |
| Resident engine | 1,261 | Includes artifact closure and compiler validation |
| Runtime | 1,155 | 108 graph cases, 69 acceptance cases, 897 unit tests and 81 other integration cases. One manual source-admission profiler ignored. |
| Focused backend conformance | 11 | 91 filtered out |
| GPS/IMU test binary | 92 | Includes shared graph regressions and eight replay configurations |
| CLI and host | 209 | CLI library, Draft 16 execution and host tests |
| Standard library | 18 | Profile contracts and managed functions |
| Core | 482 | Full library |
| Syntax | 608 | Compiler library and selected integration targets |

The separate core `no_std` and engine resident-only checks passed.
All nine progress-counter tests passed. Rustfmt reported existing
differences in `comprehension.rs` and `document_lowering.rs`. Comparing
formatting edits with `356f13fb2b` found no new differences in the
changed Rust files. Hosted CI, standalone physics, browser and full
synchronous Metal qualification remain separate.

<details>
<summary>Commands for the matrix and tick checkpoint</summary>

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR="$PWD/target/graph-tests"
cargo test --locked --offline -p mech-runtime --lib --test canonical_constant_binding --test canonical_call_visibility --test canonical_declaration_handoff --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests
cargo test --offline --locked -p mech-engine --lib --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --target-dir target/graph-tests --no-fail-fast
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --no-fail-fast
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 checked_call_boundaries promotion_parity implicit_tick_retains
MECH_REQUIRE_GPU=1 cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
cargo test --locked --offline -p mech-stdlib --test profile_contracts --test managed_functions --no-default-features --features standard_compiler
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --offline --locked --target-dir target/graph-tests -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
cargo check --offline --locked -p mech-engine --no-default-features --features resident-artifact --target-dir target/graph-tests
python3 -B -m unittest scripts.tests.test_draft16_progress
python3 -B scripts/draft16_progress.py --check --since 356f13fb2b
```

</details>

## Live matrices and call boundaries

From `f1c4b45c7d` to `b155bf7951`, five groups in §11.9 gained
production evidence. The ledger rose from 171 to 176 of 283 groups.
Separate probes for matrices, the browser and mixed documents add no
extra credit. The [44 CLI comparisons](draft16-live-matrices.csv) record
the two actual CLI results, with newlines in the source escaped as `\n`.
Use `mech --no-config run "$source"` with each compiler. For long rows
the CSV gives the character count and SHA-256 of the last display line.
The runtime assertions check the values directly.

### What the new evidence establishes

| Case | Required behavior and observation |
| --- | --- |
| C-0481 · Divisibility | An unconstrained live integer centimeter argument needs proof, even with an initial value of 100. The modulo guard admits the proven arm. An explicit checked binding produced 1 m at 100 cm. At 101 cm it failed twice before the instrumented addition, leaving 1 m visible. |
| C-0482 · Scale overflow | 42,949,672 m reached the function as 4,294,967,200 cm. A wider input domain was refused at the call. The next integer overflowed at an explicit conversion. |
| C-0483 · Restricted parameter | For an integer parameter in 0 through 3 m, 300 cm returned 3. The compiler refused 301 cm for a fraction and 400 cm for exceeding the interval. |
| C-0484 · Floating conversion | Conversion worked both ways between feet and meters. The largest finite binary64 meter value overflowed on conversion to feet before function entry. Two failures retained the prior answer. |
| C-0485 · Arithmetic kind | The scalar and row sums used unsigned 32-bit meters. Overflow in that sum aborted before storage in unsigned 64-bit centimeters. |

On the starting revision the first two independent-filter tests failed
during compilation with `scalar-only operation on a live matrix extent`.
The rectangular test reached resident binding and failed at
`core/rescale-f64`. All seven matrix tests now run. In the rollback test
the two filters first produce matching widths 4 and then 3. Changing the
index callback produces widths 2 and 3. Two attempts return
`InvalidShape`, with the last three flags still visible and zero staged
actions. Restoring the callback lets the next turn commit. This is a
pure numeric case. The combined provider cleanup test C-0559 remains
open in [#1040](https://github.com/mech-lang/mech/issues/1040).

The other fixtures check zero width, changing 2 × 3 to 3 × 2, mixed
meter and centimeter operands, rational quotients and complex components
at all three precisions. A 65 × 65 broadcast uses one
`core/quantity-compare` operation before and after encoding. The tests
check all 4,225 outputs again after a tick. A failed later lane leaves
the whole previous matrix visible.

Of the 44 CLI probes, 23 failed before and now run. Eighteen of those
formerly hit the scalar-only restriction, four could not bind the
resident operation to the layout and one exceeded the expansion budget.
The other 15 successful programs retained the same final display line.
Six probes still fail for the expected reasons. In `live-diff` the
first evaluation sees widths 3 and 2 and refuses activation. In
`limits-live481` and `limits-wide482` the checker reports
`unproved scaling or refinement` at argument 1 before graph emission.
Three closed inputs still fail with the original overflow, fractional
store and interval diagnostics.

### What changed and what still differs

| Commit | Lines added / removed | Replacement |
| --- | ---: | --- |
| `779b4aa476` | 1,198 / 492 | The builder emits a checked operation with matrix ports. The resident implementation applies the existing scalar rules to current axes. This removes the per-element source expansion and scalar-only restriction for those operations. |
| `4e0625f52c` | 150 / 6 | Added scaled-argument tests and separated recurring arguments from initial values. The first change discarded too much initializer information. |
| `76f60033a5` | 414 / 105 | Host and mixed compute loading project defaults from the same checked document. Removed the two recompilations that treated live inputs as their defaults. |
| `ec6dc2d01b` | 51 / 40 | Retired the separate matrix conversion decision. A proven interval can remove the range test while the result still needs both axes and a physical widening. |
| `3481109080` | 82 / 8 | The architecture check follows the shared arithmetic planner through both routes and verifies catalog lookup and kernel selection. |
| `b155bf7951` | 20 / 15 | Restrict evidence at argument entry. Restore rejection of a known fractional store and a known invalid table update, and avoid a redundant copy in a closed graph. |

The net diff through the last implementation commit spans 27 files
(+1,880/−631 including tests and policy scripts). The two modified
`typed_*.rs` files account for +9/−12. The retirement audit still
returns 1, with six such files and 23 sites to inspect. The
`needs_type_environment` decision remains. Declaration and operand
collection, handler dispatch and callback binding are still separate
in parts of the compiler. This work keeps the existing graph, operation
names and bytecode encoding. A previous runtime can reject these new
matrix port combinations. Rebuild the producer and consumer together.

The resident operation checks the broadcast dimensions and work budget
before applying the scalar primitive. It visits lanes in column-major
order and maps to snapshot storage at the boundary. Device selection
does not change unit or interval decisions. The ordinary arithmetic
kernels can dispatch to an accelerator. Checked scale conversion,
exact arithmetic, verification and publication remain host work.

A zero default no longer makes a live divisor a known zero. The new
tests check 25 divided by 50, defaults of 5, 5 and 10 in dependency
order, and compile-time rejection of a closed zero divisor. The
[prior browser job](https://github.com/mech-lang/mech/actions/runs/52400137008/job/162086528676)
failed before publication. The mixed resource test also caught implicit
context captures. They now have negative controls with zero provider
plans. At `d6d3bf973e` the sampled value worked but directly forwarding
a context still failed with `Variable requires a variable stem`. The
[context argument change](#context-arguments-and-restricted-reads)
below covers the previously excluded variant.

### Verification on the Apple M3

The new matrix and argument probes run through `checked_call_boundaries`.
They passed with source, a compiled artifact and a fresh decode of
bytecode for the interpreter, resident CPU, native JIT and hardware
Metal, with optimizations off and on. The final live table division
recorded one host lane on the interpreter, one dispatched kernel on
each other executor and one device readback on Metal. This measures
that division. It does not imply that an entire turn ran on the GPU.

| Local profile | Result |
| --- | --- |
| Core and syntax | 482 and 608 passed |
| Compiler-only and resident engine | 536 and 1,261 passed |
| Runtime and mixed resource planning | 1,165 and 13 passed. One manual source-admission profiler ignored. |
| Standard library and CLI/host | 18 and 209 passed |
| Backend conformance and f64 artifact tests | 113 passed, six ignored. The one filtered hardware physics test passed in its own invocation. |
| GPS/IMU | 101 passed after removing completed build artifacts to recover disk space. The initial build failed before tests. |
| Reduced configurations | Core `no_std` and engine `resident-artifact` checks passed |
| Python | 39 type-system policy tests and ten ledger tests passed |

These are per-command results with shared fixtures. They overlap.

The two browser frames were `[11,24,12,25,13,26]` and
`[21,44,22,45,23,46]` on both CPU and **software WebGPU**. Browser
results are separate from the native hardware Metal run. The standalone
CLI tests cover the compact programs already in the suite. No standalone
physics AOT qualification is claimed.

The separate `gpu_source_and_bytecode` test began on
`ec6dc2d01b`, before the final argument evidence correction. It used
the graph executor on Metal. The new argument and matrix controls
ran separately with the corrected checker. Across three routes and
two optimization settings, the EKF four-frame fixture stayed within
2.23e−16 of its reference. The separation, inversion and variance
failures reached 4, 12 and 18 divisions respectively. Each six-step
demo dispatched 1,710 kernels. The array, named gather, annotated
gather and extracted difference N-body programs all kept 3,420 lanes
over three steps. Enabling batching reduced dispatches and readbacks
from 3,420 each to 90 each. The scalar program kept 5,040. The largest
component error observed across 30 runs was 8.881784197001252e−16.
The tests ran alongside other builds, so these are work counts only.

The NumPy control verified the fixture digest and 49,152 quantities
over 4,096 EKF frames. It reported maximum absolute differences of
2.4869e−14 against the matrix model and 1.42109e−14 at the frozen
endpoint. The two N-body controls differed by about 8.88e−16.
These are formula checks. Four full-trace cases, the full deterministic
hardware replay and the single-filter latency test were ignored.

The type-system policy probes 01, 03 and 25 passed at `2c084ec712`
and failed at `f1c4b45c7d`. The repaired checker follows actual call
sites and the installed catalog on both routes. All 39 of its tests
passed. A rustfmt comparison of the 25 Rust files touched since
`f1c4b45c7d` found no new formatting hunks. Existing differences remain
in `document_lowering.rs`, `frontend.rs` and the runtime's `compiler.rs`.
The [CI run at the starting revision](https://github.com/mech-lang/mech/actions/runs/52400137008)
had 17 successful jobs, 12 failures and one cancellation.
The [same-binary job](https://github.com/mech-lang/mech/actions/runs/52400137008/job/162086528881)
reported 63 passes, ten failures and two ignored. Each failing name
and leading diagnostic matched its entry in [#1055](https://github.com/mech-lang/mech/issues/1055).
The causes and fixes remain open.

The subsequent ledger tool change `d6d3bf973e` adds 81 lines and removes
two in two files. `--audit-references` checks credited rows against Rust
declarations at the recorded revisions and looks up CLI controls in
this report. It found all 88 distinct Rust names and both CLI controls
across 270 credited rows. The 28 cited revisions for these rows make
this a historical record. The audit cannot check the content of a test
or certify the latest tree.

For this run, 77 of those names also occur as passing test names in
the logs. The other 11 are helpers. The backend harness calls
`callbacks`, `quantities` and `writers`. The quantity suite calls
`table_sources`, `refined_stores` and `evidence_boundaries`. The call
and floating boundary suites cover `check_float_edges`,
`check_host_scaling`, `check_quantity_receivers`, `check_revised_baseline`
and the `opaque_scan` helper in Platform composition. Test names can
span multiple requirements. Conversely, a single group can require
multiple tests. This cross-check of names cannot replace reading the
assertions or testing all target configurations.

The interval and remainder controls documented above were also rerun
with both optimization settings and with and without an adjacent
meter binding. Across 76 CLI invocations the 44 successful values
and 32 expected refusals agreed. These checks add no new groups.

<details>
<summary>Commands for live matrices and call boundaries</summary>

The Rust commands use a populated Cargo cache. The Git audit requires
the credited commits and the physics script needs NumPy.

```sh
export CARGO_TARGET_DIR="$PWD/target/graph-tests" CARGO_INCREMENTAL=0
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=4
cargo test --locked --offline -p mech-runtime --lib --test canonical_constant_binding --test canonical_call_visibility --test canonical_declaration_handoff --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests
cargo test --locked --offline -p mech-runtime --test canonical_mixed_resource_planning --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --no-fail-fast --target-dir target/graph-tests
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 --skip gpu_source_and_bytecode
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 --exact gpu_source_and_bytecode
MECH_REQUIRE_GPU=1 cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast
cargo test --offline --locked -p mech-engine --lib --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --target-dir target/graph-tests --no-fail-fast
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --no-fail-fast
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
cargo test --locked --offline -p mech-stdlib --test profile_contracts --test managed_functions --no-default-features --features standard_compiler
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --offline --locked --target-dir target/graph-tests -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
cargo check --offline --locked -p mech-engine --no-default-features --features resident-artifact --target-dir target/graph-tests
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_type_system scripts.tests.test_draft16_progress
python3 -B scripts/draft16_progress.py --check --audit-references --since f1c4b45c7d
python3 -B scripts/check_draft16_physics.py .
export CARGO_TARGET_DIR="$PWD/target"
python3 -B scripts/build-wasm.py --profile browser-compute-canary --locked
python3 -B scripts/smoke-canonical-compute-browser.py --software-adapter
```

</details>

## Context arguments and restricted reads

At `38ced36f6c`, changing a mixed coordinator from `peek(@compute/sample/result)`
to `peek(@compute)` with the matching parameter view produced
`source-semantics/missing-typed-child: Variable requires a variable stem`.
An unused function generated one read plan even when the root expression
was simply `42`. Both failures were reproduced before changing the planner.

| Production case | Observed on the revised compiler |
| --- | --- |
| `canonical_mixed_binds_only_called_function_resource_reads` | Zero plans for the unused helper. Passing sampled numbers or passing contexts directly, through renamed parameters, by name or repeatedly resolved both resource bases, one ordinary provider plan and a binary64 result schema. |
| Capture, storage and return | `source_context_obligations_precede_host_access` and the mixed case reject implicit capture. The mixed case also rejects a stored or returned context and a wider forwarded view before provider planning. |
| Typed reads | An intermediate build accepted a string requirement for a binary64 sample. The final check reports `context-payload` at compilation. The compute port uses binary64 on the host even for a binary32 kernel. |
| `mixed_context_arguments_reach_resident_reads_and_writes` | The clock parameter reaches a nested helper and the scene parameter reaches a send. The coordinator delivered 67.5 and 73.5 in order. A missing write grant blocked activation before reading, preparing or delivering. |
| `alias_views_are_checked_before_sharing_an_observation` | Reading milliseconds through the seconds-only alias failed in either evaluation order with zero plans. Two legal views of seconds produced one observation per turn. |
| [#1009](https://github.com/mech-lang/mech/issues/1009) · `restricted_cli_views_survive_admission_and_decoding` | With host grants for both paths, `@first/1` and `@same/1` each read `north`. The wider `@all/2` read `south`. The denied second argument, widening and added write each failed at compilation without a provider observation. These are controls for existing restrictions. |

For the two alias cases, positive programs ran from source, the compiled
artifact and decoded bytecode with optimizations off and on. The mixed
test uses `compile_mixed_source` and loads the resulting coordinator
artifact directly and after decoding, also in both modes. It checks
polled and driven input. The compute section stays idle. These checks
exercise host admission and resident execution. They claim no GPU dispatch.

### What moved

[27f36c5eda](https://github.com/mech-lang/mech/commit/27f36c5eda402a08d2b3f2c0183271d4275712af)
replaces the runtime's document walk for writes and use of unbound read
references with checked requirements from the canonical compiler. The
compiler binds parameter-relative operations to actual contexts through
calls. It records named argument positions and payload schemas against
their source occurrences. The builder reuses the binding and schema when
emitting graph operations. The runtime checks each view before sharing
a sample. Context arguments do not allocate ordinary data slots.

For this change, production code grew by 856 added and 252 removed lines,
including +48/−31 in the existing `typed_*.rs` files. It shares the formal
input collector, argument ordering and payload schema builder, and drops
the redundant scalar schema wrapper. Tests changed by +195/−35.
[2935b1c141](https://github.com/mech-lang/mech/commit/2935b1c141a86a82ff789f871626219ff1919aa3)
added 128 lines for the CLI regression. The separate build fix
[7f414cd695](https://github.com/mech-lang/mech/commit/7f414cd695c3f5b659db776997f72a00f6200305)
aligns the row helper's feature gate with its caller (+1/−1).
The wire format, scheduling and transaction protocol are unchanged.

The retirement audit still exits 1 with six files and 23 matches.
Mixed context planning and the linked checker still have distinct
declaration environments. Mixed views currently require explicit kinds.
A physical port alone cannot prove unit or refinement compatibility.
General callbacks, protocol and revocation combinations, and observing a
staged assignment remain open in [#1038](https://github.com/mech-lang/mech/issues/1038).
The three newly verified groups cover explicit contexts and restricted
reads. The additional samples cover only part of S-0781 and C-0411.

### Checks for the context change

The compiler-only run passed 536 tests, the resident engine 1,261 and
the source profile 92. The runtime command passed 1,202 with the manual
profiler ignored. A rerun of the 13 mixed planning tests also passed
after adding reordered arguments and an attempted return of a context.
The affected Rust files had no new formatting differences against
`38ced36f6c`.

The isolated source fixture reproduced the unused `resolved_row` build
failure. All 14 catalog cases passed after the feature gate change.
After the last argument binding edits the isolated profile passed
`cargo check`, and the standard browser package built. This was a build
check. The compute canary and hardware executors were not rerun for this
host-only migration.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=4
cargo test --locked --offline -p mech-runtime --lib --test canonical_mixed_resource_planning --test canonical_constant_binding --test canonical_call_visibility --test canonical_declaration_handoff --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --no-fail-fast --target-dir target/graph-tests
cargo test --locked --offline -p mech-runtime --test canonical_mixed_resource_planning --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --no-fail-fast --target-dir target/graph-tests
cargo test --offline --locked -p mech-engine --lib --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --target-dir target/graph-tests --no-fail-fast
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --no-fail-fast
cargo test --offline --locked -p mech-engine --test canonical_call_literal_context --test canonical_source_semantics --no-default-features --features source_default --target-dir target/graph-tests --no-fail-fast
cargo +nightly-2026-03-03 run --locked --offline --manifest-path tests/fixtures/full-source-runtime/Cargo.toml --target-dir target/isolated-full-source
cargo +nightly-2026-03-03 check --locked --offline --manifest-path tests/fixtures/full-source-runtime/Cargo.toml --target-dir target/isolated-full-source
python3 -B scripts/build-wasm.py --profile browser --locked
python3 -B scripts/draft16_progress.py --check --audit-references --since 38ced36f6c
python3 -B -m unittest scripts.tests.test_draft16_progress
```

## Callback results, guards and delivery

At `f20d180c46`, a writer can return a quantity to the rest of an
expression. Here is the direct case from the
[production tests](../../../src/runtime/tests/support/writer_parity.rs).
It uses the [relay module](../../../examples/draft16/relay.mec) and
requires a grant for `cli://cli/stdout/line`.

```mech
+> relay/{<logger>}
+> @out := cli/stdout
report(@dest<logger>, label<string>, x<m_u32>) => (result<m_u32>) :=
  @dest/line <- label
  result := x + 1<m_u32>.
answer<m_u32> := report(@out, "observed", 6<m_u32>) + 2<m_u32>
answer
```

The caller receives **9 m** and the sink receives **one** line.
A second test changes a callback between turns. The installed body
stages two sends, then tries to store half of 5 m in whole meters.
The same store also runs in a second implementation before its sends.

| Implementation or edit | Where it stops | Staged this attempt | New deliveries | Committed distance |
| --- | --- | ---: | ---: | ---: |
| Bind the two-send implementation to a one-write slot | Compilation rejects bound 2 | — | — | — |
| Send twice, then divide under the open contract | Checked store, twice in succession | 2 each | 0 | 5 m |
| Divide before both sends | Checked store, twice in succession | 0 each | 0 | 5 m |
| Select `report` | Commit | 1 | 1 | 6 m |
| Restore the first implementation | Commit | 2 | 2 in order | 3 m |

These checks together earn **one** group, C-0587. The regression also
checks the prior value after every failed attempt. C-0559 still needs
a production participant with a retained owner and a cleanup record.
A failed numeric store cannot establish those properties.

### Baseline and controls

| Probe | Actual earlier observation | Result at `f20d180c46` |
| --- | --- | --- |
| Compare 150 cm with 1 m and return text | `0ce74cf40c` refused an unsupported operand or recursive call during compilation | Returns `far` with no write grant |
| Use a writer’s quantity result in addition | `0ce74cf40c` reported `unknown scalar @out` during compilation | Returns 9 m and sends once |
| Select a writer returning whole meters | `0ce74cf40c` refused a callback outside the scalar or text contracts | The silent body leaves 5 m unchanged. A selected half fails twice. A rejected replacement leaves the prior reporter installed. |
| A false guard sends before falling through | `36260b45e6` reported `missing checked match input` during compilation | The sink sees `guard` then `last`. The limit checker charges both. Exclusive result arms fit one. |
| An outer slot calls a second slot or bypasses it | `36260b45e6` failed resident admission with `InvalidDependency` at node 3 | The four turns deliver `inner`, `bypass`, `bypass` and silence. Changing the inner slot does not enable the bypassed call. |

The other controls pin the six accepted and three refused combinations
of `echo`, `log`, `twice` with `quiet`, `limited`, `writer`. An outer limit
of seven preserves the inner limit of one. The checker refuses negative,
fractional, live and oversized bounds. Widening to `writer` gives an
unknown bound at the next binding. A comprehension can call `observe`
through `quiet` without a write grant. Both `record-line` and `forward`
are refused there, even with `echo` as argument. The call tests also
cover a lambda with and without a concrete slot.

### Changes to the compiler and planner

| Commit | Production +/− | Tests +/− | Removed and retained decisions |
| --- | ---: | ---: | --- |
| `36260b45e6` | 1,021/1,127 | 224/0 | Deleted `typed_writer.rs`, the text call walker, the string-result switch, the distinct writer operand, the event text branch and statement grouping by writer names. Checked arguments and result conversion now flow through one inliner for linked calls. |
| `f20d180c46` | 193/61 | 276/16 | Removed the requirement for each formal to have a runtime match operand. Context and function wildcards stay lexical. Pure matches keep the existing control block. A checked effectful match uses ordered sites and lazy result checks. |

The [ordered emission helper](../../../src/engine/src/source_semantics/ordered_effects.rs)
works on existing pending graph nodes. It separates pure regions at actual
provider sites, including sites inside a helper. Only values needed by a
later region cross the boundary. A stable selector remains visible to the
resident record and byte reservation analysis. The activation planner
permits a guarded external step to receive the predicate and payload
from separate blocks with identical trigger dependencies, in the absence
of suspending matches. State writers retain exclusive ownership. The
scheduler, receipt identifiers, grant checks, bytecode and wire metadata
are unchanged. Recompile source to obtain the new graphs.

The combined production diff against `0ce74cf40c` is +1,204/−1,178.
Within `typed_*.rs` it is +713/−1,172. The retirement audit still exits
1 with five files and 14 matches, down from six and 23. Module routing,
ordinary and linked expression traversal, trigger selection and packet
initialization still have separate decisions. Installing arbitrary host
targets, ownership transfer through slots, provider assignments, general
branch joins and durable recovery remain open.

### Verification of ordered calls

The production controls are `checked_callback_expressions_preserve_selection_and_write_prefixes`
and `linked_writers_keep_bounds_grants_and_order_after_decoding` in
[draft16_graph](../../../src/runtime/tests/draft16_graph.rs). Accepted
programs execute with optimizations off and on in fresh runtimes for
source, compiled artifacts and decoded bytecode. Only the source runtime
has a module resolver. Missing grants are tested before a positive load.
Removing the grant table from the bytecode must also fail. The negative
binding cases inspect compiler diagnostics before any artifact loads.

| Suite | Result |
| --- | --- |
| Runtime with compute | 919 unit, 121 graph and 69 source acceptance tests passed. The manual source admission profiler was ignored. |
| Compiler only | 415 unit, 92 source semantics and 29 memory tests passed. |
| Resident engine | 1,020 unit, 38 completion, 176 source semantics, 22 structures and five EKF closure tests passed. |
| Ledger | Nine groups advanced, from 179 to 188 of 283. Two more now have partial evidence. The reference audit checked 294 credited rows across 31 revisions. All ten progress tests passed. |

The [backend suite](../../../hosts/gpu/tests/draft16_conformance.rs)
includes the same callbacks in its interpreter, resident, JIT and
Metal configurations. Callback selection, grant checks and delivery are
host work. A successful run alone cannot establish accelerator dispatch.
The separate live table division reports one host lane in the interpreter
and one dispatched lane on each of the other three configurations with
optimizations off and on. Metal ran on an Apple M3. The PR records the
wider run results separately.
These ledger entries require production behavior at their respective
phases. Whole-program AOT and device-resident execution remain separate.

<details>
<summary>Reproduce the callback checks and wider qualification</summary>

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=4
cargo test --locked --offline -p mech-runtime --lib --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --no-fail-fast --target-dir target/graph-tests -- --test-threads=3
cargo test --offline --locked -p mech-engine --lib --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --target-dir target/graph-tests --no-fail-fast
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --no-fail-fast
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
MECH_REQUIRE_GPU=1 cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
python3 -B scripts/draft16_progress.py --check --audit-references --since 0ce74cf40c
python3 -B scripts/draft16_progress.py --case C-0587 --case C-0559
python3 -B -m unittest scripts.tests.test_draft16_progress
```

</details>

## Checked activations and host limits

**191 of 283 required groups have evidence (67.5%).** Three groups
advanced since `fe7f7a5553`. Another 24 groups have partial evidence and
68 are unverified. A group can include several distinct obligations.
The [writer tests](../../../src/runtime/tests/support/writer_parity.rs)
and the [capacity tests](../../../src/runtime/src/runtime/program/tests/writer_capacity.rs)
show what one group means in practice.

| Group | What the caller can rely on |
| --- | --- |
| C-0410 · Writer restrictions | The compiler rejects implicit output capture, a read-only argument and a callback with possible writes in a comprehension. A write-free callback runs. A live grant denial blocks a previously installed writer. |
| C-0465 · Finite-use grants | Compiled access rejects a five-use grant before provider planning or sampling. Changing a previously valid grant blocked two attempts while the published sample stayed at 3.5. After authorization returned, the next read published 4.5. |
| C-0588 · Authority and bytes | A one-write callback cannot change the path or payload kind, or bypass live denial. One 100 KiB send failed under 96 KiB and delivered once under 256 KiB. All four subcases count together. |
| C-0586 · Partial at this revision | A read through a write-free callback costs zero writes. [Removal and recovery evidence](#consuming-provider-inputs-in-a-resident-turn) came later. |

The larger budget originally failed in external preparation. The ledger
compared 102,621 measured bytes to a 65,897-byte estimate even when the
outbox had room. The retained outbox now asks the live ledger permit to
cover the measured bytes before binding the batch. Reservations by other
callers and retained records still consume space. Two denied attempts left
the record limit intact. Releasing the competing reservation allowed the
retry. Only byte coverage can grow.

### What changed in the graph

| Commit | Production +/− | Tests +/− | Change |
| --- | ---: | ---: | --- |
| `b779edbc88` | 1,011/1,318 | 395/17 | Removed the independent tick and packet statement compilers and separate initializer, update and observation schema decisions. Document values, local bindings and clocked statements now use the same checked emitter. |
| `9632b3c0bf` | 7/3 | 60/0 | Reused the live permit for measured delivery sizes. Kept site IDs, grant validation, record limits and publication order. |
| `a15a82c493` | 0/0 | 118/0 | Added tests for provider calls under a changing grant and for path, payload and write restrictions. |
| `0d9dbc027e` | 0/0 | 43/1 | Replaced the old document callback refusal with a decoded selector check. Both initial targets return the string. Only the logging target sends on load. Selecting a new target never replays the turn. |

The [document emitter](https://github.com/mech-lang/mech/blob/3a04c4f3fa0f4d7b002e731ae52249ffd2693425/src/engine/src/source_semantics/typed_calls.rs)
shares state ownership, trigger checks, ordered captures, constraint
publication and result selection with the ordinary builder. The graph
revision, bytecode envelope, resident coordinator and execution defaults
are unchanged. Composed packet handlers still require evidence that their
blocks occur in the same order and scope and that observations can be
assigned unambiguously.

The [activation controls](../../../src/runtime/tests/support/checked_activations.rs)
cover source, compiled artifacts and decoded bytecode with optimizations
disabled and enabled. Each live route gets a fresh runtime.

| Case | Starting point or issue found during migration | Verified behavior |
| --- | --- | --- |
| Tick and idle sibling | At `fe7f7a5553`, the extra unit and sibling took a path that reported `unsupported event value`. The plain and single-tick controls passed. | Both sibling orders, with or without the unit, give 358, 359, 0. |
| Independent clocks | Four handlers hit the old composition restriction. A competing writer missed the ownership diagnostic. | Four local scopes produce totals 0, 11 and 22. A conflicting writer and a trigger write fail at compilation for their respective reasons. |
| History | An intermediate build overwrote a row before a lagging reader captured it. | All candidate reads precede group publication. Both declaration orders give 123, 212, 321, 432. |
| Observations | The intermediate compiler lost read evidence across arguments and initially assumed every packet was a row. | Direct and forwarded reads convert 1.25 and 2.5 m to 125 and 250 cm. The former blanket matrix refusal test now checks both declared axes before and after decoding. Live 2×3 and 3×2 inputs preserve orientation. An incompatible shape leaves the previous epoch and output intact until correction. |
| Publication | The intermediate document constraint failed to preserve the requested result. A private final owner could expose an earlier output. | The public value starts at 1, advances to 2 and stays there on two failures. An untransferred owner as the final output is a compile error. |
| Packet guard | The combined handler and a fourth activation exercise a failure before a later division. | The failing guard preserves prior state and delivery history. A valid sample commits. |

The compiler and runtime changes total +1,018/−1,321 in production
and +616/−18 in tests. The `typed_*.rs` subset changed +737/−1,146.
The three remaining `typed_*.rs` files contain 3,745 lines, down 409 from
4,154 at `fe7f7a5553`. The retirement audit still exits 1 with 14 matches.
Ordinary and checked documents still have separate entry points. Module
discovery, checked calls, scalar and aggregate lowering still have decisions
to consolidate. Assignment visibility, partial owner moves, queue
consumption and durable recovery remain open.

### Checks on the activation change

The compiler-only profile passed 536 tests. The resident engine profile
passed 1,261. The resident-only and core `no_std` checks passed.
All 13 mixed resource planning cases passed. The runtime profile passed
1,180 tests and skipped only the manual source-admission profiler.
All 128 graph tests passed again after extending the document callback
case.
The GPS/IMU binary passed 110 tests. Its executor comparison covered
the interpreter, resident CPU, native JIT and Apple M3 Metal with both
optimization settings. In the live journey control, two eligible lanes
ran on the host interpreter. Each other backend dispatched two kernels.
Metal recorded two readbacks. The host handled observation, authorization,
scaling, staging and publication.

The ledger audit found the cited references for 307 credited rows across
32 revisions. These rows include subcases and extra controls. Only the
283 fixed groups enter the percentage. All ten counter tests passed.

<details>
<summary>Reproduce the activation and budget checks</summary>

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=4
cargo test --locked --offline -p mech-runtime --lib --test canonical_constant_binding --test canonical_call_visibility --test canonical_declaration_handoff --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests -- --test-threads=3
cargo test --offline --locked -p mech-engine --lib --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --target-dir target/graph-tests --no-fail-fast
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --no-fail-fast
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
cargo check --offline --locked -p mech-engine --no-default-features --features resident-artifact --target-dir target/graph-tests
cargo test --locked --offline -p mech-runtime --test canonical_mixed_resource_planning --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --no-fail-fast --target-dir target/graph-tests
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1
python3 -B -m unittest scripts/tests/test_draft16_progress.py
python3 -B scripts/draft16_progress.py --check --audit-references --since fe7f7a5553
python3 -B scripts/draft16_progress.py --case C-0588 --case C-0586
```
</details>

## Observable ownership across a failed turn

The [ownership controls](../../../src/runtime/tests/support/ownership_parity.rs)
in `72816b522d` close three gaps in test coverage. These are existing
production behaviors. The commit adds 139 test lines and changes no
compiler, runtime, optimization or bytecode rule.

| Group | What a program can rely on | How the result was checked |
| --- | --- | --- |
| S-0800 · Transfer markers | An alias keeps the owner's restrictions. A consuming parameter takes ownership on entry even if the body ignores it. | The ignored input returned 99 after an observation of 7. The sum was 106. Reading the owner again failed. Misplaced markers on the local, output or either side of an alias failed at compilation. |
| C-0412 · Observation and transfer | Reading the encoder position preserves the owner. Passing the encoder transfers it. Finishing consumes the successor. | Both reads returned 7, giving 14. Removing the consuming marker failed. Using either old name after its transfer identified the earlier operation and source line. |
| C-0416 · Retained owner | A failed turn keeps the committed encoder. A successful turn needs a successor in the retained slot. | The missing assignment failed at compilation. The live test below made the old and candidate owners distinguishable through the public position. |

The encoder holds a position and a byte dictionary. Each tick transfers
it to a helper which increments the position, then calls a replaceable
function on a distance stored in whole meters.

| Attempt | Distance operation | Public position | Committed distance |
| --- | --- | ---: | ---: |
| Load | None | 7 | 10 m |
| First tick | Halve | 8 | 5 m |
| Second tick | Halve, fractional store rejected | 8 | 5 m |
| Retry | Same rejection | 8 | 5 m |
| Retry after callback change | Keep distance | 9 | 5 m |

A leaked increment would have raised the last position above 9. The
owner itself stayed private. This checks observable rollback through the
resident coordinator. It leaves prepared resource cleanup, recovery
after interruption and partial moves open. In particular C-0559 still
requires external cleanup and delivery evidence.

The positive cases ran on resident CPU from source, a compiled artifact
and decoded bytecode, with optimizations off and on. Each load creates
a new runtime. Negative cases require the compile diagnostic. The wider
runtime invocation passed 1,183 tests including 131 graph tests. The
manual source profiler was skipped. The reference audit located 317
credited rows across 33 revisions, including child cases and extra
controls. The fixed denominator remains 283.

```sh
cargo test --locked --offline -p mech-runtime --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests -- ownership_parity --nocapture
python3 -B scripts/draft16_progress.py --case C-0416 --case C-0559
python3 -B scripts/draft16_progress.py --check --audit-references --since 56d3c673a7
```

## Powers of measured values

S-0509 in §5.6 earns one point for all the cases below. The result of
raising a measured value depends on the unit, its scale and the
representation. A declaration of a square-meter receiver cannot rescue
an incorrect intermediate operation.

```mech
area(x<m>) => <(m ^ 2)_f64> := x ^ 2.
~d<m> := 10
~> tick { d += 1<m> }
x := area(d)
x
```

| Program or change | Observation at `5f73cd70a4` | Result at `b243f3d0fb` |
| --- | --- | --- |
| Square a length | `d * d` returned 100. `d ^ 2` stopped at graph construction with a missing checked arithmetic plan. | The product, power, named exponent and helper all publish 100 then 121. Each result has the same semantic key as square meters. |
| Square an f32 row of centimeters | Graph construction lacked a matrix lane plan. | The row goes from [100, 400] to [100, 900] in square centimeters. |
| Raise a typed base to 3 | `2u32 ^ 3` returned binary64 8. An unrelated quantity could prevent compilation entirely. | The integer and binary32 variants return 8 in the original representation with either document. |
| Use a mutable exponent on a length | Without a handler the initializer could reach emission as evidence, failing there for a missing plan. | Checking rejects a mutable exponent even before the first change. The ordinary floating power with live exponent still works. |
| Change a fixed proof into a live i32 slot | The first implementation of the new operation allowed this edit during validation. | Validation rejects the altered graph at the power node. The decoded calculation also checks the actual exponent before use. |

A centimeter base of 10 squared and stored in square meters is exactly
1/100. At 20 the result is 1/25. The reciprocal of a whole meter value
uses a rational representation. The complex square of 3 + 4i feet has
components −7 and 24 in square feet. Cubing represented binary64 0.3
meters gives `0x3f9ba5e353f7ced8` in cubic meters. Rounding the square
first would increment the low bit. An odd power preserves negative zero.
A guarded reciprocal skips the zero input and returns 1/4 on the next
turn. The tests use independent expected magnitudes and compare semantic
keys to explicitly declared result kinds.

On an unsigned eight-bit base, a known 16 meters squared fails at
compilation. The live test begins with 15. Two attempts to change it
to 16 fail with an arithmetic error. Both leave 225 visible with zero
staged effects. Selecting the valid callback then publishes 144.
The [writer tests](../../../src/runtime/tests/support/writer_parity.rs)
exercise delivery separately.

### Shared arithmetic and compatibility

| Commit | Added | Removed | Change |
| --- | ---: | ---: | --- |
| `e033c0bde9` | 20 | 29 | Removed the full-compiler kind dependency from numeric emission. The existing aggregate schema builder owns the physical shape of a mixed key. |
| `b243f3d0fb` | 657 | 55 | Includes 338 lines of tests. Removed the two value-only power shortcuts and the ordinary compound-assignment bypass. |

The core now records the exponent with the operand steps in the existing
binary decision. Matrix and scalar lowering use that decision. Static
checks retain exact magnitudes until the operation rounds. A named
mutable sample cannot determine the unit of future results. The existing
catalog implements dimensionless floating powers with compatible operands
and its scalar rational/integer signature. An intermediate build replaced
both, changing the 4,096-turn N-body trajectory and leaving two closed
mask shapes unresolved. Restoring those kernels restored the original
expectations without modifying either test.

The shared resident numeric kernel implements `core/quantity-power` for
fixed powers that need it. It receives the represented input, the actual
exponent and a constant i32 witness. Validation checks the witness in
ordinary nodes, control blocks, iterations and comprehensions. The
kernel charges for scratch space and work before constructing the result.
The existing bytecode and graph layouts are unchanged. An older runtime
needs a binding for the new operation to execute such a graph.

The three remaining `typed_*.rs` files contain 4,113 lines. Their combined
diff since `7e6bf7f6fa` is +2,713/−3,354. Source traversal, module routing
and some call and destination decisions still differ between the
ordinary and linked compilers. [#1034](https://github.com/mech-lang/mech/issues/1034)
tracks that work.

### Verification of powers and the browser build

The runtime passed 1,352 tests. That includes 905 library cases, 52
constant-binding cases, 326 Draft 16 graph tests and 69 source acceptance
cases. The only ignored test was the manual source-admission profiler.
The five tests in `quantity_powers.rs` include a wire validation probe.
The four execution cases exercise the public loader, compiled graph
and decoded bytes with both optimization settings. Static rejections
occur before artifact creation. The core passed 489 tests, the full
engine 1,238 and the compiler-only profile 549. The CLI and host suites
passed 209 tests. The CLI printed `f64 100` for the square of 10 meters
and `r64 1/100` for 10 whole centimeters squared and stored in square
meters. It printed `u32 8` for `2u32 ^ 3` both with and without an
unrelated meter binding. Each command was run with and without
`--no-opt`. Semantic keys are checked by the graph tests.

Four targeted backend tests passed with hardware required on an Apple M3.
The interpreter, resident CPU, native JIT and Metal configurations agreed
on the powers, key operations, floating and shape cases. Exact fixed
powers run in the shared host kernel. A separate filtered dot product
reported five host lanes in the interpreter and five dispatched lanes
each for resident, native and Metal. Optimization reduced dispatches
from five to two for each of the latter three. Metal readbacks went from
five to two. These counters apply only to that control. Standalone
compilation of the new operation and a full synchronous Metal EKF trace
remain unverified.

The [standard browser](https://github.com/mech-lang/mech/actions/runs/52552080668/job/162599269245),
[isolated full source](https://github.com/mech-lang/mech/actions/runs/52552080668/job/162599269198)
and [native planning](https://github.com/mech-lang/mech/actions/runs/52552080668/job/162599269533)
jobs at `5f73cd70a4` all reported E0432 and E0433 in
`numeric_emission.rs`. I reproduced both errors using the
`browser_project` feature and the wasm32 target. The same check and
standard WASM build succeeded after the import repair. The separate
browser compute canary passed on the CPU and software WebGPU. The
isolated full-source fixture passed its 14 catalog cases with its own
locked dependency graph. Native planning still needs an independent
rerun.
The [same-binary job](https://github.com/mech-lang/mech/actions/runs/52552080668/job/162599269399)
had 63 passes, ten failures and two ignored tests. Each failure matched
a name and normalized first diagnostic in the
[base job](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607946).

The ledger audit found 323 named Rust functions and two CLI controls
across 550 credited rows with references to 77 revisions. It checks
citations, independently of test execution. The counter passed all 12
unit tests. The release checklist remains separate.

```sh
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --test draft16_graph -- quantity_powers
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 quantity_powers_all_executors map_keys_all_executors live_float_edges_all_executors unit_and_shape_boundaries_all_executors
python3 scripts/build-wasm.py --profile browser --locked
python3 scripts/build-wasm.py --profile browser-compute-canary --locked
python3 scripts/smoke-canonical-compute-browser.py --software-adapter
cargo +nightly-2026-03-03 run --locked --offline --manifest-path tests/fixtures/full-source-runtime/Cargo.toml
python3 -B scripts/draft16_progress.py --check --by-outcome --case S-0509
```

## Measurements across suspension

The checked machine at `cddc6fff01` uses its declared units before and after
a suspended transition. [#1034](https://github.com/mech-lang/mech/issues/1034)
still covers other evidence that can change during a suspension.

```mech
whole(x<m_u32>) => <m_u32> := x.
#Measure(distance<cm_u32>) => <m_u32>
  | :Start(distance<cm_u32>)
  | :Saved(distance<cm_u32>).
#Measure(distance) -> :Start(distance)
  :Start(x) ~> :Saved(x)
  :Saved(x)
    ├ x % 100<cm_u32> == 0 => whole(x)
    └ * => 0.
#Measure(100<cm_u32>)
```

The result is one meter. Changing the saved payload to 101 centimeters
selects the fallback. Changing it to 200 gives two meters. Put the guard
on the first state instead and the compiler rejects an implicit call in
the second state. Both patterns bind a variable named `x`. Only the value
matched by the guard has a proof of divisibility. To validate an unknown
value as whole meters at runtime, first store it in an explicit binding
such as `meters<m_u32> := x`.

| Production probe | Before | After |
| --- | --- | --- |
| Preserve the input, including through a kind alias | At `a7a0540923` the `u32` control returned 100. The declaration with `cm_u32` failed with “canonical kind is missing”. | The alias and the direct declaration both return 100. The decoded result kind matches the centimeter declaration. |
| Add 50 cm and return meters | Retaining only the signature got past the original declaration. The body still rejected `cm` in the addition. | The immediate and suspended transitions return 1.5 m. A pair of local definitions in a block gives the same answer. |
| Pass time instead of length | Missing kind information could mask a dimension error. | Entry, transition and return reject incompatible dimensions. The sum rejects mismatched operands. |
| Add 25 cm twice to a local quantity | The helper alone stopped at `unsupported function-local update`. | The helper and the machine arm both publish 1.5 m. Replacing the first increment by 25 seconds rejects both at the addition. |
| Pass a resumed integer distance | The guarded program stopped at the machine declaration. | Only the selected guard permits the call. Divisibility by ten is insufficient. A checked store of 101 cm fails on both attempts before publication. A fresh load of 100 cm on the same runtime succeeds. |
| Pass a rational distance | A direct 25 cm call already produced 1/4 m. The implicit live form already failed to prove fit. | A checked binding after suspension also produces exactly 1/4 m. A denominator of 9223372036854775807 fits in centimeters but scaling 1 over that denominator to meters exceeds the reduced limit. The closed call fails at compilation. Both live attempts fail during the continuation, with no visible result. A valid reload succeeds. |

**What counts toward the percentage.** S-0571 combines these admission
cases with the existing lossless argument, refinement, shape and entry
checks. The related S-0836 group stays partial. This run checks the
current row and measurement, with no claim for a suspended affine capture.
A failed first load has no published program. Recovery here loads a valid
program into the same runtime. Retrying an accepted turn after a crash has
separate recovery tests.

### Compiler and compatibility

The declaration retains the checked kind alongside each physical schema.
This removes signature reconstruction from erased schemas. State construction
and matching use the same payload layout. Each arm starts with fresh
symbolic bindings, then the checker applies its own guard. The verifier
checks the existing statement records before graph construction. Local
definitions and updates use the same emitter inside functions and machine
arms. The existing match, capture, suspension, and publication operations
still own execution. There is no new bytecode format or runtime operation.

Relative to `a7a0540923`, the compiler diff adds 651 lines and removes
258, including moving the existing arm collector to the declaration.
Tests add 278 lines and remove 32. The three `typed_*.rs` files total
4,184 lines, up 71. The function-only statement match and repeated state
constructor decoding are gone. The checked module still supplies its own
expression emitter to the shared control builder. Ordinary documents
without that environment still use schema-based emission. Destructuring
measured payloads into component bindings and capturing affine owners
across suspension remain open.

### Reproduction and limits

```sh
cargo test --locked -p mech-runtime --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --test draft16_graph -- suspension::
MECH_REQUIRE_GPU=1 cargo test --locked -p mech-gpu -p mech-stdlib --no-default-features \
  --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu \
  --test draft16_conformance -- measured_continuations_all_executors --nocapture --test-threads=1
python3 -B scripts/draft16_progress.py --case S-0571 --case S-0836
```

In both optimization modes the 12 suspension tests check failures at
compilation or execute the positive and live cases with a fresh loader
for source, a compiled artifact and encoded then decoded bytecode. For a
failed load the test checks that the host has no output before the next
attempt. The public CLI also returns 100 for the saved centimeter value
and 1 for the guarded meter call in both modes. Removing the guard makes
the call fail at compilation with the missing scaling proof.

The three selected backend tests passed with hardware required on Apple M3.
The harness resets the counters per load. On the decoded local-update case
with optimization off and on the interpreter ran two host additions.
Resident CPU, native JIT and Metal each dispatched two binary64 additions,
with two device readbacks on Metal. The exact rational case recorded zero
floating dispatches. It uses host conversion and control flow.

The runtime suites passed 1,359 tests, including 333 graph tests, with
one manual admission profiler ignored. CLI and host suites passed 209.
Core passed 489 and its separate `no_std` check. The full engine passed
1,238. The compiler-only engine passed 549 and the selected syntax
suites passed 613. The browser project passed the
`wasm32-unknown-unknown` compile check. This run did not qualify standalone
machine AOT or rerun the full physics workloads on a device.

The progress audit checked 554 rows at 78 revisions, 328 Rust function
names and two documented CLI controls for completed groups. All 12
progress-script tests passed. Run
`python3 -B scripts/draft16_progress.py --check --audit-references --since a7a0540923`
to reproduce the change of one group.

On the starting head, [the same-binary job](https://github.com/mech-lang/mech/actions/runs/52558743750/job/162620200637)
recorded 63 passes, ten failures and two ignored tests. All ten test names
and their normalized leading diagnostics match the [base run](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607946).
[Public CLI selection](https://github.com/mech-lang/mech/actions/runs/52558743750/job/162620200648)
failed separately. Its workflow lists every ignored test and its checker
expects three. Replaying the 101 listed names against the checker at
`2c084ec712`, `a7a0540923` and `cddc6fff01` reproduced the same selection
error. All three revisions have identical blobs for the workflow, checker
and public test file. That replay checked the list only. It did not
execute the ignored public build cases or validate a new native build.

### CLI suspended ticket

The [ownership case](https://github.com/mech-lang/mech/issues/1039)
covers S-0854. Run this program with
`mech --no-config run --max-live-turns 1` and repeat with `--no-opt`.
For the direct control keep the first two lines and call
`finish(ticket({id: 7u64}))`. For the refusal use
`finish(x) + finish(x)` in the saved arm.

```mech
<ticket!> ::= <{id<u64>}>
finish(t<ticket!>) => <u64> := t.id.
#Hold() => <u64>
  | :Start(t<ticket>)
  | :Saved(t<ticket>).
#Hold() -> :Start(ticket({id: 7u64}))
  :Start(x) ~> :Saved(x)
  :Saved(x) => finish(x).
#Hold()
```

At `cddc6fff01` the direct call returned 7. Both machine variants
stopped at `unsupported payload kind Nominal`. At `f3b49e8b0e` the
direct and saved versions print `u64` and `7`. The duplicate exits 1
with `stale owner x` on line 8. Both optimization settings agree.

`MachinePort::storage` preserves the checked nominal kind separately
from the private record layout. `DeclaredFsm::check_operands` retains
the borrow through each guard. `MachineArm::select_payloads` gives the
selected body the existing `Frame::transfer` check. A second field
cannot capture the same ticket. A guard or a machine parameter cannot
give one away. Matching record layouts with different issuers fail.

Previously the readiness check used the instance and root alone.
`ReactiveInstance::publish_continuation_candidates` now stamps new
wakeups with the publication epoch. `same_root` retains the scheduler's
identity comparison. The old token remains valid after an abort or drop
and expires on publication of a successor, including a second yield of
the same root. `declared_fsm_saved_ticket_moves_only_on_publication`
checks both the original and decoded artifact. The retry returns 7 once.
`repeated_fsm_yields_rotate_ready_roots_within_one_instance` checks
rotation across roots. Optional scheduling remains open under
[#1034](https://github.com/mech-lang/mech/issues/1034).

The public source, artifact and bytecode controls exercise direct,
synchronous and suspended calls. The two guarded paths yield 8 and 11.
`suspended_ticket_all_executors` passes with optimization off and on
under interpreter, resident, native and Metal on Apple M3. The saved
integer ticket uses zero floating kernels, lanes or readbacks in each
configuration. This control gives no evidence of asynchronous reader
lifetime in S-0867.

### Numeric port checks and checkpoint reproduction

At `324e94518f`, `ResolvedBinary::validate_ports` rejects a forged
binary32 result for binary64 arithmetic even if the steps agree with
the forged result. Before this change the port check accepted it.
`Number::plan_binary` and validation share `exact_integer_ratio`.
A measured unsigned 64-bit maximum divided by itself still yields
the reduced rational 1. Neither input needs an independent narrowing
conversion. See `matching_steps_cannot_authorize_narrower_arithmetic_ports`
and `exact_integer_ratios_check_the_reduced_result_instead_of_narrowing_operands`.
This adds evidence to [#1043](https://github.com/mech-lang/mech/issues/1043).
The remaining conversion combinations still need qualification.

`git diff --numstat 60bbeab850 324e94518f` gives +30/−21 production
and +34/−0 tests. `git diff --numstat 324e94518f f3b49e8b0e` gives
+93/−19 production and +215/−2 tests. The previous local ratio
selection branches and root-only wakeup comparisons are gone.
No public caller or separate frontend was retired. The retirement scan
on `f3b49e8b0e` still finds 14 references and three of the seven files
(4,754 lines at `7e6bf7f6fa`). The remaining files are
`typed_aggregates.rs`, `typed_calls.rs` and `typed_scalar.rs`.

The core suite passed 491 tests at `324e94518f`. For the ownership
change at `f3b49e8b0e`, 1,239 engine tests, 1,361 runtime tests,
209 CLI tests and the three targeted executor tests passed. The
manual source admission profiler was ignored. The ledger audit
found 332 Rust references and three documented CLI controls in 556
credited rows. The audit checks citations separately from execution.

Run these commands from the repository root with a Metal device.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_TARGET_DIR=target/graph-tests MECH_REQUIRE_GPU=1
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --no-fail-fast
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=2
cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --no-fail-fast -- --nocapture --test-threads=1 suspended_ticket_all_executors measured_continuations_all_executors owner_and_selector_versions_all_executors
```

### Lifetime of physical readers

[The physical storage case](https://github.com/mech-lang/mech/issues/1039)
adds two checks to the pinned-reader and rollback tests. Both originally
failed in the memory domain. At `ff478edcf8` both pass, including the
control for retaining a dedicated region.

* `MemoryDomain::register_device_allocation` used to check only the
  device owner's pin. A second registration could take the handle
  after owner drop with two reads outstanding. The same admission check
  now includes submission pins. After two submissions the first
  completion leaves one pin. Only the second permits reuse.
* `prepare_publication_with_authority` used to accept an initialized
  span even when a later plan point could overwrite its offset. A live
  read of 11 blocks the second plan point. Once that read ends, preparing
  publication directly from the reusable slot now fails. The next
  incarnation can safely hold 22. A dedicated turn allocation can still
  be retained. Its snapshot reads 41 after retirement.

The Apple M3 Metal test issues two actual eight-byte copies. It waits
for the first completion and defers reaping it until the second copy
has been submitted. Closing the producer leaves two submission pins.
Reaping the first completion leaves eight bytes in flight, one pin and
zero collectible allocations. Reaping the second frees the last pin.
Collection reclaims one allocation and both readbacks contain the
original eight bytes. The test orders observations explicitly and does
not use elapsed time as evidence of device completion.

```sh
cargo test --offline --locked -p mech-core --features full --lib --test memory_runtime --no-fail-fast -- --test-threads=2
cargo test --offline --locked -p mech-gpu --features native --lib retired_device_storage_waits_for_the_last_submitted_reader -- --ignored --nocapture
```

All 491 core and 51 memory tests passed. The explicit hardware test
passed on Metal. The device and publication gates keep their existing
callers. `git diff --numstat 14c58c723c ff478edcf8` gives +21/−1 in
production and +349/−0 in tests, including module declarations. The
three remaining typed frontend files are unaffected.

### Optional lane grouping

The [selector](../../../src/runtime/tests/support/optional_scheduling.rs)
and [writer](../../../src/runtime/tests/support/scheduled_writes.rs)
checks for [#1034](https://github.com/mech-lang/mech/issues/1034)
complete S-0836 at `30ef0aadf3`. With the same shape on every turn, a
selection of positions 1, 4 and 5 succeeds. Selecting 1, 2 and 3
overflows before reaching a zero divisor. Selecting 1, 3 and 4 hits
zero first. Each failure repeats twice without advancing the accepted
count. Selecting 4, 5 and 6 then gives `[-0.5 -0 0.8]`. The earlier
snapshot stays readable. The guarded scalar body skips the unselected
divisions.

Previously, native execution reported element 1 for the second element
of the materialized row when grouping was disabled. The graph dispatcher
now passes its starting offset to `NumericBackend::execute_at`. The native
backend includes that offset in its error. Other implementations keep
their existing `execute` method. Both schedules report element 2 for
the row and element 1 within each separate scalar operation. The grouped
row uses one binary plan with two hoisted lanes. The sequential row uses
three plans on success and stops after two on failure.

A replacement callback switches denominators between turns. On either
fault the first write has been staged but neither line reaches the sink.
Retry publishes the new row and appends exactly `start` then `done`.
The runs use source, compiled artifacts and decoded bytecode on the
interpreter, resident CPU, Cranelift and Apple M3 Metal.

At `12300904d9` the stale GPU test using the removed `Program::run`
interface was replaced by `typed_gpu_turn_commits_only_after_successful_readback`
on the production graph. Its helper `typed_turn_after_readback` keeps
the previously published 6 and the prior matrix while overflow prevents
another line reaching the terminal. A signed-zero retry succeeds.
The measured binary32 lane remains 6. Successful turns dispatch four
lanes to Metal in four kernels or two grouped kernels, with one readback
per dispatch.

### Binary64 intermediates and checked outputs

[The overflow example](https://github.com/mech-lang/mech/issues/1075)
uses one source expression in both modes. At `4920bf4e27` a live input
of −1010.583223419007 stopped the checked execution at the result of
`math/exp`. With the new source option, arithmetic inside this
expression may produce infinity. The subsequent reciprocal returns
positive zero. At zero both modes return 0.5. The source and
[scope rules](../type-system-draft16.md#explicit-ieee-intermediates)
describe where finite values are required.

The control `checked_logistic_aborts_at_exp_and_recovers` publishes 1
before attempting the overflow twice. Only the subtraction starts
before each exponential check fails. Both times the published value
stays 1, the accepted turn count stays fixed and no actions are staged.
The next zero input publishes 0.5. Under the opt-in, both the local
function and its direct expression give positive zero. Publishing the
exponential itself still fails. The tests compare binary64 bits across
source, artifact and bytecode, with optimization disabled and enabled.

The compiler used to reject `1.0 / (1.0 / 0.0)` at the inner divisor.
`Number::plan_binary` keeps the operand and result kinds of an eligible
exceptional constant and defers its value to the graph. A nonfinite
value cannot become an artifact constant. The expression now publishes
positive zero in IEEE mode. Changing the denominator to negative zero
gives negative zero. The ordinary mode still rejects both divisors.
The same controls cover a live zero, NaN from zero divided by zero,
overflow, checked narrowing and a two-element row.

At `17d3fce889` the unit checker rejected the inner division in
`a / (a / 0.0)` for `a<m_f64> := 1` even in IEEE mode. A live
zero in the same expression produced positive zero.
`ieee_quantity_reciprocals_agree_for_literals_and_live_values`
checks both zero signs through source, compiled and decoded execution.
It also checks a centimeter value and an overflowing product in meters.
Returning the inner quotient still aborts twice and preserves the last
publication. The core tests keep mixed-scale ratios, overflowing unit
conversions, remainder and other numeric representations checked.

`document_lowering::compile_document_with_nominal_origin` has no
remaining callers. Its public entry uses the existing frontend and
`compile_document`. The document, ordered and mixed lowering functions
carry that frontend's policy. `CheckedOperation::resolve` uses the same
core planner in the ordinary builder and the checked call environment.
`SemanticBuilder::emit_numeric_operation` marks only its own implicit
guards. `ieee_guards` checks all consumers, including captures and
publications. The compiler uses that decision before numbering the
outer graph, comprehension locals and control blocks. The hidden-layer
regression would fail if the guard stayed inside the comprehension
or moved past its yield.

`core/ieee-add`, `core/ieee-sub`, `core/ieee-mul` and `core/ieee-div`
bind the existing binary64 scalar and broadcast implementations.
The ordinary operations and `core/require-finite` retain their checks.
Artifact validation follows the dependency order and rejects an
unguarded output, state binding, activation initializer, constraint,
unrelated consumer or block yield. The bytecode control rewires an
output to bypass a guard while keeping the guard in the graph.
`NumericBackend::execute_ieee` makes unsupported execution explicit.
The native JIT distinguishes checked and IEEE cache entries, and the
CLI reports the executor's reason on failure. The hardware GPU path
declines the IEEE binary operations. Integer admission, unit conversion,
resource limits and stored finite checks still apply.

To run the command-line control, save the following as `activation.mec`.

```mech
+> math
logistic(value<f64>) => (activation<f64>) :=
  activation := 1.0 / (1.0 + math/exp(0.0 - value)).

~x<f64> := -1010.583223419007
logistic(x)
```

```sh
mech --no-config run --backend resident --max-live-turns 1 activation.mec
mech --no-config run --backend resident --max-live-turns 1 --float-intermediates ieee activation.mec
mech --no-config build --float-intermediates ieee --emit bytecode -o activation.mecb activation.mec
mech --no-config run --max-live-turns 1 activation.mecb
```

Repeat the source runs with `--no-opt` and with `interpreter`, `native`
and `gpu`. The first three support the IEEE expression. The GPU reports
`gpu does not support IEEE floating-point intermediates`. Passing a
mode to a bytecode run fails. Rebuild the source to change its mode.

#### Backprop against strict C

The [frozen MachSuite programs](https://github.com/mech-lang/mech/tree/a2909ed87524921c55d0f2dac15c3967e55f723a/docs/design/measurements/machsuite/programs/cases/backprop)
ran unchanged with 41, 163 and 326 training examples. The test combined
the production sources of `30ef0aadf3` and [#1020](https://github.com/mech-lang/mech/pull/1020)
at `4920bf4e27` locally. The [input and build record](draft16-backprop/provenance.json)
includes the source comparison, C options and packet digests.

* All 12 [checked executions](draft16-backprop/checked-rejections.csv)
  returned status 1 at origin 79, the finite check immediately after
  the exponential at 78. None produced a result.
* All 12 [IEEE executions](draft16-backprop/ieee-qualification.csv)
  matched strict C bit for bit. Each size ran both the original and
  decoded program at entry and across the whole call. Each warmup and
  verification result contains 5,251 binary64 words. The two passes give
  126,024 comparisons. All six original and decoded object pairs
  have matching digests across the two arithmetic policies.

Build the maintained example on that combined tree. For each size, run
these commands in its case directory with `driver` pointing to the built
example. Repeat without the option for the checked control.

```sh
cargo build --offline --locked --profile dev -p mech-gpu --features canonical-native-program,draft16-native,serde_json/float_roundtrip --example polybench_qualification
"$driver" --float-intermediates ieee main.mec typed-inputs.json 0 emit-compact=entry.o
"$driver" --float-intermediates ieee main.mec typed-inputs.json 0 emit-compact-decoded=decoded.o
```

Link each object with the matching compact runtime and the MachSuite
`entry.rs`, `whole.rs` and `packets.rs` harnesses. Compare both outputs
to the strict C worker built with `-O3 -mcpu=native -fno-fast-math -ffp-contract=off`.
These are correctness runs with no timing samples. The evidence for
[#1075](https://github.com/mech-lang/mech/issues/1075) carries no
additional Draft 16 group credit.

#### Change sizes and remaining compiler work

The following counts use `git diff --numstat <revision>^ <revision>`
with inline tests counted alongside test files.

| Revision | Production lines added / removed | Test lines added / removed | Documentation lines added / removed |
| --- | ---: | ---: | ---: |
| `12300904d9` | 9 / 6 (formatting) | 86 / 78 | 0 / 0 |
| `90afa993ca` | 1290 / 295 | 1292 / 2 | 74 / 0 |
| `30ef0aadf3` | 52 / 11 | 256 / 0 | 0 / 0 |

At `30ef0aadf3`, 1,242 engine tests, 1,378 runtime tests and
551 compiler-only checks passed. The manual runtime profiler was
ignored. On Apple M3 the focused conformance suite passed eight tests
plus three backend controls. The ledger audit checked 563 rows across
82 revisions, 347 Rust names and three documented CLI controls.
The 12 progress tests passed.

The retirement audit at `30ef0aadf3` still lists
`typed_scalar.rs`, `typed_aggregates.rs` and `typed_calls.rs`.
Its 14 references include `needs_type_environment`,
`require_artifact_syntax`, `lower_linked_types` and
`compile_checked_calls` and `compile_checked_graph`. Unifying the remaining emission paths
and qualifying the integrated stack remain open.

```sh
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --lib --no-fail-fast -- --nocapture --test-threads=1 ieee_intermediates_all_executors draft16_native::tests typed_gpu_turn_commits_only_after_successful_readback a_failed_float_turn nonfinite_host_packets live_selection_ gpu_binary_rounding selected_quotient_retains scheduled_writes_all_executors
```

### Project arithmetic defaults

At `fd017c2f9d`, loading `config := {compiler: {float-intermediates: "ieee"}}`
failed during config validation, before source planning. For
[#1075](https://github.com/mech-lang/mech/issues/1075), `cee3abb94b` adds the
two accepted strings to the config lowerer. The explicit flag wins over the
project for check, run, compute and build. The run plan carries the default
separately until the input kind is known. Compact builds take it before
discarding host settings. The hosted JIT example passes it to the compiler.
Managed Cranelift still refuses runtime configuration at build time.
`--no-config` and an explicit flag work for that host.

The regression uses `1.0 / (1.0 / 0.0)`. Checked mode fails at the inner
division. The project setting permits a finite zero in IEEE mode, including
inline input and an unoptimized run. A checked flag stops the build before
it can create a file. A successful IEEE build still runs when the project
switches to checked. An explicit bytecode override is refused. The existing
compiler and artifact instructions remain the owners of the arithmetic.

`git diff --numstat cb0d624a2a cee3abb94b` gives +78/−14 in production and
the example, +137/−0 in tests and +39/−4 in documentation. The CLI passed
161 library tests, 23 Draft 16 cases and 31 host tests. The strict config
test rejected a misspelled key, an unknown mode and non-string values.

```sh
cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test canonical_config_profile -- compiler_float_intermediates
```

### Arithmetic defaults on native and browser hosts

At `5ad8ba8306`, `browser_source_compiler` replaces the separate bundle
and server builder chains that had access only to host settings. When no
project asset exists, explicit serve paths expose only the compiler option
in the config response. A real project asset takes precedence. Project
loading and edits use the source setting on private copies. Existing
resolver revisions, bytecode and browser host authority remain intact.
The server and bundle tests passed. The WASM crate's project and edit
test passed on the host under both the browser project and compute
profiles. The hosted JIT example passed ten tests. Deployments need a
rebuilt WASM package that recognizes the field. Configured edits use
`served_project_authority`.

At `3ea167da6b`, `validate_options` no longer rejects every explicit
configuration for managed Cranelift. `validate_prepared_build_config`
accepts a compiler-only file. It shares `has_host_configuration` with the
compact backend. The managed host still rejects runtime, run and host
sections alongside that setting. Launch permissions stay separate.
Before the change, native option validation refused a compiler-only file.
The new test plans a native source artifact with it, rejects an explicit
checked override at division by zero and exercises mixed config refusals.
The CLI passed 162 library, 23 Draft 16 and 31 host tests.

For each row run `git diff --numstat BASE HEAD`.

| Base | Head | Production | Tests | Docs |
| --- | --- | ---: | ---: | ---: |
| `1c96bdafd4` | `5ad8ba8306` | +87/−13 | +141/−6 | 0 |
| `6868664b55` | `3ea167da6b` | +23/−14 | +38/−0 | +8/−5 |

```sh
cargo test --locked --offline -p mech --no-default-features --features serve,bundle_web --lib -- browser_compiler_defaults
cargo test --locked --offline -p mech-wasm --no-default-features --features browser_project --lib -- browser_compiler_defaults
cargo test --locked --offline -p mech-wasm --no-default-features --features browser_compute_canary --lib -- browser_compiler_defaults
cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print,standard_compiler --example hosted_jit
cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
```

With `x<f64> := -1010.583223419007` and
`1.0 / (1.0 + math/exp(0.0 - x))`, `mech run logistic.mec` produced
zero using the IEEE project setting. Passing `--float-intermediates checked`
stopped activation with an arithmetic error at node 2. After
`mech build --emit bytecode -o logistic.mecb logistic.mec`, switching
the project to checked still yielded zero from `mech run logistic.mecb`.

## Measurements as collection keys

One more requirement, C-0390 in §11.4.3, concerns a difference you can
observe without a debugger. A measurement can be rounded when stored in
meters. Using it as a key preserves the represented value until an explicit
store requests that rounding.

```mech
low<in_f64> := 7
middle<m_f64> := 0.1778
high<in_f64> := 7.000000000000001
keys := {(low): 1u64, (middle): 2u64, (high): 3u64}
keys{middle}
```

The result is `2u64`. The other lookups return 1 and 3. Forcing both
inch keys through a declared `m_f64` store first makes them equal. That
map must be rejected for a duplicate key. An inferred set containing
12 inches, one foot and the stored binary64 value of 0.3048 meters
has two elements. Only the first two are equal.

### Where the result changed

The CLI controls used `1438a072cf` with optimizations off and on. The
production tests use fresh runtimes for source, the compiled artifact
and decoded bytecode in each configuration.

| Case | Earlier observation | Required and observed after the change |
| --- | --- | --- |
| `keys{"hi"}` and `keys["hi"]` on a text map with an unrelated meter declaration | The checked route refused `BraceSubscript` or asked for an integer selector. Without the declaration both already returned 7. | Both forms return binary64 7. Missing keys fail at activation. A live callback selecting a missing key fails twice, preserves 7 m, and recovers. |
| Mixed set and map above | Both stopped at `incompatible collection element kinds`, including at `3d8fda7992` after repairing selection. | Three entries, also with reversed source order or direct literals. The map of just the two inch keys refuses a lookup for the meter value at activation with `InvalidInput`. |
| Known equal or incompatible keys | The mixed set control stopped at the common element check. | `12<in>` and `1<ft>` are duplicate keys. Signed zeros likewise compare equal. Time and length fail dimension checking. Equal sets use equal hashes. |
| Live map with one changing inch key and one fixed foot | Mixed keys could not be constructed. | 13 inches advances to 14. Switching to 12 fails twice at the same `core/composite-pack` node with `InvalidInput`, 14 still visible and zero staged effects. Restoring the original callback commits 15. |

### Decisions and compatibility

| Commit | Lines added and removed | What changed |
| --- | ---: | --- |
| `3d8fda7992` | +123 / −8 | A map selection uses the checked key and the existing cell address path. A brace no longer needs its own refusal and a bracket no longer forces a map key through integer indexing. |
| `bea6a92d96` | +550 / −73 | The comparison planner and collections share the representation check. A checked projection on each occurrence replaces the single common storage conversion for heterogeneous inferred keys. Duplicate detection uses the same reduced values as equality. A verifier test drops a projection before emission and requires a diagnostic at that occurrence. |

The new bound operation `core/quantity-key` runs in the resident exact
component kernel. The ordinary tuple codec, map and set operations still
handle packing, hashing and lookup. Each component uses a sign, a binary
exponent, three numerator words and an odd denominator. The explicit
exponent preserves subnormals. A map with a single declared storage unit
keeps its native keys. An alternate-unit lookup can hit only when its
represented value exactly equals the candidate.

The artifact version is unchanged. Consumers of a mixed-key graph need
the new operation. The inferred key carries a semantic dimension and
representation. Raw snapshots expose the component tuples. The mixed key
has no single source unit, and the wider catalog surface for returning
keys as source quantities remains unqualified. Across the consolidation
since `7e6bf7f6fa`, the original typed frontend files have +2,695 / −3,354
lines. Three files remain with 4,095 lines total, up 49 in these changes.
Selection still needs the checked aggregate traversal. This work does
not complete convergence of the ordinary and linked document paths.

### Checks for measurements as keys

At `bea6a92d96` the runtime passed 1,347 tests. Only the manual
source admission profiler was ignored. The core passed 488 tests and
the compiler-only and full engine configurations passed 549 and 1,238
respectively. The core also checked without the standard library.
`map_keys_all_executors` passed on the interpreter, resident CPU,
Cranelift JIT and Apple M3 Metal with both optimization settings and all
three load routes. The exact key projection, hashing and packing run on
the host for all four. This test makes no device performance claim.
The direct numeric controls in `host_scaling_at_binary64_limits` check
source bits as well as comparisons and explicit conversion.

Run the following from the repository root. Remove `--offline` if the
local Cargo cache needs dependencies. The runtime command includes the
three new `quantity_keys` tests. The focused host command requires a
hardware GPU.

```sh
export CARGO_TARGET_DIR="$PWD/target/graph-tests" CARGO_INCREMENTAL=0
export CARGO_BUILD_JOBS=4 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --no-fail-fast
cargo test --offline --locked -p mech-engine --no-default-features --features full_compiler --lib --test memory_runtime --test canonical_source_semantics --no-fail-fast
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=2
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 map_keys_all_executors
python3 -B scripts/draft16_progress.py --check --audit-references --by-outcome --since 1438a072cf
python3 -B -m unittest discover -s scripts/tests -p 'test_draft16_progress.py'
```

The percentage counts requirements. The new `--by-outcome` view counts
each complete group once per observed stage. It includes setup and child
rows, and excludes incomplete groups. For instance, C-0390 appears in
the publication, compile rejection and abort rows. Each of those rows
increases by one while the score increases by just one group. The
citation audit checked 544 rows from 76 revisions, 318 Rust function
names and two documented CLI controls. The 12 counter tests passed.
The audit checks names and revisions. Only the suites execute Mech.

### An open arithmetic requirement

In S-0509 a fixed integer power must raise the unit, scale and magnitude
together. On `1438a072cf` both optimization settings agreed on each of
these CLI cases. Use `mech --no-config run`, then repeat with `--no-opt`.

```mech
d<m> := 10
x := d ^ 2
x
```

Replacing the power by `d * d` returned 100. The power stopped at graph
construction with `missing checked arithmetic plan for ^`. A row of two
centimeter values raised to the same power stopped with `missing matrix
lane plan`. The ordinary expression `2 ^ 3` returned 8. The same expression
after an unrelated meter declaration hit the scalar refusal. By contrast,
a time-valued exponent and a live exponent on a length were rejected
during checking. At that checkpoint the checker returned a value for the fixed
power without recording the operand decision the graph needed.
[Power checks and compatibility](#powers-of-measured-values) records the
subsequent repair for S-0509 in [#1043](https://github.com/mech-lang/mech/issues/1043).

On the [previous CI run](https://github.com/mech-lang/mech/actions/runs/52546067200/job/162578142899),
the same-binary job recorded 63 passes, ten failures and two ignored
tests. The [base job](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607946)
had 62 passes, ten failures and two ignored. All ten failing names and
first diagnostics matched after normalizing line numbers and paths.
This comparison covers those jobs only. For the Rust files touched in
this change, `rustfmt --edition 2024 --config skip_children=true --check`
reported differences in `operation_contract/maintained.rs`,
`resident/general/mod.rs` and `numeric/linkage_factories.rs`.
I compared the sequences of lines rustfmt would add and remove with the
same invocation at `1438a072cf`. They were identical for all three files.
All other Rust files touched here passed. The full formatting gate is open.

## Dependent intervals across calls and turns

One requirement in [the ledger](draft16-platform.csv), S-0324, covers all
of §4.3. An index can pass through a helper that knows only the width of
its own row. The receiving function can use that index without requiring
a second annotation or access to the caller's source.

```mech
get(x<[f64]:1,*n>, i<u64:1..=n>) => <f64> := x[i].
pick(row<[f64]:1,*m>, j<u64:1..=m>) => <f64> := get(i: j, x: row).
a := pick([1 2 3], 2u64)
b := pick([4 5 6 7], 3u64)
[a b]
```

The caller can use different names and a different argument order.
In the [production tests](../../../src/runtime/tests/support/interval_arguments.rs)
the functions run locally and across a library and a client. Passing
an index checked against a different row fails even if both widths have
the same name in their respective modules.

### First observed differences

The starting checkout was `311285ab41` on `codex/type-system-draft16`.
The native parent was `2c084ec712` and `integration/v0.4` was `b195551e26`.
The table distinguishes the first observations from additional failures
found while changing the compiler.

| Program or test | First observation | Result through `47fbdcdd82` |
| --- | --- | --- |
| Direct `get` and the helper above | Direct lookup gave 2. The helper stopped during checking at argument 2 of `get`, with `found <u64:1..=m>`. | The two calls give [2, 6], including the imported helper. |
| `take(width, i)` with `i<u64:1..=width>` | Renaming the actual witness to `w` caused a type error. Reusing the name `width` but passing another variable as the limit incorrectly passed checking of an unused helper. | The valid call publishes 2. The different input fails at argument 2 before emission. |
| Return `v` as `u64:1..=n` | The first parameter repair still rejected `found <u64>` at the result. | Width 3 admits 2 and rejects constant 4. A live limit falling below 3 aborts twice. Resetting the limit restores the selected result. |
| `~v<u64:1..=w> := 3` | Compilation required fixed endpoints. A name in the lower position also triggered `unsupported-interval-endpoint`. | Both positions and a computed upper bound use the checked receiver. Invalid seeds fail at activation. The slot can be updated to a valid successor in the same turn. |
| Migrate 3 to an instance whose new limit is 2 | An intermediate build accepted the pair (2, 3) when refreshing a migrated projection. | Refresh rejects the candidate. A compatible limit of 3 accepts it. The original program still reaches 4. |
| Use `get(row, index(row, i))`, an alias of its result, or `i <= row_length` | After the initial parameter fix the checker still reported an unproved interval. Folding initially lost the resolved length operation. | The result and a copy reach the same call. Both comparison orders work. A guard on another row or on the other arm gives no proof. |
| Change a value after measuring the row | A first implementation of return evidence invalidated the returned index even on changing the original integer input. | Incrementing that input still selects 20 then 30. Replacing the measured row revokes the stale proof. |
| Change a retained index's limit, then pass the index | Checking refused the call even on a change from 3 to 2 with index 2. | That call succeeds. Going from 2 to 1 fails before the call even when a second update would restore the limit. Both failed attempts keep zero and a valid retry publishes 2. |
| Replaceable callee with a literal actual | A subtraction in a different target gave a static underflow. A first repair still failed on `fractional-integer-store`. | The safe target runs. Only selecting the failing target causes subtraction, division, overflow, a fractional store or an out-of-range store to abort. The original target works again. |

### Which operations can publish

For a measured row [10, 20, 30], an explicit checked binding permits
the same lookup to run twice and publish 40 and 60 after multiplication by
two. Attempting index 4 twice keeps 60. Switching the step function to
restart at 1 publishes 20. The invalid turns perform no multiplication.

[State tests](../../../src/runtime/tests/support/retained_intervals.rs)
cover a narrower upper bound, a raised lower bound, direct and compound
stores, a read before repair and a successful simultaneous replacement.
An invalid store fails at its occurrence even if the next instruction
would overwrite it. A change to the witness alone makes a check due
at the first protected read or at publication. A new valid value can
replace the old one without reading it. The [writer control](../../../src/runtime/tests/support/writer_parity.rs)
counts zero staged sends if the read fails first, one if a send precedes
it, and one if only publication discovers the failure. Both failed attempts
keep the committed pair (3, 3) and the single prior delivery. A successful
retry adds one delivery.

### Ownership of the decisions

| Commit | Production added / removed | Tests added / removed | Earlier decision and surviving owner |
| --- | ---: | ---: | --- |
| `baa7b7f2cc` | 381 / 115 | 255 / 0 | Replaced comparisons of bound names at calls with `CheckedInterval` and formal input positions. Removed the separate `SemanticBuilder::require_receiver` comparison loop. `require_extents` emits the checked obligations for stores and returns. |
| `267b1d3d6c` | 18 / 3 | 26 / 0 | Replaced a delimiter test with traversal of the retained scalar constraint for either endpoint. |
| `c4930cd653` | 27 / 1 | 100 / 0 | `SemanticBuilder` keeps selected call inputs out of unconditional constant evaluation. Arithmetic and conversion helpers consult the same evidence. |
| `60e62a3ac8` | 158 / 31 | 287 / 33 | Removed the fixed-endpoint refusal. The graph uses the receiver on an update, an ordered read and publication. Migration uses the existing integrity constraint on the same predicate. |
| `47fbdcdd82` | 400 / 55 | 224 / 0 | Removed the independent retained-interval map in `Bindings`. Handler checking and emission consume the declaration's checked plan. `Module::instance` gives closed evaluation and specialization the same resolved sites. Length evidence uses the selected operation and axis. |

The five commits changed 26 files (+1,835/−197) before documentation.
Test counts include the verifier's in-module negative tests. The three
remaining `typed_*.rs` files total 4,046 lines (+2,646/−3,354 relative
to `7e6bf7f6fa`). The verifier rejects a missing retained predicate at
the declaration before building any graph. This change uses existing graph
operations and bytecode. Rebuild older artifacts for the new checks.
The ordinary and checked document environments, traversal of specialized
bodies and control emission still require consolidation. A successful
interval test does not establish general evidence reuse after suspension.
See [#865](https://github.com/mech-lang/mech/issues/865),
[#1034](https://github.com/mech-lang/mech/issues/1034) and
[#1043](https://github.com/mech-lang/mech/issues/1043).

### What the test runs establish

At `47fbdcdd82` the 19 focused runtime tests passed. The runtime suite
had 905 unit tests, 52 constant binding tests, 318 graph tests and 69
source acceptance tests pass. The manual source profiler was ignored.
The graph run includes EKF and N-body. An earlier intermediate run
had one failure in `a_proven_result_can_fill_the_next_parameter` after
we added a case that changes the original input. The repaired run passed
all 318 graph tests.

All four selected `draft16_conformance` tests passed with a required
hardware adapter, 315 filtered. For the checked index and multiplication,
the trace contained six successful steps per executor across the three
routes and two optimization settings. Each step executed one host lane
on the interpreter, one dispatched lane on resident CPU and Cranelift JIT,
and one dispatch with one readback on Apple M3 Metal. The interval checks
remain on the host. The test asserts zero host and dispatched arithmetic
lanes on both failures. The dispatch assertion concerns this designated
operation only. The run does not qualify standalone physics executables
or a synchronous full-trace Metal replay.

The ledger gained one group. The reference audit found 314 Rust function
names and two documented CLI controls across 540 credited rows at 75
revisions. Eleven progress-tool tests passed. This audit checks references
and the scoring rules. It does not re-execute historical cases.

| Scope | Result |
| --- | --- |
| Selected syntax suites | 622 passed |
| Core | 488 passed. Separate `no_std` check passed. |
| Engine, compiler-only | 548 passed |
| Engine, full | 1,237 passed |
| Runtime | 1,344 passed. One manual phase profiler ignored. |
| CLI and host | 209 passed |
| Native and artifact controls | 21 passed. One explicitly ignored standalone linked-iteration build. |
| Cross-executor interval and integer selection | 4 passed |
| GPS/IMU host | 229 passed in the isolated rerun |

The first GPS/IMU run, during concurrent builds before the final interval
controls, passed 227 tests and missed the host deadline once. With
optimization off, the interpreter took 1,185 ms at `gps-peak` against
the 1,000 ms limit. The host rejected publication. After the other builds finished, I ran the freshly built test binary from
`hosts/gpu` with `MECH_REQUIRE_GPU=1`, `--test-threads=1` and `--nocapture`.
The full 229-test suite passed in 185.68 seconds. The test program reported
Apple M3 Metal. This run and the earlier failure used different revisions,
so the retry cannot isolate the cause of the timing difference.
No runtime limit changed. These checks measure conformance. They do
not establish a latency bound.

The [previous CI run](https://github.com/mech-lang/mech/actions/runs/52533992255)
on `311285ab41` passed 24 jobs and failed six. The [same-binary job](https://github.com/mech-lang/mech/actions/runs/52533992255/job/162534553790)
had 63 passes, ten failures and two ignored. All ten names and first
diagnostics matched the [base](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607946)
after normalizing compiler positions, temporary paths and SHAs. Both
count assertions failed with the same operands, (9, 1) against (2, 1)
and (11, 2) against (10, 2). The other failures were one missing launcher
match, three argument mismatches, two invalid range endpoints and two
local-kind mismatches.

The [public CLI selection](https://github.com/mech-lang/mech/actions/runs/52533992255/job/162534553782),
[native codegen policy](https://github.com/mech-lang/mech/actions/runs/52533992255/job/162534406097),
[hosted checkout timeout](https://github.com/mech-lang/mech/actions/runs/52533992255/job/162534553818),
[Windows checkout path](https://github.com/mech-lang/mech/actions/runs/52533992255/job/162534553566)
and [formatting check](https://github.com/mech-lang/mech/actions/runs/52533992255/job/162534553457)
remain separate. Rustfmt on the 26 changed Rust files now reports only
`frontend.rs`. Its proposed additions and removals match the ones on
`311285ab41` line for line. The two earlier formatting differences in
`function_argument_shape.rs` and `measurements.rs` are gone. The CI
observations above apply to the previous head.

### Initial comparison and collection key controls

The [later key checks](#measurements-as-collection-keys) address these failures.

For C-0390 I ran ten CLI cases on `47fbdcdd82` with and without
`--no-opt`, then repeated with `tag<m> := 4` before the declarations.
Use `mech --no-config run` with the following module. Parentheses
around the keys distinguish a map from a record with named fields.

```mech
low<in_f64> := 7
middle<m_f64> := 0.1778
high<in_f64> := 7.000000000000001
keys := {(low): 1, (middle): 2, (high): 3}
keys
```

The control with both inch keys without `(middle): 2` produces two entries
with distinct values, 1 and 3. The mixed literal above, its equivalent
with explicit unit suffixes and the corresponding set each fail at
compilation with `incompatible collection element kinds`. Declaring
`keys<{m_f64: u64}>` on the two-entry control makes both keys round to
the same value and reports a duplicate. Twelve inches and one foot
produce a duplicate directly. Opposite signed zeros give one set member
and a duplicate map key. Looking up `keys{middle}` in the two-entry
control stops at `unsupported Platform node BraceSubscript`.

Those failures leave heterogeneous grouping and lookup open. The scalar
ordering control in `check_host_scaling` still passes. See
[#1043](https://github.com/mech-lang/mech/issues/1043) and
[#1034](https://github.com/mech-lang/mech/issues/1034).

### Running the interval controls

The graph tests create a fresh runtime for source, an in-memory artifact
and encoded then decoded bytecode. They repeat with optimizations off and
on. Compile refusals stop before artifact production. The migration test
uses the runtime's source and decoded replacement paths. Verifier tests
modify the checked record before graph construction.

```sh
export CARGO_TARGET_DIR="$PWD/target/graph-tests" CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=4
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --test draft16_graph --no-fail-fast -- --nocapture --test-threads=2 interval_arguments retained_intervals selected_arguments live_interval_checks_keep_the_staged_prefix_private
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --no-fail-fast
cargo test --offline --locked -p mech-engine --no-default-features --features full_compiler --lib --test memory_runtime --test canonical_source_semantics --no-fail-fast
cargo test --offline --locked --target-dir target/graph-tests -p mech-syntax --features compiler,serde --lib --test canonical_recursive_core_schema --test canonical_draft16 --test grammar_correction_ledger --test canonical_application_streaming --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=2
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_iteration --test canonical_artifact_f64 --test native_artifact_f64_lowering --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 dependent_intervals_all_executors retained_interval_checks_all_executors selected_argument_checks_all_executors successful_integer_domains_all_executors
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
MECH_REQUIRE_GPU=1 cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
python3 -B scripts/draft16_progress.py --check --audit-references --since 311285ab41
python3 -B scripts/draft16_progress.py --case S-0324 --case S-0836
```

## Checked intervals and measurement contracts

The tests below use fresh runtimes for source, an in-memory artifact and
decoded bytecode with optimization disabled and enabled. A client can
check an interface without the body. A successful runtime observation
uses the public loader and the existing resident graph.

### What changes for a caller

```mech
get(xs<[f64]:1,*n>, i<u64:1..=n>) => <f64> := xs[i].
probe(i<u64:1..=10>) => <f64>
  ├ * if i <= 3 => get([10 20 30], i)
  └ * => 0.
~i<u64:1..=10> := 2
~> tick { i += 1u64 }
out := probe(i)
out
```

At `42729ce99b` the checker reported `argument 2 of get: unproved scaling
or refinement` at the guarded call. At `d8c4826bbd` the program publishes
20, 30, 0 and 0. The same four results follow with `3 >= i`, `i < 4` or
`4 > i`. A weaker guard, an index in the fallback arm or a row of width two
still fails checking. The true arm has evidence about this index and this
upper bound only.

At `d0e2c1cf90` both a closed width and a live width failed at compilation
with `expected <u64:1..=w>, found <*>`. The CPU harness failed both probes.
The GPS/IMU suite sharing them passed its other 209 tests. The following
outcomes were observed after `f7ffbc6f71`.

| Case | Phase and result |
| --- | --- |
| `w<u64> := 3` followed by `x<u64:1..=w> := 2` | Publishes 2 with the same semantic key as an explicit 3 bound. A known 4 or a missing witness fails compilation. Adding a meter binding has no effect. |
| `j<u64:1..=w> := i` followed by `get([10 20 30], j)` for fixed w = 3 | Publishes 10, 20 and 30. Both attempts at 4 fail the store and retain 30. |
| Candidate stays 3 while w changes | Open, closed, lower, upper and signed cases reach 3. Two invalid turns fail a lexical check, stage zero sends and preserve both 3s. Selecting the identity step commits the next turn. |
| Remove the source from a checked interval | Verification identifies the receiving source range before graph construction. |

At that checkpoint S-0324 stayed partial. The
[subsequent interval changes](#dependent-intervals-across-calls-and-turns)
cover symbolic forwarding, mutable slots and revalidation of live limits.

### Explicit measurement library

The [examples](../../../examples/draft16/) are importable Platform source.
The logarithm examples require a catalog containing `math/log10`. These
tests use the full distribution. The unit system has no implicit origin
shift, logarithmic conversion or exchange rate.

| Module | Observed contract |
| --- | --- |
| [Temperature](../../../examples/draft16/temperature.mec) | 32 °F becomes 0 °C. The difference between the converted 212 °F and 32 °F points and a 180 °F difference both give exactly 100 K. One Fahrenheit step is 5/9 K. Adding points fails at compile time. |
| [Angles](../../../examples/draft16/angles.mec) and [phase](../../../examples/draft16/phases.mec) | Integer wrap stays exact. 90 degrees gives π/2 radians. The negative real axis uses π. The principal square root of 3 + 4i is 2 + i within the tested tolerance. A zero root is valid and phase at zero fails. |
| [Levels](../../../examples/draft16/levels.mec) | 1 mW gives 0 dBm and 10 V RMS gives 20 dBV. Combining 1 and 9 mW on the linear scale gives 10 dBm. The references and conversion assumptions are explicit. |
| [Transforms](../../../examples/draft16/transforms.mec) | The inputs supply the frame origin and the quote. The world coordinate moves from 5 to 7 m and the exact amount changes from 9/4 to 3/2. |

A locally known invalid input fails at compile time. With the producer
body hidden during client checking, the selected assertion can fail at
activation. Before `dd7b5fcf19` a failure of `phase(0i)` appeared as
`ActivationKernel { node: NodeId(0) }`. Now the diagnostic preserves the
failing lexical assertion. The tests cover five invalid preconditions.
On two later failures the previous phase or amplitude and the input 1
remain visible. No action is staged. A valid retry changes π/2 to −π/2
or 0 to 20 dBV.

### Changed responsibilities and remaining decisions

| Revision | Production lines added / removed | Test lines added / removed | Change |
| --- | ---: | ---: | --- |
| `d8c4826bbd` | 128 / 54 | 189 / 0 | Removed the separate scale proof in the engine. The checked comparison supplies evidence scoped to an arm. The core conversion planner checks representation, scale and bounds. |
| `dd7b5fcf19` | 12 / 0 | 0 / 0 | Pass the existing control block and local assertion identity to the activation error. Covered by the following commit. |
| `d0e2c1cf90` | 150 / 0 | 364 / 0 | Five source modules use existing nominal operations, function calls and assertions. No new execution mechanism. |
| `f7ffbc6f71` | 176 / 24 | 112 / 2 | The same witness resolver serves axes and endpoints. The constant collector and scalar builder now test the whole receiver plan. The existing ordered block emits the checked comparisons before publication. |
| `c6d8a4263b` | 0 / 0 | 7 / 0 | Test a point difference and a linear difference independently. |
| `e0da6f3cc3` | 0 / 0 | 67 / 0 | Check a fixed version 16 type-only fixture without using the current encoder to generate it. |

`698efb6655` changed three references (+80/−19). The seven commits from
`42729ce99b` to `e0da6f3cc3` together changed 29 files (+1,285/−99).
The three remaining `typed_*.rs` files total 3,903 lines (+2,502/−3,353
since `7e6bf7f6fa`). General document inference, specialization traversal
and handler emission still need consolidation. The executable graph,
bytecode and public interface formats are unchanged.

### Reading and checking a separately compiled client

The fixture in `older_type_exports_preserve_silence_and_unknown_use_independently`
uses the type-only layout from `1f698ecff8`. A current client sees exactly
the same kinds from the fixture and from current source. Its own re-encoded
summary preserves an unknown count and the string send requirement for an
open writer. The silent callback retains zero and no send requirement.
An older callable export missing the required protocol evidence must still
be rebuilt. The independently linked relay exercises delivery separately.

The documentation check in C-0678 covers [receiving conversions](../type-system-v1.md#draft-16-receiving-boundaries),
[roadmap](../ROADMAP.mec), [effects and escape](../computation-effects-regions.mec),
[interval migration](../grammar-audit/fixed-integer-intervals.md),
[capabilities](../../reference/contexts/capabilities.mec),
[Platform syntax](../specification.mec) and [kinds](../../reference/kind.mec).
That single group measures alignment of the references. The run and
refusal obligations remain in their respective sections.

### Decimal inputs in real calculations

In `dc0d1a8071` the tests observe two products alongside the existing state
updates in the array N-body and EKF programs. On the first step a call
changes the timestep from 0.01 to 0.1. The particle test drives the existing
[kernel](../../../hosts/gpu/fixtures/particle-kernel.mec) with unit drag and
zero attraction, so the two displacements isolate the timestep. Its next
drift doubles both results exactly.

| Expression | Required binary64 word | What the last bit tests |
| --- | --- | --- |
| `0.01` | `0x3f847ae147ae147b` | The hundredth rounds before the multiplication. |
| `0.01 * 35.0` | `0x3fd6666666666667` | Multiplying the exact decimal first would give the lower neighbor. |
| `0.1` | `0x3fb999999999999a` | The tenth crosses the call boundary with the same bits. |
| `0.1 * 3.0` | `0x3fd3333333333334` | Rounding once after the exact product would also give the lower neighbor. |

The CLI printed `[0.01 0.35000000000000003 0.03]` at activation for all
three controls before and after adding the assertions. The CPU probes passed on their
first execution. C-0267 records new verification of existing behavior.
These tests added 107 lines in three files. The eight changes through
`dc0d1a8071` total +1,392/−99 in 31 files.

### Verification for the interval and measurement changes

The three hardware-required conformance tests used the interpreter,
resident CPU, Cranelift JIT and Apple M3 Metal. The graphs checked the
intervals on the host. On the decoded amplitude retry the interpreter
performed four arithmetic lanes on the host. The other three executors
ran three multiplications and a division each. Metal read back four results.

The decimal probes include two extra products in the EKF and N-body
graphs. The counts below cover one live step on each route, with no
activation work. Resident CPU and JIT dispatch counts match the Metal counts.
Metal performed one readback per dispatch. The interpreter handled the
same lanes on the host and reported zero kernel dispatches.

| Decimal test | Arithmetic lanes | Dispatches off | Dispatches on |
| --- | ---: | ---: | ---: |
| N-body | 1,142 | 1,142 | 32 |
| EKF | 287 | 287 | 287 |
| Particles | 10 | 10 | 5 |

The values agreed across all three loaders and both optimization modes.
These checks establish arithmetic conformance for the selected steps.
They do not qualify synchronous 4,096-frame Metal execution, standalone
physics AOT or device residency.

| Local suite | Outcome |
| --- | --- |
| Syntax | 621 passed |
| Core | 488 passed. The separate `no_std` check passed. |
| Compiler-only engine | 546 passed |
| Full engine | 1,234 passed before the type-only fixture. All seven selected interface tests then passed with the fixture. |
| Runtime | 1,324 passed. One manual profiler was ignored. Both decimal probes also passed with explicit dispatch assertions in the GPU test binary. |
| GPS/IMU | 211 passed after the two interval failures |
| CLI and host | 209 passed |
| Artifact arithmetic and iteration | 21 passed. One standalone linked iteration test was ignored. |
| Progress tools | 11 passed. The separate citation audit found 290 Rust function names and two CLI controls in 528 credited rows across 71 revisions. |

The [preceding CI run](https://github.com/mech-lang/mech/actions/runs/52526805350)
passed 24 jobs and failed six. All ten failures in its [same-binary job](https://github.com/mech-lang/mech/actions/runs/52526805350/job/162509984442)
matched the [base job](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607946)
on both test name and first diagnostic after normalizing compiler locations,
temporary paths and commit IDs. The Windows and hosted checkout failures,
native codegen policy, public CLI selection and formatting checks have
separate causes to investigate. These observations concern the previous
head only.

Run the suites separately with the pinned toolchain. Rebuild the locked
cache first if needed.

```sh
export CARGO_TARGET_DIR="$PWD/target/graph-tests" CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --offline --locked --target-dir target/graph-tests -p mech-syntax --features compiler,serde --lib --test canonical_recursive_core_schema --test canonical_draft16 --test grammar_correction_ledger --test canonical_application_streaming --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --no-fail-fast
cargo test --offline --locked -p mech-engine --no-default-features --features full_compiler --lib --test memory_runtime --test canonical_source_semantics --no-fail-fast
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --test canonical_source_semantics -- --nocapture kind_interfaces
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=2
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
MECH_REQUIRE_GPU=1 cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_iteration --test canonical_artifact_f64 --test native_artifact_f64_lowering --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 successful_integer_domains_all_executors explicit_measurements_all_executors
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 decimal_steps_all_executors
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 typed_physics::decimals
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
python3 -B scripts/draft16_progress.py --check --audit-references --since 42729ce99b
python3 -B -m unittest discover -s scripts/tests -p 'test_draft16_progress.py'
```

## Ordered calls and optional inputs

At `58d33534b0`, a unary stage could repeat a pure callback. The native
grammar stopped after the callee in a stage with explicit actuals. Four
production programs stopped at document indexing with
`syntax/unexpected-document-source`. A silent function can be unary.
A writer needs an explicit context. It cannot capture a provider.

The syntax proposed here for review is `seed |3> step(@out, _)`. One
`_` marks the carried argument. A named argument can also hold that
marker. The seed runs once before the first call. Other arguments run
once per invocation in written order. The result becomes the next
carrier. The unary shorthand and pure elementwise counts still work.

```mech
<logger> := <@{:write(line<string>)}>
<writer> := <(logger, string) => string>
<limited> := <writes-at-most(writer, 1)>
run(f<limited>, @dest<logger>, s<string>) => <string> :=
  s |3> f(@dest, _).
```

A writer selected for `f` can deliver three lines. A replacement
requiring two writes per invocation fails before the first call. The
[call tests](../../../src/runtime/tests/support/write_evidence.rs)
exercise the direct, imported and replaceable forms. The
[capacity tests](../../../src/runtime/src/runtime/program/tests/writer_capacity.rs)
use explicit live limits to distinguish the maximum from a site count.

| Boundary | What the tests observed |
| --- | --- |
| Checked call, S-0664 and C-0583 | A one-write step repeated three times fits a bound of three. A two-write step costs six. An open contract repeated three times remains unknown. Overflow in the product stays unknown. Zero calls contribute zero even for an unknown step. The diagnostic for two allowed writes names the loop. |
| Argument and ownership order | A seed send precedes the argument send and body send, including when the carrier is last. Three repetitions deliver seven ordered lines. Reusing a separate consumed ticket fails checking. A zero count runs only the seed. |
| Capacity | During migration, six possible send sites requested six records. At `1becac53b0` three records and 256 KiB admit either sender. Two records or 96 KiB fail admission. Two independent slots used twice each require four records. An intervening selector edit also requires four. All physical sites retain their identities. |
| First failure | Starting at 10 m, the second division by two has no whole-number store. Two attempts each stage two actions, deliver none and retain 10 m. Selecting the increment function instead commits 13 m and delivers three step lines followed by the final line. |
| Explicit cleanup, S-0654 | At `3f4eec88aa` a guarded record failed construction with `source-semantics/unsupported-control-capture`. At `567eed0cea` a consuming close and work send require two writes. A one-write promise fails at close. Failure after both sends preserves lease 10. A retry commits 11 and delivers work then release once. This exercises explicit program cleanup. Cancelling a host reservation has its own protocol. |
| Live call conversion, C-0380 and C-0477 | At `3f4eec88aa` positive and negative overflow prevent entry after an affine argument and preserve the owner for retry. With an addition in the body as the entry counter, 100, 101, 101 and 200 cm yield 1, 0, 0 and 1 entries and expose 1, 1, 1 and 2 m respectively. |
| Optional fields and inputs, S-0052 | At `567eed0cea` an inline optional callback input failed parsing with `syntax/unexpected-delimited-content`. Using an alias succeeded. After the grammar repair, `⇒` was still rejected in a linked signature. At `13b2c8a672` the optional tuple member and both arrow spellings preserve absence and present 9. Direct and aliased records agree. |

### Compiler changes and limits

* `9c998718e6` and `cbf369cfbb` align the grammar audit with retained
  dot literals and #1028. The missing dot alternative reproduced on
  both `2c084ec712` and `58d33534b0`. The identifier correction record
  now distinguishes a projection from a plain name.
* `53e6bbd033` and `714a93f46d` extend the canonical application
  production, streaming tests and checked calls. A repeated step
  uses the normal argument layout, substitutions, call effects and
  transfers. This removes the unary-only path in scalar lowering.
  Pure loops keep the existing iteration block. Ordered literal
  counts expand into graph sites within the remaining specialization
  budget. Ordered elementwise counts are refused. There is no claim
  of general looping over effects with a live trip count.
* `1becac53b0` connects immutable selector snapshots to the existing
  exclusivity analysis. Distinct edits cannot share a reservation.
  `567eed0cea` builds inactive products from the actual storage schema,
  including signed lower bounds and optional fields.
* `13b2c8a672` retains the suffix on each tuple member and argument.
  Function parameters and results now use the same option construction
  as annotations. Unicode arrow recognition is local to the type
  boundary. It preserves literal path text.

Across the eight code and test commits from `58d33534b0` to
`13b2c8a672`, 39 files gained 1,368 lines and lost 201. The
`typed_*.rs` contribution was +18/−43, all in `typed_scalar.rs`.
The three remaining files total 3,903 lines (+2,501/−3,352 relative
to `7e6bf7f6fa`). The retained syntax has new member nodes. Existing
bytecode and interface formats are unchanged. Independent decisions
still remain in ordinary operator selection, checked graph traversal
and the event and activation builders.

### Verification at `13b2c8a672`

The selected syntax suites passed 621 tests, including every UTF-8 cut
of the new application examples. Core passed 487. The engine passed 1,233
in the resident profile and 544 in a separate compiler-only invocation.
The runtime passed 904 unit, 52 constant binding, 285 graph and 69 source
acceptance cases. One manual source timing profiler was ignored. The
reference audit located 503 credited rows across 65 revisions, 276 Rust
function names and two CLI controls. All 11 progress tests passed.

The five selected conformance tests passed with the GPU required. For
each executor the ordered arithmetic control ran six times, covering
source, compiled artifact and bytecode with optimizations off and on.

| Executor | Additions per run | Dispatched kernels | Host fallback lanes | Device readbacks |
| --- | ---: | ---: | ---: | ---: |
| Interpreter | 3 | 0 | 3 | 0 |
| Resident CPU | 3 | 3 | 0 | 0 |
| Cranelift JIT | 3 | 3 | 0 | 0 |
| Apple M3 Metal | 3 | 3 | 0 | 3 |

These counts describe the three additions. The coordinator checked grants,
staged messages and published results on the host. The native f64 and
iteration controls passed 21 tests. A separate linked clean-source
qualification was marked ignored. Those controls do not qualify standalone
AOT for the new stage syntax.

```sh
cargo test --offline --locked --target-dir target/graph-tests -p mech-syntax --features compiler,serde --lib --test canonical_recursive_core_schema --test canonical_draft16 --test grammar_correction_ledger --test canonical_application_streaming --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --no-fail-fast
cargo test --offline --locked -p mech-engine --no-default-features --features full_compiler --lib --test memory_runtime --test canonical_source_semantics --no-fail-fast
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=2
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 counted_provider_stages_all_executors callback_contracts_survive_all_loaders checked_call_boundaries successful_integer_domains_all_executors owner_and_selector_versions_all_executors
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_iteration --test canonical_artifact_f64 --test native_artifact_f64_lowering --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1
python3 -B scripts/draft16_progress.py --check --audit-references --since 58d33534b0
python3 -B -m unittest discover -s scripts/tests -p 'test_draft16_progress.py'
```

## Integer ranges and live failures

Two groups have new evidence from `f19212e37e`.
[S-0348 and C-0288](https://github.com/mech-lang/mech/issues/1043)
cover integer bounds and the results that fit the representation.
For example, adding 10 to a live byte whose value is 245 publishes 255.
The next input, 246, is a valid byte. Its sum cannot fit. A reader
continues to see 245 and 255 after each of two attempts. Switching to
an update that holds the input lets the next turn commit.

The [range tests](../../../src/runtime/tests/support/promotion_parity.rs)
compare inferred output keys with independently declared intervals, then
check signedness and values. Each successful or live case uses fresh
source, compiled and decoded runs, with optimizations off and on, both
alone and after declaring a quantity in meters.

| Probe | Observed during reproduction | Observed at `f19212e37e` |
| --- | --- | --- |
| §11.4 addition, subtraction and product | At `ec640800fd` the four cases passed before the negation probe. | Values 8, 201, 1 and −15 have the inclusive ranges [2, 8], [201, 255], [0, 1] and [−15, 12]. |
| `x<i8:-3..=2> := 2` followed by `out := -x` | Compilation rejected the integer with `source-semantics/non-negatable-kind`. After fixing the compiler alone, activation refused the refined output of `math/neg` with `UnsupportedLayout`. | Publishes −2 with the range [−2, 3]. Quotient and remainder controls publish −4 in [−9, 9] and −2 in [−2, 2]. |
| Live left operand | The unsigned overflow and underflow controls already aborted at `ec640800fd`. | Underflow preserves the operand 4 and result 0. A signed minimum input aborts negation, division by −1 and remainder by −1. Even for remainder, where the old result is zero, the retained operand must stay −127. Each failed attempt stages zero actions, then a valid retry commits. |
| No valid divisor | Checked separately at compilation. | An all-zero divisor gives a zero-divisor diagnostic. A signed minimum with a divisor in [−1, 0] gives division overflow. Both `/` and `%` are covered. |

The ordinary builder delegates integer negation to the core planner.
The linked builder uses the recorded unary decision. Both preserve the
physical base edge and expose the proven interval on the result. Unary
and binary emission share the code that records exact values and applies
a refined result. Resident binding only accepts the exact scalar base of
that refinement. The kernel test rejects a different sign, width or matrix
layout, and verifies both an out-of-range output and arithmetic overflow.

Commit `f19212e37e` changed eight files (+404/−63 including tests).
The three remaining `typed_*.rs` files changed by +5/−3 to 3,928 lines.
Commit `924d729ca6` reordered the test module declarations (+2/−2).
The wire format is unchanged. The document and linked frontends still
obtain operand evidence separately. The broader interval endpoint
checks under S-0324 remain open.

The full engine invocation passed 1,232 tests, including the resident
binding regression. The runtime passed 903 unit, 52 constant binding,
272 graph and 69 source acceptance tests. One manual profiler was
ignored. The ledger audit traced 490 credited records across 61 revisions
to 258 Rust function names and two CLI controls. All 11 progress tests
passed. This audit checks the references. A fresh run of the entire
release matrix remains necessary.

```sh
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --test draft16_graph -- --nocapture --test-threads=2 promotion_parity::checked_bounds
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --no-fail-fast
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=2
python3 -B scripts/draft16_progress.py --case S-0348 --case C-0288
python3 -B scripts/draft16_progress.py --check --audit-references --since 1655e7d475
```

## Owners, callback versions and suspension

Eight groups gained production evidence between `1655e7d475` and
`f97eed0992`. The tests cover what a caller can observe before and after
a transfer (§8), suspension (§9.2) and the three corresponding conformance
cases C-0413 through C-0415. For example, all three assertions below
contribute to **one** group, C-0415.

| Program change | Observable result |
| --- | --- |
| Carry a ten-element row and ordinal 8 through two asynchronous transitions. | The resumed machine returns 8. An alias for the row kind preserves that answer. |
| Replace the saved row with five elements. | Selection fails during activation at index 8 with upper bound 5. The runtime exposes no result. Loading with index 5 succeeds in the same runtime. |
| Invoke the machine in a function. | Even an unused function is rejected if the machine can suspend. Synchronous transitions and reversed named arguments yield 8. |

Run `python3 scripts/draft16_progress.py --case C-0415 --case S-0867`
to compare the completed case with the partial storage case. Adding
auxiliary controls leaves the denominator unchanged.

### Reproductions and migration

The comparison uses the parent of each change unless another revision
is given. Line counts include tests. The fixes reuse the existing
`SemanticBuilder`, artifact, iteration and machine controls. The wire
format is unchanged.

| Commit | Added | Removed | Observation before the change and the shared rule now used | Remaining boundary |
| --- | ---: | ---: | --- | --- |
| `790e0905b2` | 178 | 7 | The compiler refused a consuming selector as an unverified transfer boundary. It now verifies each linked alternative against the checked slot. A wrong mode leaves the prior target installed. | A foreign host factory without an ownership protocol is refused. |
| `28e1051055` | 206 | 40 | A helper returning a field and a disjoint remainder reported stale owner p at `1655e7d475`. One record or tuple construction now records each projected path and transfers the source root once. The two readouts sum to 14. | A move in another statement cannot reuse the original root. Unproved indexed moves still take it. |
| `d45ddc3692` | 141 | 22 | The counted application refused a record payload at `1655e7d475`. The compiler and artifact validator now check the entire carrier schema. Iteration uses the resident snapshot and its measured storage. | The body must still be pure. |
| `040ba78c8d` | 289 | 372 | Two alias cases failed on unknown scalar step. Removed separate maps of numeric locals, closures and selectors. One lexical scope supplies the selected edge and checked value. A saved selector yields 5, 10 and 20 over three turns. | Ordinary document call resolution remains separate. |
| `dc92ef98fe` | 119 | 13 | A reused encoder had an error site without a successor hint. Transfer evidence now retains the consuming operation and suggests c when it is the unique live successor. | No guess is made about an ambiguous successor. |
| `115b0cfbcd` | 278 | 279 | An optional loop result and a table returned by a helper failed before emission. The producer supplies its checked edge and kind to a common receiver. This removes separate optional source recognition and Boolean and exact-value traversals. | Table conversion still expands fixed rows. |
| `f97eed0992` | 591 | 160 | A unit declaration caused an unsupported FSM specification. Without it a suspending function was accepted. Machine declarations, alias axes, argument order and continuation emission now use the canonical machinery. A verifier test mutates the checked target and signature independently. | Affine continuation payloads still need production evidence. |

Over the seven commits 30 files changed (+1,728/−819). The three remaining
`typed_*.rs` files shrank from 4,133 to 3,926 lines (+387/−594). The
retirement check still flags 14 references, including environment selection
and linked graph compilation. The frontend migration remains open in
[#1034](https://github.com/mech-lang/mech/issues/1034).

### What survives a failed turn

The [ownership tests](../../../src/runtime/tests/support/ownership_parity.rs)
advance a private encoder through a callback. Two rejected turns leave
position 8 visible and stage zero actions. Installing a compatible callback
and then attempting an incompatible replacement leaves the compatible
callback active. The next turn publishes 9.

The loop test holds a reader on the original byte row `[1 2]` and another
on the first committed row `[3 4]`. Each attempt advances a private
encoder twice and then checks a whole-meter store. Two failed attempts
preserve 9 and 5 m. Retry advances to 11 and `[5 6]`. Both older readers
still see their own bytes after unload. See [lifetime of physical readers](#lifetime-of-physical-readers)
for the subsequent device and arena checks in S-0867.
See [optional lane grouping](#optional-lane-grouping) for S-0836.

The [selector and receiver tests](../../../src/runtime/tests/support/specialization_parity.rs)
forward aliases through nested functions. A live table cell changes from
200 feet to 300 feet over ten seconds. Direct, imported, nested and
projected forms give the same speed bits, `0x4018624dd2f1a9fc` then
`0x402249ba5e353f7d`. Counting two applications of an optional identity
keeps a single present integer 2 or preserves absence.

The [continuation tests](../../../src/runtime/tests/support/suspension.rs)
use the public loader, compiled graph and decoded bytecode with optimizations
off and on. The ordinary graph already rejected the short row at
`115b0cfbcd`. During the repair, an unused function escaped the suspension
check and the alias for `[u64]` lost its two open axes. The compiler now
checks the declaration before specialization and projects the omitted
shape with two independent dimensions.

At `f97eed0992` the runtime passed 903 unit, 52 constant binding,
269 graph and 69 source acceptance tests. The manual source profiler was
ignored. The progress audit found 484 credited rows across 60 revisions,
254 distinct Rust function names and two documented CLI controls. The
11 progress tests passed. Historical references do not imply a fresh
execution of every case.

```sh
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=2
python3 -B scripts/draft16_progress.py --check --audit-references --since 1655e7d475
python3 -B -m unittest discover -s scripts/tests -p 'test_draft16_progress.py'
```

## Consuming provider inputs in a resident turn

One group, C-0586, asks whether a program can look at a sample without
spending a write and safely take an item from a queue when it does spend
a write. The [queue tests](../../../src/runtime/tests/support/queue.rs)
exercise both the public write count and the live operation.
[Restart tests](../../../src/runtime/tests/support/queue_restart.rs)
kill a child process inside the participant.

```mech
<queue> := <@{:consume(next<u64>)}>
pop(@q<queue>) => <u64> := @q/next.
pair(@q<queue>) => <u64> := pop(@q) + pop(@q).
<+ pop
<+ pair
```

At `dc19e70e17`, checking the library failed with
`@q does not permit :read at next.`. The live program failed at the
same stage at `next`. The first fix separated the final period from
the path. Once the checker retained the consuming mode, the decoded
library charged one write to `pop` and two to `pair` on the same path.
Graph emission still refused a consuming input without isolated preparation.
An intermediate implementation also accepted zero from a port promising
`1..=10`. The final operation checks the physical response against the
declared refinement before any use.

| Check at `7e5e27e5f6` | Result |
| --- | --- |
| Authority and protocol | A read grant or a provider without isolated recovery failed admission before preparation. An unselected arm left the item untouched. |
| A failed invariant and retry | Starting with 7, 0, 23, 45, the first tick committed 7. Two failed ticks each staged one take and left 7 published with 0 still at the front. Switching the checked callback to increment committed 1. Only 23 and 45 remained. |
| Two reads of the same path | The two sums were 7 and 68. Each turn used two distinct participant identities and no outbox record. Replaying the receipts offline needed no provider. |
| Reply checks | Wrong storage or a value outside the declared interval stopped the turn. A failed cancellation retained its identity for recovery. |
| Process interruption | With a synchronous Unix journal and decoded bytecode, stopping inside preparation or cancellation restored 0 and aborted the reservation. Stopping inside commit restored 7 and completed the same decision. Both optimization settings passed. |
| Numeric work | The program took 7 mm and divided by 2. The exact binary64 result was 3.5 mm. The interpreter executed one host lane. Resident CPU, native JIT and Apple M3 Metal each dispatched one lane. Provider and transaction work remained on the host. |

### Migration and compatibility

| Commit | Production +/− | Tests +/− | Change |
| --- | ---: | ---: | --- |
| [0d18697318](https://github.com/mech-lang/mech/commit/0d186973183ce753c5250442fe9dff9409156687) | 27/0 | 22/0 | The canonical context path parser distinguishes a terminal function stop from an internal period. Streamed input keeps its continuation. |
| [7e5e27e5f6](https://github.com/mech-lang/mech/commit/7e5e27e5f66343c83754ecf2ca4f685aa6a1ad29) | 1,096/297 | 589/3 | The checked port occurrence chooses sample or take. Numeric, Boolean and aggregate callers share `port_value`. Removed `read_edge` and the duplicate resource tag decoder. |

The four value-input turn entry points share `prepare_turn_with_replies`.
The same scheduler checks suspended dependencies, meters work and profiles
each external step. On a selected `resource/consume` step the coordinator
saves the cancellation obligation before accessing a participating provider,
rechecks authority and validates the reply. The existing transaction journal
owns the final decision. The operation retains its original ordinal across
abort cleanup, restart and retry of that decision.

Artifact bytecode v1 adds resource intent tag 4. Earlier decoders reject
that tag. Existing intent numbers stay fixed. The verifier checks the
Boolean gate, declared interaction, reply contract and resource operation
together. The receipt stores a byte-accounted canonical reply for each
take. The serialized list defaults to empty for older receipts. Hosts
matching the public resource intent enums must handle `Consume`. A
participating host supplies `resident_consumer` and implements
`RuntimeConsumingParticipant` with recoverable decisions. Standalone
native resource binding does not support this operation.

The three remaining `typed_*.rs` files gained 189 lines and lost 102
relative to `dc19e70e17`. They now total 4,133. The retirement audit
still exits 1 with 14 references. Ordinary and linked documents still
choose different expression traversal and call-resolution machinery.
See [#1034](https://github.com/mech-lang/mech/issues/1034).
S-0654 still needs evidence that the checker charges any external actions
issued by program-defined cleanup. Resolving a provider cancellation
tests a different obligation.

### Separately compiled relay and client

C-0546 had no combined trace. The independent export tests checked the
callback contract, and the recovery test defined its own forwarder.
[9a23994ac4](https://github.com/mech-lang/mech/commit/9a23994ac418e02a191c9265a5e0e1deb68c3c29)
added 118 test lines and removed seven. The
[combined test](../../../src/runtime/tests/support/decision_recovery.rs)
drops the producer before compiling each client from decoded interfaces.
It then loads the same module closure through the production compiler.
Only the source route has access to a source resolver. The compiled
artifact and decoded bytecode routes start fresh.

| Turn | Ordered observations | Published state |
| --- | --- | --- |
| Revoke during preparation | Check both grants. Authorize and stage the first send, reservation and last send individually. Prepare the reservation. Deny publication and abort. Nothing arrives. | Encoder position 7 and 10 m |
| Restore grants and retry | Repeat authorized staging. Prepare, validate both grants, commit and authorize each delivery. The receiver gets first, then last. | Encoder position 8 and 5 m |

All three routes passed with optimizations off and on. Each pair of
turns attempted two floating additions. The interpreter ran two host
lanes. Resident CPU and native JIT issued two dispatches apiece. Metal
on Apple M3 issued two dispatches and two readbacks. The exact quantity
store, authority checks and provider calls stayed on the host.

### Independent clients and one ticket

The [S-0871 test](../../../src/runtime/tests/support/queue_restart.rs)
gives two clients separate synchronous journals and one provider. The
issuer exports an affine ticket and the functions to acquire and redeem
it. Attempting to construct the ticket in the client fails with
`inaccessible constructor ticket`. Redeeming the same local twice fails
with `stale owner item`. Both failures precede artifact creation.

Each well-typed client can still ask for the same item. The provider
reserves it using exclusive file creation. An unsuccessful requester
cannot cancel someone else's claim. The journals supply distinct
operation keys and preserve them when a decision needs to be completed.

| Point where client A exits | Client B before recovery | Client A on recovery | Client B on retry |
| --- | --- | --- | --- |
| Inside preparation | Denied, still 0 | Cancels and retains 0 | Commits 7. A subsequent attempt by A is denied. |
| Inside commit before acknowledgment | Denied, still 0 | Finishes the prior decision and restores 7 | Denied, still 0. |

Exactly one provider decision committed in each run. Client A starts and
resumes from bytecode. B uses source, the compiled artifact or bytecode.
The two stops, two optimization settings and three routes give 12 runs
on resident CPU. This checks process interruption on Unix with a test
provider. It makes no claim about power loss or arbitrary provider storage.
The earlier journal exclusion test used a single journal. This was a
verification gap. [b1f670bd44](https://github.com/mech-lang/mech/commit/b1f670bd44d1517be2ae4a53fd09436cc94e2186)
added 194 test lines and removed 36, including a two-line module reorder.
The two-client test reuses the interruption harness.

Across the four code commits, `git diff --numstat dc19e70e17 b1f670bd44`
counts 1,123 added and 297 removed lines in production files and 887
added and 10 removed in test files. These net counts omit documentation
and count the two reordered lines only at the final location.

### Checking provider consumption and delivery

The test profiles used `CARGO_INCREMENTAL=0`,
`CARGO_PROFILE_TEST_DEBUG=0` and `CARGO_PROFILE_DEV_DEBUG=0`. Run the
hardware checks on a supported host. The separate journal tests also
require Unix and the `resident-recovery` feature.

```sh
cargo test --locked --offline -p mech-syntax --features compiler,serde --test canonical_draft16
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=3
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,resident-recovery --test draft16_graph -- queue:: decision_recovery::restart --nocapture --test-threads=1
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_iteration --test canonical_artifact_f64 --test native_artifact_f64_lowering --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 callback_contracts_survive_all_loaders unit_and_shape_boundaries_all_executors live_float_edges_all_executors checked_call_boundaries queue::
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
MECH_REQUIRE_GPU=1 cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 separately_compiled_relay_preserves a_failed_live_store_discards_the_staged_owner revoked_before_acceptance_cancels_the_reservation
cargo test --locked --offline -p mech-build --no-default-features --lib
python3 -B scripts/draft16_progress.py --case C-0586 --case C-0546 --case S-0871
python3 -B scripts/draft16_progress.py --check --audit-references --since dc19e70e17
```

The [owner commands](#reproduction) cover core and compiler profiles.
This checkpoint passed the no-std core build, 487 core tests, 542
compiler-only engine tests and 1,393 full engine tests. The syntax
selection passed 14 tests. Standalone engine checks passed with each
of `resident-artifact`, `source` and `full_compiler`. The runtime run
passed 903 unit tests, 249 graph tests and 69 source acceptance tests.
One manual profiler was ignored. The graph run included the initial
relay trace. After adding explicit order assertions, the focused relay
test passed again on resident CPU and the three-test backend selection
passed on all four executors.

The durable test selection passed all 19 cases, including the original
recovery controls. The minimal build planner passed 137 unit tests.
The three artifact selections passed 6, 12 and 3 tests respectively.
A clean-source linked executable test requiring a separate invocation
was ignored by its default harness. These results do not establish
standalone AOT support for consuming resources.

The 14-test backend selection passed on the interpreter, resident CPU,
native JIT and Apple M3 Metal. Each executor ran the reserved quantity
probe six times, covering source, compiled artifact and decoded bytes with
optimizations off and on. The 172-test GPS/IMU run passed, including
packet replay across all four executors in both settings. The CLI passed
158 library, 20 Draft 16 process and 31 host tests (209 total). These
are conformance checks. No new performance measurements are claimed.

For this series the
[code and tests run](https://github.com/mech-lang/mech/actions/runs/52506920210)
and [preceding run](https://github.com/mech-lang/mech/actions/runs/52498594355)
show three matching failures and one formatting check with fewer differences. The
[native policy log](https://github.com/mech-lang/mech/actions/runs/52506920210/job/162442711506)
had the same 1,436 path and line reports as
[the previous head](https://github.com/mech-lang/mech/actions/runs/52498594355/job/162414419249)
after stripping the location numbers. The
[Windows checkout](https://github.com/mech-lang/mech/actions/runs/52506920210/job/162442840497)
had the same 29 path-length diagnostics as
[the previous checkout](https://github.com/mech-lang/mech/actions/runs/52498594355/job/162414596746).
The [native application checkout](https://github.com/mech-lang/mech/actions/runs/52506920210/job/162442840797)
again reached the [two-minute timeout](https://github.com/mech-lang/mech/actions/runs/52498594355/job/162414596953).
The [format job](https://github.com/mech-lang/mech/actions/runs/52506920210/job/162442840468)
reported 3,312 differences in 361 files. Its
[predecessor](https://github.com/mech-lang/mech/actions/runs/52498594355/job/162414596777)
reported 3,314 in the same files. The coordinator accounts for both
removed differences. The changed lines in the 52 Rust files in this
series had no overlap with the remaining local rustfmt differences.
This comparison is between `dc19e70e17` and `a0973f35ee`. It does
not establish a cause relative to the PR base. The CI issues remain open.

## What a client can check without the body

S-0678 contributes one of 283 groups. The user-visible behavior is easiest
to see when the caller and the producer order their inputs differently.
Here the panel is the first input to `both` and the second input to
`forward`. The latter lives in the client module.

```mech
+> controls/{both, measure}
<panel> := <@{:read(level<m>), :write(level<m>), :write(event<m>)}>
forward(x<m>, @p<panel>) => <m> := both(@p, x) + measure(@p).
<+ forward
```

The provider initially reports 3 m. With `x` equal to 4 m, `both`
sends 4 m on `event`, assigns 4 m to `level` and returns the new
level. The next observation sees the assignment. The sum must be
8 m. Reusing the old sample would give 7 m. The test checks one
physical observation and both deliveries, including the operation on
each path and their order. Separate source, artifact and decoded runtimes
use both graph optimization settings. Only the source loader gets the
modules.

### Before and after

The first two probes ran at `1f698ecff8`. Their clients had only decoded
interfaces. Linking against the real provider body already stopped the
five modified provider contracts. The regression concerned what a
client could admit before that link. No unauthorized delivery was observed.

| Change under test | Earlier result | At `6b01ccd538` |
| --- | --- | --- |
| Drop the only read, a read alongside writes or one of two writes. Change assignment into send or remove possible failure. | All five interfaces decoded and the independent client compiled. | All five fail interface admission. |
| Change a consuming input to an observation. | The edited interface decoded. | Decode rejects the conflict with the input obligations. |
| Remove only the pre-return check from a forwarded call while retaining possible failure. | The verifier at `db86d6af84` admitted the modified record. The original unmodified program already ran correctly. | Verification refuses the substitution at the source call. |
| Select zero for a divisor guarded in an imported function. | The working program stopped at the guard. | Two attempts stage one send apiece, execute no division, deliver nothing and keep 10 m. Restoring two commits 5 m and delivers both sends once. |
| Return a comprehension from a function with an invariant. | During migration the resident copy required a dense destination for a snapshot. The same failure appeared for `map(same, xs)` when its callback carried an order obligation. | Both return the row [1 2 3]. |
| Choose between an existing dense row and a comprehension. | After fixing the layout, conversion still requested a kernel stage on a control node. The planner returned `DescriptorMismatch` and activation reported `InvalidShape`. | Activation returns [1 2 3]. The next turn returns [2 3 4]. |
| Admit a converted result with four retained nodes still live. | The control block had no kernel transaction to grow. | Exactly 48 bytes, three elements and six retained nodes suffice in the budget test. Reducing any one by one fails. Missing kernel storage still fails ordinary admission. |

The last three controls do not add points. The issue with dense and
snapshot storage surfaced in the new ordering implementation. These
observations do not attribute that failure to the starting branch.

### How the check travels

- A source interface at revision 17 retains the access mode of every
  input, result ownership, provider ports and their positions in the
  context view, scheduling class and pre-return checks. Each port refers
  to its typed requirement for the path and request or reply. A read
  depends on the input version. A transfer consumes it and the caller
  must supply a successor for a retained place. Permissions and live
  recovery remain the host's responsibility.
- Validation checks that these obligations agree with the signature
  and summary. Linking still needs the actual producer or a trusted
  host binding. Internal consistency alone cannot authenticate a
  substituted export. Revision 16 type and constructor exports still
  decode. Recompile older producers that export functions. Executable
  bytecode, the graph version and the coordinator do not change.
- The checker records whether a result depends on an assertion, including
  through a forwarded call. The verifier compares every selected
  implementation and lambda with its contract. An open call reserves the
  possibility of a check. The graph uses the selected instance's evidence
  to order its result before the next consumer.
- A match with a collection yield can publish every arm into a snapshot.
  Dense targets require an exact physical layout. The memory planner
  charges the owned output and live control storage together. Kernel
  calls and transaction stages retain their existing validation.

| Commit | Production +/− | Tests +/− | Decision removed or replaced |
| --- | ---: | ---: | --- |
| [4f9d228bd0](https://github.com/mech-lang/mech/commit/4f9d228bd0ea230f35fdb2a962e1d55ffacfbc3c) | 307/105 | 208/1 | The call uses checked input modes. Linking and emission share one test for whether the contract covers the selected implementation. |
| [db86d6af84](https://github.com/mech-lang/mech/commit/db86d6af844d0f549fa99cd63bbd67574bc0e721) | 108/63 | 99/10 | Forwarding, host admission and effect emission use the checked operation. They no longer reconstruct it from a path and an assignment flag. |
| [5450701f81](https://github.com/mech-lang/mech/commit/5450701f8145e1943c4d092ef0eca15d0b206306) | 88/13 | 91/0 | Top-level and nested control outputs follow their actual yields. All three sites that attach arms check the same copy contract. |
| [6b01ccd538](https://github.com/mech-lang/mech/commit/6b01ccd538190fe8cd22158b227e0f8ee0ed5c6b) | 74/22 | 62/14 | Removed the emitter's search for assertions in function bodies. The caller and verifier consume the checked result order. |

These are per-commit counts including inline Rust tests, before documentation.
The retirement audit still reports 14 references and three `typed_*.rs`
files with 4,046 lines, up eight since the preceding checkpoint. Ordinary
and linked source still collect operands separately. The document route,
remaining expression traversal and ordinary function resolution remain
open in [#1034](https://github.com/mech-lang/mech/issues/1034).

An exported consuming callback must preserve a prepared, isolated
operation and a write bound. Tests reject tampering with the operation,
grant, recovery or isolation on decode. At this checkpoint a live destructive read still
needed an executor and a participant. S-0654 and C-0586 were partial
in [#1042](https://github.com/mech-lang/mech/issues/1042).

### Execution and release checks

The runtime and owner commands at [6b01ccd538](https://github.com/mech-lang/mech/commit/6b01ccd538190fe8cd22158b227e0f8ee0ed5c6b)
passed 487 core tests, 542 compiler-only engine tests, 1,393 full engine tests,
903 runtime unit tests, 238 graph tests and 69 source acceptance tests.
The manual runtime profiler was ignored. The separate core `no_std` and
three engine feature builds passed. The syntax suites passed 609 tests
before the last resident changes. The runtime suite includes the N-body
and EKF regressions. This run did not repeat the 4,096-frame qualification.

At the [starting head](https://github.com/mech-lang/mech/actions/runs/52491483277/job/162390887508)
the same-binary job reported 63 passes, 10 failures and two ignored tests.
The [base](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607946)
had 62 passes, 10 failures and two ignored tests. Each of the ten names
and diagnostics matched after excluding compiler line numbers. That
comparison covers only this job. The starting run also failed the
native policy, static architecture and public CLI jobs and two checkouts.
One job was cancelled. The review gates stay open.

The CLI run passed 158 library, 20 Draft 16 run and 31 host tests. The
backend run passed 21 artifact and lowering tests. The standalone
iteration qualification was ignored. Four selected conformance tests
passed with hardware required. The other 227 were filtered by name.

For each optimization setting, the decoded forwarding case counted one
addition on each executor. The interpreter reported one host lane and
zero kernel dispatches. Resident CPU and native JIT each dispatched one
kernel for one lane. Apple M3 Metal dispatched one kernel and read back
one result. The captured row control counted two additions in each run
and two readbacks on Metal. All eight executor and optimization pairs
matched these counts. The host handled grants, control flow and the provider.

The GPS/IMU binary passed 172 tests. Its replay reported successful source
and decoded checks on interpreter, resident CPU, native JIT and Apple M3
Metal with optimization disabled and enabled. The progress script passed
11 tests. Its separate reference check found 461 credited rows across 56
revisions, 226 Rust test names and two CLI controls. That check locates
the evidence. It does not rerun every cited test at the current revision.

### Reproducing the exported contract checks

The following commands use the cached dependencies on the test machine.
Remove `--offline` on a fresh checkout. Use an Apple Metal host to
reproduce the hardware counts.

```sh
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_TARGET_DIR="$PWD/target/graph-tests"
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=3
cargo check --locked --offline -p mech-core --no-default-features --features no_std
cargo test --locked --offline -p mech-core --features full --lib
cargo test --locked --offline -p mech-engine --no-default-features --features full_compiler --no-fail-fast --lib --test memory_runtime --test canonical_source_semantics
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --no-fail-fast --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test program_artifact_contract --test canonical_document_state
for fs in resident-artifact source full_compiler; do cargo check --locked --offline -p mech-engine --no-default-features --features "$fs";done
cargo test --offline --locked -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_iteration --test canonical_artifact_f64 --test native_artifact_f64_lowering --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 callback_contracts_survive_all_loaders unit_and_shape_boundaries_all_executors live_float_edges_all_executors checked_call_boundaries
MECH_REQUIRE_GPU=1 cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
python3 -B scripts/draft16_progress.py --case S-0678 --case C-0586
python3 -B scripts/draft16_progress.py --check --audit-references --since 1f698ecff8
```

## Kind arguments and lexical captures

The client can pass a kind as an argument, store a returned kind and
use it to specialize the next call. For example, these two calls have
different argument and result kinds. The second result must retain its
low bit.

```mech
chosen(t<<*T>>, value<T>) => <T> := value.
witness(t<<*T>>) => <<T>> := t.
t<<u8>> := <u8>
small := chosen(witness(t), 5u8)
large := chosen(<u64>, 9007199254740993u64)
(small, large)
```

The tests also pass the named kind through an import. They reject
`chosen(5u8, 5u8)` during checking. A number cannot fill a slot for a
kind, even when the kind describes that number.

Four groups advanced from 239 to 243 of 283 in the
[ledger](draft16-platform.csv). Each group counts once across all
settings, test functions and loading routes.

| Group | First observation | Production evidence |
| --- | --- | --- |
| [C-0460](../../../src/runtime/tests/support/lexical_constants.rs) · closed constants | At `1a5a667ef3`, two nested functions read the module text and Boolean instead of the local values. Capturing a row hit `a change of aggregate storage kind`. Numeric capture returned the expected 7. | At `0b26394a3d`, the two values were `"local"` and `false`. A function using its module's [2 3] m row with 4 m returned 9 m even when its caller had [11 12] m. Nested captures of sensor samples, activation values, contexts and owners were refused before execution. |
| [S-0201](../../../src/runtime/tests/support/declaration_identity.rs) · passing kinds | Before `b6f6293662` the compiler reported `unsupported scalar expression or recursive call` for the literal argument and `unknown scalar t` for the named one. A number in the kind position was already refused. | The two specializations returned 5u8 and 9007199254740993u64. A published matrix kind decoded with axes 2 and 3. A meter alias matched meters. Feet and a different float width were distinct. A re-exported nominal alias retained its origin without disclosing the private representation. |
| [C-0166](../../../src/runtime/tests/support/linked_exports.rs) · imported rights | At `b6f6293662` a direct or re-exported opaque packet already moved once. An independent client compiled against decoded interfaces. Existing nominal access checks refused a stale owner and a private constructor. | Both import orders passed through the same nominal alias and generic call, publishing 3 ft as `0x3fed42c3c9eecbfb` m. Both programs staged and committed the same sends. The compiler now locates the rejected operation in each client. |
| [C-0420](../../../src/runtime/tests/support/linked_exports.rs) · location and rollback | At `b6f6293662`, a stale packet was reported on line 6 with no distinction between two calls on that line. The first repair pointed one byte before `+`. The rejected turns already preserved 5 m. | At `d08e1f2caa` the stale uses point to byte 11 or 24. Addition of mismatched dimensions points to byte 22 or 25 as the spacing changes. One successful turn halved 10 m and delivered once. Each failed repeat staged one send, preserved 5 m and delivered nothing. Replacing the divisor with one committed 5 m and delivered the second message. |

Tests compare fresh loads from source, an in-memory artifact and decoded
bytecode with optimizations off and on. Static failures stop before
artifact creation. The linked client also runs against body-free decoded
interfaces during checking. The compiler reports one-based byte columns
for these operation occurrences in the diagnostic text. Bare operands
without an operation site still rely on the surrounding context.

### What the compiler reuses

| Revision | Production +/− | Tests +/− | Change |
| --- | ---: | ---: | --- |
| `0b26394a3d` | 272/142 | 222/0 | Name and index reads share the binding lookup. Record free inputs where they are read. Local functions and lambdas carry approved constant edges. Resolve imported constants in dependency order in the defining module. Removed the indexed lookup and numeric capture map as independent sources of binding decisions. |
| `b6f6293662` | 260/121 | 202/0 | A checked value edge retains its kind for calls, selectors and returns. Removed the separate numeric operand and scalar-only kind encoder. Closed kinds feed the existing `KindExpr` and `ReifiedKind` encoder. The public identity of an opaque kind is distinct from owning an instance. |
| `d08e1f2caa` | 52/6 | 192/0 | Write evidence and operation diagnostics now use the same retained syntax coordinates. The compiler skips leading spacing before measuring the operator column. |

Existing bytecode and interface formats suffice. Recompile affected
programs to bind the right constants and emit the new kind identities.
Quantity names encode representation, exact scale, optional interval
and ordered dimensions. Nominal names carry the origin and a digest of
any arguments. A stored kind gets a semantic key for migration. Kinds
that require an unsupported storage identity, including a function or
context as a published kind value, still fail explicitly.

The three remaining `typed_*.rs` files grew from 3,987 to 4,038 lines
(+225/−174). The seven original files had 4,754 lines at `7e6bf7f6fa`.
The retirement audit still finds 14 references and exits 1. Separate
document eligibility decisions, the linked checker and separate scalar
and aggregate traversal remain under [#1034](https://github.com/mech-lang/mech/issues/1034).
The four groups brought [#1035](https://github.com/mech-lang/mech/issues/1035)
to 30 of 31. S-0678 stayed open until the [next checkpoint](#what-a-client-can-check-without-the-body). These cases alone do not prove that all
mandatory scheduling, isolation, recovery and successor obligations cross
module boundaries or that every missing obligation prevents admission.

### Reproducing the module checks

The core suite passed 487 tests. The compiler-only run passed 540 and
the resident engine run passed 1,390. The core build with `no_std` and
three isolated engine feature checks passed. The runtime passed 903 unit,
231 graph and 69 source tests. Its manual admission profiler was ignored.
The ledger audit found 453 credited rows from 55 revisions, 219 Rust names
and two documented CLI controls. All 11 counter tests passed.

The focused module set passed 26/26. The three additional artifact
suites passed 6, 12 and 3 tests. The clean-source linked iteration
executable test remained explicitly ignored. Standalone physics AOT,
the browser canary and full synchronous Metal EKF execution were outside
this rerun.

Four selected conformance tests passed with hardware required. The filter
left 220 tests unexecuted in this binary.
`checked_call_boundaries` ran the imported row, nested captures, kind
values and linked packet client in both optimization modes on all four
executors. For the last decoded load of the imported row case the
measured arithmetic was `4 + 2 + 3` meters. All eight runs returned 9 m.

| Executor | Host lanes | Dispatched lanes | Kernels | Readbacks |
| --- | ---: | ---: | ---: | ---: |
| Interpreter | 2 | 0 | 0 | 0 |
| Resident CPU | 0 | 2 | 2 | 0 |
| Native JIT | 0 | 2 | 2 | 0 |
| Apple M3 Metal | 0 | 2 | 2 | 2 |

These counts were the same with optimization off and on. They measure
the two additions. Name resolution, kind encoding, authorization and
transaction coordination remain host work. Running those tests with
a Metal executor does not put those activities on the device.

The [starting native job](https://github.com/mech-lang/mech/actions/runs/52485393894/job/162370335434)
reported 63 passes, ten failures and two ignored cases. Comparing its log
to the [base job](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607946)
matched all ten names and the individual reasons in the [CI controls](#ci-controls).
These were three incompatible function argument diagnostics, two local
annotation errors, two range endpoint errors, two differing pairs of
counts and one missing factory lookup. The [CLI selection](https://github.com/mech-lang/mech/actions/runs/52485393894/job/162370335565)
and the [base selection](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607940)
listed the same 101 tests in the same order. The checker expects three.
Neither run qualified those executables. [#1055](https://github.com/mech-lang/mech/issues/1055)
remains open.

The [formatting job](https://github.com/mech-lang/mech/actions/runs/52485393894/job/162370335084)
also failed. Comparing Rust changes between `1a5a667ef3` and `d08e1f2caa`
against rustfmt found no differences in the edited hunks. There were
61 pre-existing differences elsewhere in `frontend.rs`. This check
covers only the changes in this series.

Use the [size verification commands](#reproducing-the-size-checks)
below for the same feature profiles. The full graph run includes all
three module suites. For a focused run and the evidence by requirement,
use the following commands.

```sh
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR=target/graph-tests
runtime_features=full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks
cargo test --locked --offline -p mech-runtime --no-default-features --features "$runtime_features" \
  --test draft16_graph -- --test-threads=3 declaration_identity lexical_constants linked_exports
python3 -B scripts/draft16_progress.py --case S-0201 --case C-0460 --case C-0166 --case C-0420
git diff --numstat 1a5a667ef3 d08e1f2caa
```

## Public sizes across opaque calls

A client can check that two packets have the same width without seeing
the readings inside either packet. The producer publishes a kind, a
constructor function and a function that requires equal widths.

```mech
<strip(*T, n<u64>)> ::= <[T]:1,n>
pack(x<[f64]:1,*n>) => <strip(f64,n)> := strip(x).
equal(a<strip(f64,*n)>, b<strip(f64,n)>) => <f64> := 5.
<+ <strip>
<+ pack
<+ equal
```

The client imports only these exports. The function body returns a
constant so that checking the arguments is the only reason to read the
sizes. Two five-element rows yield 5. Adding a sixth element to the second
row fails during checking. The client still cannot read `a[1]`.

```mech
+> ribbons/{<strip>, pack, equal}
a := pack([1 2 3 4 5])
b := pack([6 7 8 9 10])
equal(a,b)
```

The [production tests](../../../src/runtime/tests/support/size_identity.rs)
use source, an in-memory artifact and encoded then decoded bytecode in
fresh runtimes, with optimizations disabled and enabled. A compile error
ends the negative case before an artifact exists. Live cases require the
expected failure category on both attempts.

| Boundary | First observation | Required result now observed |
| --- | --- | --- |
| Opaque return | At `0c13513e2d` the producer failed to compile with `expected <strip(f64, n)>, found <strip(f64, *n)>`. | The client checks the public width. Another module's `strip` is rejected at either width. A live mismatch raises `LexicalIntegrity` before a possible divide by zero in the callee. |
| Live receiver | During the constructor repair, changing the scalar in `b<strip(f64,n)> := a` from five to six still committed. | The two attempted turns fail before publication. With two independently filtered inputs, changing the callback shortens one result. Two failures leave the counter at one with zero staged actions. Restoring the original callback commits two. |
| Dot product | Before `92ddd750cd`, a filtered row dotted with itself returned 14 then 10, but the graph asserted that the row had the same width as itself. | Both graphs have zero such assertions for the same row or an alias. Two independent rows keep one assertion. The unused call returns the other arm's 99. Selecting the mismatched call fails twice and restoring the other arm succeeds. |
| Fixed-width consumer | The prior version already rejected a changed width. | Filtering to the two values 1 and 3 produces 4. Empty and full results each cause two failed attempts. Restoring the two-lane mask permits the next commit. |
| Size interval | At `92ddd750cd` a width of three passed compilation against `n<u64:1..=2>`. | Both argument orders reject disjoint ranges. The tests also cover addition, multiplication, minimum and maximum. With `1..=3`, three passes and a live change to two fails twice. |
| Immutable expression | While testing interval propagation, the receiver accepted three elements for `n + 1` at compile time with `n` fixed at one. | That declaration now fails while checking. A separate name `n+1` bound to three still works. Reading the two correct rows gives 14 m. |

A separate test calls the same imported generic with two different sets of
element kinds, length units and widths. The client observes `7u8`, 30.48 m,
`99u32` and 2,500 cm. The wrong width and the wrong dimension have distinct
compile diagnostics. The seven groups S-0187, S-0211, S-0221, S-0225,
C-0398, C-0458 and C-0510 bring the total from 232 to 239 of 283.
The subcases pin down behavior within these groups.

### Compiler changes and remaining decisions

| Commit | Production +/− | Tests +/− | Removed decision and surviving owner |
| --- | ---: | ---: | --- |
| `6d3ef2494a` | 193/89 | 202/0 | `Kind::visit_extent_pairs` replaces `visit_matrix_pairs` and the verifier's separate tuple and matrix walk. Substitution, instance validation, call arguments, returns and declared receivers use the public axis and tuple path. Private data and parameters without an observable axis cannot supply a measurement. |
| `92ddd750cd` | 200/183 | 226/0 | `SemanticBuilder::require_extents` replaces `Scalars::emit_extents` and `check_extents`. The shared argument-shape code now owns axis measurement, tuple projection and expression emission. Call and aggregate lowering pass the original edges directly. |
| `f65cb230da` | 144/23 | 175/71 | `Size::map_witnesses` folds closed subexpressions for both specialization and explicit receivers. `Size::require_possible_width` propagates intervals forward. The receiver no longer substitutes only isolated constants inside graph check construction. |
| `d2d8dc480e` | 0/0 | 17/0 | A control inspects `get` at both ends of a live row. Neither artifact adds a lexical assertion. The values change from 1 and 3 to 4 and 6 after replacement. |

The graph skips an input axis comparison only for the same input edge, member path
and axis. Computed expressions still run their checked arithmetic. Overlap
of two ranges leaves the equality to the executing path. No live equation
is inverted. This uses the existing graph, bytecode version, lexical
assertions and transaction boundary. Recompile affected sources so checks
missing from older artifacts are emitted.

The seven `typed_*.rs` files at `7e6bf7f6fa` had 4,754 lines. In this
series the three remaining files fell from 4,113 to 3,987 lines.
The retirement audit exits 1 with 14 references. Document routing
through `needs_type_environment`, runtime eligibility checks and separate
ordinary and linked operand traversal remain under #1034. This migration
leaves those decisions in place.

The progress tool adds `--remaining` to show one row per open group.
It shares issue validation with `--by-issue` (+34/−6 in the tool and
+21/−1 in tests). Both views use the same parent and setup rules.
The audited count covers 441 rows from 52 revisions. The 11 tool tests
and reference checks run independently of the Rust suites.

### Reproducing the size checks

The core and engine commands passed 486 core tests, 540 compiler-only
tests and 1,390 engine tests with the resident features. Core also builds
with `no_std`. Isolated builds of the engine with `resident-artifact`,
`source` or `full_compiler` passed. The runtime passed 903 unit tests,
69 source tests and 206 graph tests at `f65cb230da`. One manual
source-admission profiler was ignored. At `d2d8dc480e`, the new index
control brought the focused set to 14 and the graph suite to 207.
The graph binary from the focused build was rerun without the filter.

The hardware-required run passed four selected conformance tests (196
filtered out). The ten size probes in `unit_and_shape_boundaries_all_executors`
ran on the interpreter, resident CPU, native JIT and Apple M3 Metal. The
separate call test repeated rectangle, tuple, optional, index, overflow
and selected-use checks. The table division, callback division and final
live sum each reported one device dispatch and one readback on Metal in
both modes.

For the filtered dot product, the counters cover the last decoded alias
case from activation through one tick. Three lanes then two lanes produced
14 then 10. The figures below cover multiplication only. The host still
performs filtering, reduction, assertion checks and publication.

| Executor | Host arithmetic lanes | Dispatched lanes | Kernels off → on | Readbacks off → on |
| --- | ---: | ---: | ---: | ---: |
| Interpreter | 5 | 0 | 0 → 0 | 0 → 0 |
| Resident CPU | 0 | 5 | 5 → 2 | 0 → 0 |
| Native JIT | 0 | 5 | 5 → 2 | 0 → 0 |
| Apple M3 Metal | 0 | 5 | 5 → 2 | 5 → 2 |

Each executor recorded five arithmetic plans with optimizations off and
two with them on. These are work counts for the existing lane optimizer.
The width assertion count is independent of that switch. The three
additional artifact suites passed 6, 12 and 3 tests respectively. The
standalone clean-source linked iteration test remained explicitly ignored.
This run did not qualify standalone physics binaries or a full synchronous
Metal EKF trace.

[CI at the starting revision](https://github.com/mech-lang/mech/actions/runs/52479769731)
passed the distribution check. Architecture formatting was still red.
Full integration and target-specific checks remain separate gates.

```sh
git diff --numstat 0c13513e2d d2d8dc480e
git diff --numstat 7e6bf7f6fa d2d8dc480e -- 'src/engine/src/source_semantics/typed_*.rs'
git grep -n -w -E 'needs_type_environment|compile_checked_calls|compile_checked_graph|require_artifact_syntax|lower_linked_types' \
  d2d8dc480e -- src/engine/src/source_semantics src/runtime/src/runtime/program
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export CARGO_BUILD_JOBS=2
cargo check --locked --offline -p mech-core --no-default-features --features no_std
cargo test --locked --offline -p mech-core --features full --lib
cargo test --locked --offline -p mech-engine --no-default-features --features full_compiler --no-fail-fast \
  --lib --test memory_runtime --test canonical_source_semantics
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --no-fail-fast \
  --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure \
  --test program_artifact_contract --test canonical_document_state
for fs in resident-artifact source full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$fs"
done

export CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR=target/graph-tests
runtime_features=full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks
cargo test --locked --offline -p mech-runtime --no-default-features --features "$runtime_features" \
  --test draft16_graph --no-fail-fast -- --test-threads=3 size_identity --nocapture
cargo test --locked --offline -p mech-runtime --no-default-features --features "$runtime_features" \
  --lib --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=3

export CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1
gpu_features=mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu
cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features "$gpu_features" \
  --test canonical_artifact_iteration --test canonical_artifact_f64 --test native_artifact_f64_lowering \
  --no-fail-fast -- --nocapture --test-threads=1
cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features "$gpu_features" \
  --test draft16_conformance --no-fail-fast -- --nocapture --test-threads=1 \
  callback_contracts_survive_all_loaders unit_and_shape_boundaries_all_executors \
  live_float_edges_all_executors checked_call_boundaries
python3 -B scripts/draft16_progress.py --check --audit-references --remaining
python3 -B -m unittest scripts.tests.test_draft16_progress
```

## Matrix storage and numeric receivers

Two more groups have evidence, S-0300 and C-0486. The ledger counts the
different receivers, signs, widths and loading routes together within
their group. An additional signed-zero test increases confidence without
increasing the denominator. All program tests below use Platform source.

### What the programmer can rely on

```mech
~t<f32> := 0.0
dt<f64> := 0.1
~> tick { t += dt }
t
```

The next turn sees the rounded value from the preceding turn. Both
`t += dt` and `t = t + dt` publish the same ten binary32 words, ending
at `0x3f800001`. Retaining a binary64 accumulator across turns would
give `0x3f800000`. The test repeats with an unrelated unit binding.
The other S-0300 tests exercise a named return, an anonymous return,
a selected arm, rejected direct narrowing and a selector with an observable
effect. A failed selected write stages the selector once. Only the
successful retry delivers its line, followed by the later line.

```mech
<reading> := <m_f32>
~a<[reading]:1,4> := [-0.0 0.0 -0.0 0.0]
~> tick { a = -a }
out := -a
out
```

The signs of the four output lanes start at `+ − + −` and reverse on
each tick. For both binary32 and binary64, the tests also check all four
pairs of zero signs for addition, subtraction and equality, positive and
negative multipliers and divisors, positive unit scaling and a change of
precision in each direction. The same row divided by a positive and then
a negative quantity exercises half the least normal, half the least
positive and negative subnormal and the tie at three subnormal units.
Expected words are specified independently of the graph.

| Probe | Observed before | Observed after |
| --- | --- | --- |
| Unary matrix operation, `values[:]` following a comprehension | At `49a40cb668` three activation tests stopped at node 2 with `KernelBind / UnsupportedLayout`. | Negation, square root and full selection accept snapshot storage. A live filter through absolute value, square root and flattening published heights 2, 0, 1 and 2. |
| Checked stores and shapes | The earlier state tests expected truncation, a floating default for a typed integer peer, infinity from division by zero or an activation error for a statically known mismatch. | The tests inspect the stored kind and bits directly. Whole updates commit. Repeated fractional updates, division by zero and a live 3 versus 2 width mismatch each fail twice without changing the previous publication. A corrected width commits. Known incompatible shapes fail in the compiler. |
| Negation of a named quantity matrix | At `2d2c0ba96a` the three rounding, alias and underflow controls passed. `out := -a` failed at binding with `expected numeric operand`. | The named matrix and scalar both negate. A generic helper specializes independently for a two-lane centimeter row converted to meters and a three-lane seconds row. Unsigned and nominal operands are refused in checking. |
| Division after unit cancellation | The explicit and alias rows already passed at `2d2c0ba96a`. | Normalizing each dimensionless operand first gives `[2 1]` in u32. Dividing physical lengths gives `[5/2 1]` in r64. Meters over feet gives `[3125/381 1250/381]` in r64. A residual scale in a dimensionless alias is rejected. |
| Invalid floating lane | The original decoder test used scalar constants. | A valid first lane cannot hide a second lane holding either infinity or NaN. Decode rejects each before activation. Negative zero survives. A known overflow or zero divisor fails in checking. A live fault in the second lane aborts twice and preserves both published words. |

### Implementation and remaining boundaries

| Commit | Added | Removed | Change |
| --- | ---: | ---: | --- |
| [c67cbd444c](https://github.com/mech-lang/mech/commit/c67cbd444c214eb27b4e7091e5523f8372d703b6) | 306 | 99 | The planner carries snapshot storage through registered unary matrix operations and range access with no selectors. The production diff is +11/−6. Gather and other access kernels retain their existing contracts. |
| [2d2c0ba96a](https://github.com/mech-lang/mech/commit/2d2c0ba96af75a23e6d66ee8b44a1a7b2402e3ce) | 4 | 4 | Both recovery modules moved intact. The routing check, safety audit and documentation follow their directory modules. |
| [6f3e3d9c65](https://github.com/mech-lang/mech/commit/6f3e3d9c6526dc59731e427ae06a95ed5d25409f) | 459 | 73 | Production +124/−49, tests +335/−24. Each computed negation has a checked operand and result in its specialization. Both graph builders call the existing document negation emitter. Signed literals keep their own decoding rule. |

The kernel and wire format are unchanged. The checker uses the scalar
negation rule on the element kind, preserving axes and units. The graph
uses the operand edge once and applies any receiving conversion afterward.
The former scalar-only operand check and inline document emitter have
been replaced. The document and linked traversals remain separate.
The three surviving `typed_*.rs` files gained 33 lines and now have
4,113 lines. The retirement scan still identifies 14 locations for review.
See [admission of finite input values](#admission-of-finite-input-values)
for the subsequent provider and schema checks in S-0377.

### Reproducing the matrix and receiver checks

```sh
cargo test --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full \
  --test canonical_document_state -- --test-threads=3
cargo test --locked -p mech-engine --no-default-features --features full_compiler \
  --lib decoded_constants_require_finite_components_before_activation
cargo test --locked -p mech-runtime --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --test draft16_graph -- declared_stores_round_once normalized_aliases \
  signed_zero_and_gradual quantity_lane_operations negation_tracks \
  declared_returns_check indexed_quantity_assignment inactive_quantity_updates specified_rounding_points
MECH_REQUIRE_GPU=1 cargo test --locked -p mech-gpu -p mech-stdlib --no-default-features \
  --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu \
  --test draft16_conformance -- --test-threads=1 --nocapture \
  live_float_edges_all_executors unit_and_shape_boundaries_all_executors callback_contracts_survive_all_loaders
```

At `6f3e3d9c65` the runtime passed 903 unit, 193 graph and 69
source acceptance tests with one manual profiler ignored. That includes
the N-body and EKF controls. Core passed 484. The compiler-only engine
passed 418 unit, 93 semantics and 29 memory tests. The full engine passed
1,023 unit, 126 state, 177 semantics, 22 structure, 37 artifact contract
and five EKF closure tests. The state suite had 101 passes and 20 failures
at the previous checkpoint. The new suite separates invalid stores from
positive updates and adds live failure, recovery and sign-bit expectations.

The provider and clock controls use the same public harness as the other
graph tests. Each positive case gets a new runtime for source, compiled
artifact and decoded bytecode with optimizations off and on. Compiler
refusals stop at checking. The lower-level state suite instead compares
direct and decoded artifacts. The malformed constant tests inject bytes
and require rejection before activation.

Core no-std and the individual artifact, source and compiler profiles
passed. With the same GPU features, `canonical_artifact_f64` passed six,
`canonical_artifact_iteration` passed 12 with its explicit linked
qualification ignored and `native_artifact_f64_lowering` passed three.
All three selected `draft16_conformance` tests passed with 183 others
filtered out. The live sum and callback division each recorded one host
lane for the interpreter, one dispatched lane for resident CPU and JIT
and one dispatch with one readback on Apple M3 Metal in both optimization
modes. The new sign and cancellation assertions check results in those
configurations. They make no assertion about GPU dispatch for a folded
expression or a host conversion. Standalone physics AOT is still open.

The [same-binary job at 49a40cb668](https://github.com/mech-lang/mech/actions/runs/52476336797/job/162340189877)
reported 63 passes, ten failures and two ignored. The ten names match the
[prior comparison](#ci-controls). This check did not re-establish their
individual causes. The [release tracker](https://github.com/mech-lang/mech/issues/1032)
keeps native qualification separate from language evidence.

The [distribution job at 49a40cb668](https://github.com/mech-lang/mech/actions/runs/52476336797/job/162340189338)
reported both module collisions. They reproduced locally. After moving
the files, `python3 scripts/check-rust-module-layout.py`,
`python3 scripts/check-production-resident-routing.py` and 14 associated
Python tests passed. `bash scripts/check-unsafe-boundaries.sh` still stops
at `hosts/gpu/build.rs`. The same command at `2c084ec712` printed the
same diagnostic and locations. The new coordinator path retains its
existing publication authority entry. No exception was added.

### Scaling record fields and exact products

At `cd1844f3e4` the [receiver tests](../../../src/runtime/tests/support/numeric_receivers.rs)
add four cases to [#1043](https://github.com/mech-lang/mech/issues/1043).
The direct and stored values occupy different lanes of the same record.
They can differ even though they come from the same live input.

* The binary64 value `0.010000000596046449` meters rounds directly to
  `0x3f800001` in binary32 centimeters. A binary64 centimeter store yields
  a halfway value, which rounds to `0x3f800000`. Both complex components
  preserve that distinction. A real argument gets a positive zero
  imaginary part. Exact centimeter components give
  `144115196665790475/144115188075855872` and `16777217/16777216`.
* The binary64 value `0.01` meters scales to a little over one centimeter.
  In the first lane an explicit binary64 centimeter store gives one.
  The second lane goes straight to an integer, where the fraction fails.
  Two failed attempts leave both earlier values at 25. The retry publishes
  two values of 50 and the old snapshot remains readable.
* Halving `2^-62` meters in rational arithmetic requires a denominator
  of `2^63`. Even a floating result declaration cannot rescue that
  multiplication. It fails at compilation for a known value and during
  the turn for a live one. Converting to centimeters before multiplying
  gives the representable `25/2^61`.
* Scaling `i64::MAX/100` meters gives exactly `i64::MAX` centimeters at
  an operand, return or call. Replacing the denominator with 50 fails
  after cancellation. An unproved implicit argument is rejected before
  invocation. A checked binding can do the conversion on each turn.

These tests complete S-0263 and S-0552 together with the earlier
[conversion ledger](draft16-platform.csv). The five tests, including
`record_receivers_all_executors`, passed on the public source, artifact
and bytecode routes with both optimizer settings. The configurations
were interpreter, resident CPU, native JIT and Apple M3 Metal.
Selecting a numeric executor does not imply that a record construction
or rational conversion dispatched a device kernel.

```sh
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance -- --test-threads=1 --nocapture numeric_receivers record_receivers_all_executors
```

The revision adds 240 test lines and changes no production lines.
The follow-up `a2fbdb02fe` moves three files to resolve three Rust
module layout collisions and adds three module attributes. The layout
check and the explicit device-reader test passed. The 213 CLI checks
also passed on the earlier scheduling and IEEE code. The ledger audit
checked 567 rows across 83 revisions and all 12 progress tests passed.

### Admission of finite input values

Before [#1043](https://github.com/mech-lang/mech/issues/1043) revision
`8d9cff31ce`, a packet with an infinite binary32 value replaced an
earlier valid sample. A direct provider read returned infinity from a
binary32 matrix or from inside an enum nested in a tuple. The compiler
could report a generic nonfinite constant after planning an invalid
host default. A raw snapshot may still store the original bits.

`RuntimeHostInput::validate` now checks scalar values and all floating
matrix entries before either submission policy can alter the queue.
The compiler and coordinator apply the same check to detached inputs.
The existing provider registry and resident binding both check planned
and actual reads through `checked_resource_input`. Staged reads use the
same check. They reuse `ValueData::has_finite_components`, including
for dynamic and nested values. No provider is invoked to validate a
queued sample.

The [input controls](../../../src/runtime/src/runtime/program/tests/resource_input_schema.rs)
check both float widths and both components of complex values. A bad
sample cannot replace a queued pair of negative zero and the smallest
positive subnormal. The same rule holds for a table, enum, option,
record, tuple, matrix, set, map key or value, and dynamic payload.
A driverless read with either infinity or NaN dispatches no arithmetic
and sends nothing. A new read containing negative zero succeeds.
A consuming provider sees commit, three aborts and commit. The queue
keeps its original head on every abort. The IEEE option in
[#1075](https://github.com/mech-lang/mech/issues/1075) never relaxes
input admission. These checks complete S-0377.

### Stability across a failed resume

The [suspension tests](../../../src/runtime/tests/support/suspension.rs)
and [staged writer](../../../src/runtime/tests/support/scheduled_writes.rs)
at `d94ef4a68b` complete S-0830 for
[#1040](https://github.com/mech-lang/mech/issues/1040). Input 10
produces an argument of 11 and saves 12 in a continuation. Preparing
a resume at 2 gives 11.5. Aborting that candidate and trying both
signs of zero retains the old epoch, wakeup and result. At −2 the live
guard changes arms. The saved values still give 25, and the committed
resume consumes the wakeup. This exercises ordinary turn boundaries.
The durable journal still declines suspended frames.

In a separate writer, a saved callback reads the previous target while
the pending edit selects the next one. Two failed attempts leave the
counter, distance and sink unchanged. Retrying commits 3 and 10 m
and delivers `two`, `advanced`, `done`. The next successful turn uses
the replacement to reach 6 and 5 m and delivers `same`, `doubled`, `done`.
The subject and both guards are evaluated on the correct versions.

### Matching columns under a live callback

[The column control](../../../src/runtime/tests/support/scheduled_writes.rs)
at `5895f01f28` compares a three-by-one addition in meters to the same
binary64 addition without units. Each runs four turns through three
loaders with both optimizer settings. After the first successful turn
the replacement causes two overflows. The first staged line stays
private each time. The retry delivers both lines and publishes
`[9;12;0]`. All arithmetic counts, dispatches, readbacks and first
errors match within each executor. The test excludes elapsed times.

The interpreter evaluates three host lanes per success. Resident CPU,
Cranelift and Metal dispatch three lanes, in three kernels without
grouping and one with grouping. Only Metal reads back, once per
dispatch. See [standalone columns](#standalone-matching-unit-columns)
for the separate compact executable and instruction comparison.
This control extends [#1044](https://github.com/mech-lang/mech/issues/1044).

### Shared optional conversions and verification

`Scalars::store_optional_payload` used to create a separate lexical
binding and construct both match arms directly. At `e199fed06f` it
uses `SemanticBuilder::collection_binding` and `case_values`, shared
with ordinary matching and selectors. Only the present arm performs
the conversion. Absence uses the actual converted result schema.
The ordinary and linked paths both remove the temporary binding
after building the block. The checked row and option tests pass.
The retirement audit at `5895f01f28` still has three typed files and
14 references to review.

The [CI run](https://github.com/mech-lang/mech/actions/runs/52574012837)
exposed three static test failures after the arithmetic planner gained a
mode parameter. At `5dc80b9d60` the checker follows the new planner and
requires exactly one resolution. The added mutation tests detect
repeating or bypassing that decision. The type-system check and all
40 tests passed locally.

| Revision | Production added / removed | Tests added / removed | Other changes |
| --- | ---: | ---: | --- |
| `8d9cff31ce` | 52 / 0 | 379 / 0 | Input admission |
| `e199fed06f` | 86 / 106 | 0 / 0 | Shared optional conversion |
| `5dc80b9d60` | 0 / 0 | 18 / 2 | Architecture checker +10 / −3 |
| `d94ef4a68b` | 0 / 0 | 197 / 0 | Suspended guards and ordered delivery |
| `5895f01f28` | 0 / 0 | 104 / 0 | Live matching-unit columns |

The unfiltered engine run passed 1,242 tests. The runtime library
passed 910 tests with a manual profiler ignored. The graph suite passed
359 after correcting a malformed test program. The 18 targeted controls
and the separate column comparison passed on Apple M3. The counts
refer to the tested revisions and overlap across suites.

```sh
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test draft16_graph --no-fail-fast -- --test-threads=2 nonfinite_packets_cannot_replace_a_pending_sample public_reads_validate_every_real_and_complex_provider_lane nonfinite_provider_observations_never_reach_arithmetic_or_delivery nonfinite_reserved_samples_abort_before_arithmetic_and_recover nonfinite_host_packets numeric_receivers nested_provider_values_are_checked_before_public_read nonfinite_host_defaults_fail_before_live_input_projection exact_receivers_in_rows_and_options optional_payload
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --test draft16_graph -- --test-threads=2 retained_arguments_and_saved_payloads_survive_a_changing_resume_guard stable_ optional_ staged_lines_follow_the_match_subject_guard_and_saved_selector
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance -- --nocapture --test-threads=1 numeric_receivers record_receivers_all_executors nonfinite_ retained_arguments_and_saved_payloads suspended_resume_guard_all_executors staged_lines_follow_the_match_subject_guard_and_saved_selector live_float_edges exact_receivers_in_rows_and_options optional_inputs optional_rectangular_witnesses
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance -- --test-threads=1 --nocapture matching_unit_columns_share_dispatch_failure_and_retry
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_type_system
```

## Source and serialized clients

At `155173065b` and `0ec6613d8e`,
`source_and_serialized_exports_produce_the_same_checked_turn` checks
a relay, its separately compiled forwarding client and a caller. For
one build each consumer takes its supplier's interface directly. For
the other it takes an encoded and decoded copy. Each build links the
implementations only after the clients have checked. Both supply
the same host and participant contracts to the artifact compiler.

* Both builds reject the same four clients with identical diagnostics.
  A client moves the same encoder twice, passes an integer as text,
  adds seconds to meters or supplies a read-only argument source to
  a writer.
* At each optimization setting the two valid builds produce identical
  bytecode. Loading each copy initializes progress to the binary64
  representation of 0.39624 m from 1.3 ft. Rounding the open literal
  to binary64 feet first would change the result by one bit.
* Selecting `increment` makes the distance odd. Both attempts fail
  at division after staging two effects. Selecting `unchanged` allows
  preparation. Revoking the write grant there aborts the reservation.
  All three failures retain one encoder at position 7 and distance
  10. No line reaches the receiver.
* Restoring the grant lets the same turn advance to position 8,
  distance 5 and progress increased by 0.5 m. It delivers `first`
  then `last`. The two provider event sequences compare equal.

This covers C-0653 for [#1044](https://github.com/mech-lang/mech/issues/1044).
The separate `separately_compiled_relay_preserves_authorization_and_participant_order`
control records authorization before and after preparation, across
source installation, the original artifact and decoded bytecode.

### Live collections and grouped expressions

At `a614f9cfd3`, a scalar function lifted over a matrix uses the same
collection binding, block numbering, capture calculation and finalization
as an ordinary comprehension. This fixes an
[#1075](https://github.com/mech-lang/mech/issues/1075) discrepancy.
With IEEE intermediates, lifting `1.0 / (1.0 / n)` over a row containing
negative zero failed for an expression body and succeeded for a pattern
arm. Now both forms yield `[1.0, -0.0]` on that turn. Checked division
still fails. Yielding the inner reciprocal itself fails under both
policies. The finite boundary applies to every lane.

The same change shares the table cell and root lookup for a field
and an index. `identity(raw)[2].distance` and `pair.1[2].distance`
used to fail where selecting the column first succeeded. The two
receivers read 60.96 m and then 91.44 m after the update. Rectangular
gathers use the existing matrix lift. The controls distinguish 2 × 3
and 3 × 2 with six elements, an empty selection and a bad last index.
The previous publication survives failure and retry.

At `71059a9a2f` the parser checks whether a grouped value continues
through an infix operator before committing to a tuple pattern.
Previously a state machine result containing `(seed + copy) / signal`
left the division unparsed. The parser regression checks streamed
input, bounded parsing and tuple controls. The suspended computation
uses that expression on resume.

At `ce0af07302` the declared axes of a tuple are preserved when
checking an optional argument. This alone left a reproducible
`InvalidOutput` at activation. The wrapper used width zero even
with a present two-element matrix. Folded and live constructors now
use the enum payload shape calculation and enforce the same limits
on shape changes. The centimeter row in the present tuple changes from
`[100, 200]` to `[300, 400, 500]`, with the earlier snapshot intact.
The absent control stays absent across the same edit.

### Shared document planning

Before `a70dfaec4f`, an inline interactive document lost the selected
prefix result that a rooted compilation retained. Both paths now use
`compile_canonical_graph_document` and `finish_source_artifact`.
The duplicate `lower_document_graph` implementation is gone. Both
interactive products publish the captured 41 and final 42 after
loading bytecode. The ordinary document exposes no captured result.
A detached import fails before the first provider plan or read.

At `10a10ffb4b` the maps for units, opaque outputs and callback
selectors are private. Crate-local readers borrow them. The artifact
checker now tests both document entry points and verifies all three
maps contribute to the program revision. No public query or encoding
changed. The artifact check and 26 tests passed.

The retirement audit still reports 13 references and three files
totaling 4,122 lines at this revision. The common document traversal
still selects a type environment. Checked calls, aggregates and
scalar operations still have separate lowering code. Full compiler
consolidation remains open in [#1034](https://github.com/mech-lang/mech/issues/1034).

| Revision | Production added / removed | Tests added / removed | Other changes |
| --- | ---: | ---: | --- |
| `155173065b` | 0 / 0 | 124 / 9 | Direct and serialized interfaces |
| `a614f9cfd3` | 141 / 253 | 67 / 0 | Places, lifts and gathers |
| `71059a9a2f` | 35 / 1 | 25 / 1 | Grouped state results |
| `ce0af07302` | 89 / 18 | 30 / 0 | Optional tuples |
| `0ec6613d8e` | 0 / 0 | 14 / 0 | Access and revocation |
| `a70dfaec4f` | 51 / 73 | 82 / 2 | Artifact checker +30 / −9 |
| `10a10ffb4b` | 27 / 15 | 22 / 3 | Checker and manifest +29 / −1 |

### Matching columns and live bounds

At `f22fb09830` the live comparison checks the resolved ports as well
as operation names. Both add inputs, the add output and both sides of
the finite guard are closed 3 × 1 binary64 matrices. No dimension
parameters remain. The saved artifact has the same node, binding and
contract tables as the original. A control node inserted in place of
an ordinary operation would fail the check.

For each executor and optimizer setting, the four-turn traces compare
equal across all three loaders and both unit choices. The test checks
accepted and rejected turn counts, first error, retained results,
staged prefix, delivered lines and numeric work. Without the write
grant the three loaders refuse the program before any delivery. A
missing requirements table is a decode error. See
[the live callback](#matching-columns-under-a-live-callback) for the
per-executor lane counts. The interpreter executes three host lanes.
Resident CPU, native JIT and Metal dispatch all three. Only Metal
records device readbacks.

Repeating the [standalone inspection](#standalone-matching-unit-columns)
with the CLI built from `10a10ffb4b` gave four identical results of
`3 1 5 7 9` and identical 179-line Apple arm64 kernel disassemblies.
Each contained one `fadd` and one `fadd.2d`. The closed executable
check and the live state test cover different targets. Compact
standalone code still refuses the retained initializer. The inspection
provides no timing measurements.

The same test commit adds 69 lines and removes 19, including the
index controls for C-0603. Both a local and a returned index require
one live upper-bound assertion in the original and decoded graph.
The read adds no second lexical assertion. When the index is 8 and
the current row shrinks from ten cells to five, the selected branch
changes the result from 8 to 0. That guard needs no additional lexical
assertion. Reusing evidence after writing a new row is a compile error.
The paired `dot` controls in C-0398 check zero assertions for a shared
width and one for independent widths. These observations cover lexical
checks. They do not remove bounds checks on physical selectors.

### Reproducing this comparison

The syntax run passed 614 checks. The first runtime run reached
`InvalidOutput` on the new tuple. With that correction, 911 library
checks, 52 constant-binding checks, 361 graph checks and 69 source
acceptance checks passed. One manual profiler is ignored. After the
artifact field changes, the five engine suites passed 1,280 tests and
the CLI passed 213. The four strengthened runtime comparisons passed
separately. Twelve focused conformance checks passed with Apple M3
Metal required, including both relay tests, lifted binary64 arithmetic,
optional tuples, restored state and the matching columns. The IEEE
test expects refusal on unsupported GPU operations.

Use the pinned toolchain and the [standalone recipe](#standalone-matching-unit-columns).
The following commands run the checks independently from the repository root.

```sh
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_TARGET_DIR="$PWD/target/graph-tests" MECH_REQUIRE_GPU=1
cargo test --offline --locked --target-dir target/browser-check82 -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast -- --test-threads=2
cargo test --target-dir target/browser-check82 --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --no-fail-fast -- --test-threads=2
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=2
cargo test --target-dir target/browser-check82 --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --test draft16_graph -- --test-threads=2 same_scale_columns_erase_units_at_the_arithmetic_boundary matching_unit_columns_share_dispatch_failure_and_retry indexing_a_changing_row_observes_the_checked_width selected_index_guards_depend_on_the_tested_axis
cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance -- --test-threads=1 source_and_serialized_exports_produce_the_same_checked_turn separately_compiled_relay_preserves_authorization_and_participant_order matching_unit_columns_share_dispatch_failure_and_retry table_receivers_preserve_column_conversions_across_calls_and_selections rectangular_witnesses_follow_the_selected_version suspended_resume_guard_all_executors ieee_matrix_arithmetic_checks_every_published_lane ieee_intermediates_all_executors optional_rectangular_witnesses_come_from_present_payloads indexing_a_changing_row_observes_the_checked_width selected_index_guards_depend_on_the_tested_axis retained_arguments_and_saved_payloads
python3 -B scripts/check-program-artifact-contract.py
python3 -B -m unittest discover -s scripts/tests -p 'test_check_program_artifact_contract.py'
python3 -B scripts/check-type-system.py
python3 -B scripts/check-rust-module-layout.py
```

### Terminal streams and provider views

The following program reproduced a checker discrepancy at `8171b18e8d`.

```mech
@stream := cli://stderr{:write(line), :write(text)}
@sink := @stream{:write(line)}
@sink/line <- "sent"
result<m_u32> := 1
```

With an unannotated result the program wrote one line. Adding the
meter annotation caused a compilation error before the send, reporting
that the provider had no schema for `line`. The same annotated program
worked for stdout.

At `d1e0ed48cc` the emitter's `terminal` lookup and the independent
output lists in `bind_view` and `check_protocol` are gone.
`effects::cli_output` supplies the identities of the two built-in
streams. Imports and URI declarations use the same default payload
rule. `ProviderAccess::request` constructs the requirement for an
observation, a consuming input, a send or an assignment from its
checked operation. It preserves the source key for linking. Only
the built-in sends map to the canonical terminal addresses. The
ordinary host's operation lookup remains separate.

The engine checks line and text on both streams with an import, a
short URI and the canonical URI. Each decoded requirement preserves
the stream, path, operation, send intent and delivery policy.
Assignment to a stream and implicit string inference for an unrelated
provider are rejected. The CLI checks 16 combinations of source
spelling, declaration and optimization policy. Checking emits nothing.
Running writes the selected line once, with no output on the other
stream. The production diff adds 79 lines and removes 75. Tests add
97 and remove one, including formatting of an earlier assertion.

At `9c500ad0fe` the recording clock in
`alias_views_are_checked_before_sharing_an_observation` checks both
orders and a sibling access with and without an unrelated meter
store. All 12 denied cases fail before the first plan or read.
The four legal runs each read `second` once and publish 22 from two
uses of 11. The two clock controls passed. This change adds 47 test
lines and removes 16.

These controls extend [#1009](https://github.com/mech-lang/mech/issues/1009)
and [#1038](https://github.com/mech-lang/mech/issues/1038).
The [#1034](https://github.com/mech-lang/mech/issues/1034) audit
still identifies 13 references and 4,097 lines across the three
typed files. The document-wide selection and separate operation
resolution on host-defined providers keep C-0603 partial.

Using the same environment as above, the compiler-only profile
passed 552 tests, the five engine suites passed 1,281 and the CLI
passed 214. The unfiltered runtime rerun passed 1,393 tests with
one manual profiler ignored. Run the profiles separately.

```sh
cargo test --offline --locked -p mech-engine --no-default-features --features full_compiler --lib --test memory_runtime --test canonical_source_semantics --no-fail-fast
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --no-fail-fast -- --test-threads=2
cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
cargo test --target-dir target/browser-check82 --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=2
cargo test --target-dir target/browser-check82 --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --test draft16_graph -- --test-threads=2 alias_views_are_checked_before_sharing_an_observation clock_samples_two_paths
```

### Field writeback and interactive results

At `58c2de7024` a projection and its writeback use the same selected
field. Before this change the two selector edges differed even for a
boolean field. The engine test compares them before constant
deduplication. Ordinary stores, checked table cells and ordered scatter
updates now carry the base version, selector edges and assignment
operation together through right-hand-side evaluation.

The two spellings `t[1].d` and `t.d[1]` share the table update control.
From a column of 10 and 6 integer meters, adding 100 centimeters and
halving the second distance publishes 11 and 3. Both subsequent attempts
fail on the fractional second distance. Neither attempt publishes the
first update or leaves staged effects. This passed from source, compiled
graph and bytecode on the resident CPU with optimizations off and on.

At `2d3527d241` the checked graph uses the configured root frontend.
Previously adding `distance<m> := 1` dropped the captured prefix result
from an interactive document. Both inline and rooted programs now
publish 41 for the captured prefix and 42 for the final expression
after decoding. Ordinary compilation of the same document still has
no capture. A private month in either position keeps its opaque identity
only on that output. The builder selects the last complete expression in
source order before the boundary.

The assignment change adds 99 production lines and removes 112.
The interactive change adds 42 and removes 17. Together they add 110
test lines and remove one. The retirement audit at `2d3527d241` still
finds 13 references for review. The three remaining files have 4,082
lines. C-0603 remains partial in [#1034](https://github.com/mech-lang/mech/issues/1034).

```sh
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib field_assignment_reuses_the_projection_selector
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --test draft16_graph checked_platform_composition
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib prefix
```

### Range verification and retained planning

These controls extend C-0603 in
[#1034](https://github.com/mech-lang/mech/issues/1034). The group stays partial.
At `fd017c2f9d`, removing the range decision passed verification. The checked
matrix emitter reselected inclusion from source text and repeated endpoint
promotion. A selected matrix update could also allocate a second ordinal
after preparing its read. These failures were visible before optimization.

At `1e7131ce81`, `Frame` records the range operation on `CheckedBinary`.
The verifier rejects missing decisions, mismatched terminals and invalid
ports before publication. `Scalars::aggregate` no longer chooses a terminal.
`emit_resolved_range` checks the endpoint representations, then owns extent
and graph construction for both callers. `document_assignment_selection`
normalizes a positive ordinal in the prepared inputs once. The read and
write have the same selector edge. Tests preserve signed relative indices,
live inputs, tuple ordinals and map keys. Four range tests and the selector
test passed.

The engine review suite also had two failures on the unchanged starting
revision. The assertions treated the last node as the producer of the
value. At `568ae2702b`, the tests check the scale ports of the complex
operations, the producer-to-guard edge where required, the published
schema and the decoded operations. Both controls passed under
`full_compiler`. This change affects only tests.

Before `cb0d624a2a`, the inline interactive planner lost the captured
result. Rooted planning rejected an unrelated unit declaration. Inline
products lost both transitive import hashes. Adding a unit elsewhere in
a document also made an unannotated host read fail with a missing schema.
The fixes share these responsibilities.

- `plan_interactive_document` now uses `compile_canonical_graph_document`.
  The separate call to the interactive frontend is gone. Both plans and
  both compilation products retain 41 at the prefix and 42 at the final
  expression through bytecode. A known module name cannot grant a file import.
- `admit_inline_source` checks raw input size. The canonical source and
  artifact compatibility methods delegate to their ordinary counterparts.
  `compile_document_parts` replaces the two inline artifact wrappers.
  `finish_source_artifact` carries the dependency map into `source_product`
  for both rooted and inline products. A changed or absent leaf invalidates
  a decoded bundle.
- `Module::bind_view` asks for a missing concrete read schema through
  `check_module_with_read_schemas`. The runtime uses the ordinary lexical
  occurrence and grant checks. It caches a validated representative by the
  complete request for write preflight. The provider sees one plan and no
  live read during inference. The first live value of 41 produces 42.
  A denied second path stops before either plan. Decoded schemas preserve
  f32, u64 and bool. An explicit and an inferred read together require two
  plans and no write preparation. Aggregate and wildcard payloads still
  need explicit evidence.

All seven targeted runtime tests passed. In the broader run at
`cee3abb94b`, 1,330 engine checks passed. The runtime passed 917 library,
49 configuration, 52 constant binding, 362 graph and 69 source acceptance
checks with one ignored profiler. The first build lacked the tracked
particle kernel in this sparse checkout. Including `hosts/gpu/fixtures`
restored the fixture without changing the test or its input.

For each row run
`git diff --numstat BASE HEAD`. The counts separate embedded tests.

| Base | Head | Production | Tests |
| --- | --- | ---: | ---: |
| `fd017c2f9d` | `1e7131ce81` | +85/−40 | +111/−0 |
| `1e7131ce81` | `568ae2702b` | +0/−0 | +131/−72 |
| `568ae2702b` | `cb0d624a2a` | +227/−120 | +246/−10 |

```sh
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$PWD/target/graph-tests"
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --no-fail-fast -- range_decisions_are_verified_before_emission checked_and_ordinary_ranges_keep_the_same_terminal_and_extent dynamic_range_peers_are_resolved_in_every_endpoint_position bare_ranges_use_unsigned_filter_context
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib -- matrix_assignment_shares_one_selector_with_its_read range_decisions_are_verified_before_emission checked_and_ordinary_ranges_keep_the_same_terminal_and_extent
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --test canonical_source_review -- shared_contracts_preserve_variadic c32_arithmetic_has_portable
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib -- inline_products_keep_transitive_imports_for_bundle_freshness resident_graph_checks_inline_imports_and_uses_the_retained_document_uri host_observation_schema_survives_an_unrelated_quantity interactive_plan_preserves inline_and_rooted_interactive host_observation --nocapture
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --no-fail-fast
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --no-fail-fast
git ls-tree -r --name-only 7e6bf7f6fa -- src/engine/src/source_semantics/ | grep '/typed_.*\.rs$'
python3 "$HANDOFF/landing/stack_audit.py" --retirement HEAD
```

The pinned inventory has seven files. At each of these revisions the audit
exited 1 with three old files and 13 references. At `cb0d624a2a` the three
files total 4,080 lines. `needs_type_environment` still selects a document
path, `lower_linked_types` still returns an optional program and the ordinary
and checked expression and call traversals still differ. Dependency, explicit
input, mixed and multi-root targets still need separate qualification.

### Pipeline calls and producer schema requests

The pipeline control for [#1034](https://github.com/mech-lang/mech/issues/1034)
reproduced a missing check with `4.0 |> math/div(_, 0.0)`. At `6868664b55`,
`apply_callable` uses `emit_checked_operation` after resolving the catalog
call. Its raw `emit_with_schema_draft` call is gone. Both positions reject
a known zero divisor before graph publication. With a live argument, the
direct and piped graphs use the same primitive and finite-result guard in
checked and IEEE modes. The engine rerun passed 1,331 tests. All 48
source review tests passed with resident execution enabled.

At `cb0d624a2a`, a read in an imported producer could request one schema
before `+> absent/{lost}` failed in the client. At `8d528d9ce8`,
`preflight_linked_imports` checks module and export availability across
the already resolved documents before the first producer request.
It uses the retained indices and the configured catalog without reloading
files. Missing direct and transitive modules, a private export and an unknown
catalog function now fail with zero requests. The valid import plans once.
There are no live reads in any case. Decoded interfaces still decide roles,
renames, signatures and constructor rights. This test covers availability
and leaves later declaration and context errors open for review.

| Base | Head | Production | Tests |
| --- | --- | ---: | ---: |
| `5ad8ba8306` | `6868664b55` | +3/−1 | +25/−0 |
| `3ea167da6b` | `8d528d9ce8` | +84/−1 | +46/−0 |
| `8d528d9ce8` | `89c17f56fe` | +4/−0 | 0 |

The source-only profile failed compilation under denied warnings because
`quantity_key_schema` was built without either caller. At `89c17f56fe`,
its feature conditions match the checked collection and resident quantity
modules. The physical encoding is unchanged. All 32 source-only review
tests passed afterwards. Each of the five build profiles below passed.

The runtime rerun including the producer control passed 918 library, 49
configuration, 52 constant binding, 362 graph and 69 source acceptance
tests. One profiler stayed ignored. Run `git diff --numstat BASE HEAD`
for each pair. The same retirement check still reports the three files
and 13 references. The remaining document selection and body traversal
work keeps C-0603 partial.

```sh
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --no-fail-fast
cargo test --locked --offline -p mech-engine --features full_compiler,full_source,serde,resident-artifact,mech-core/full --test canonical_source_review
cargo test --locked --offline -p mech-engine --no-default-features --features full_source --test canonical_source_review
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --no-fail-fast
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
```

### Calls, table rows and detached inputs

These are additional [#1034](https://github.com/mech-lang/mech/issues/1034)
controls for C-0603. The tests change one aspect of a program and compare
the observed result and failure phase.

* At `57442275e4`, retaining `picked := t[i]` failed at graph construction
  with `unsupported cell selection`. Both spellings of a direct cell worked.
  At `f68d416b6c`, `Scalars::resolve_cell` replaces `CellAddress` and
  `cell_address`. Reads use the ordinary field and value selectors. Stores
  use `document_assignment_selection`. Table conversion and record projection
  share `table_columns` and `select_table_cells`. The retained row and both
  direct spellings give the same values. Selecting row 3 twice leaves
  `[4, 5]` visible and zero effects staged. This covers row reads and
  individual cell updates. Whole-row stores remain separate.
* At `2d3af49bd8`, `Scalars::invoke` and unary receiver projection use
  `emit_resolved_catalog_call` to check the current declaration and contract
  against the selected overload. Only the linked call must also confirm
  its exact export. Replacing a catalog with an equivalent one succeeds.
  Altering its alias, parameter metadata or observation contract fails
  before publication. A missing export previously highlighted the entire
  definition. Its diagnostic now spans just `math/sqrt(a / 1<m>)`.
* At `4a9bf1eb64`, ordinary calls, named callbacks, folds and stages share
  `ResolvedDocumentCall` and `emit_document_call`. This removes
  `application_parameter_schema`, `document_call_plan`, `invoke_callback`,
  `invoke_document_call` and both `inline_document_function` entry points.
  The target retains its declaration and lexical scope. The declaration
  and the callback's public signature can differ. `ArgumentOrder::evaluate`
  also serves `Scalars::checked_call`. It evaluates expressions in source
  order before applying the parameter permutation. Previously
  `3.0 |> apply(next, _)` failed with a missing argument for the parenthesized
  callback signature. Both spellings now execute directly and in zero,
  fixed and computed counts. Context preflight includes stages. The mixed
  resource control plans one real observation for a forwarded view and
  zero for a missing explicit context.
* At `ae71843841`, `plan_document_inputs` replaces `canonical_planning_context`
  for static symbols and initialization. A pure document containing a meter
  declaration previously failed the artifact syntax gate on both surfaces.
  The checked collector now binds host values as unknowns and both graph
  builders share `external_definition` and `publish_input_defaults`. With
  a zero default, the live denominator 50 produces 0.5 after decoding.
  A static request for the implicit result used to erase a unit.
  `named_output` shares the precedence of lexical and synthesized names
  with compute projections. A lexical scalar named `result` remains
  selectable. `state_keys` replaces `state_units` and `private_states`.
  A discarded binding no longer prevents artifact construction, and a
  retained internal state keeps its identity after ordinal remapping.
  Checked input planning still rejects detached provider contexts,
  handlers and representations the host cannot express.
* At `f5e78c5e21`, `CatalogCall` and `emit_catalog_call` replace separate
  direct and pipeline binders. The old context scan and the second
  permutation in `invoke_source_call` are gone. The compiler used to
  report that `math/sub` had no named parameters in a pipeline.
  Both carrier positions now execute on three signal values after decoding.
  Unknown, duplicate, missing, excess and unavailable labels fail during
  binding with the same categories as direct calls.
* The [CLI job](https://github.com/mech-lang/mech/actions/runs/52610850409/job/162800548123)
  failed its inventory test before it could run the public CLI cases.
  At `b47f6d9344`, the inventory requires evidence for
  `managed_compiler_defaults_do_not_grant_launch_authority`. All nine
  inventory tests passed locally. This adds a required test to the
  existing checker. The separate public selection issue remains in
  [#1055](https://github.com/mech-lang/mech/issues/1055).

* At `299ce18ad2`, `admitted_import` retains exact and sibling requests
  separately by referrer for one compilation. Previously a miss during
  the initial walk could turn into a successful import during binding.
  Single and ordered roots now make one exact request and one sibling
  request before failing. A fresh compilation sees the new module.
  `compile_linked_resolved_roots` drops `detached_indexes`, its second
  `canonical_graph_imports` walk and the extra empty export maps.
  `canonical_graph_module_identity` reads the resolved edges used for
  binding. Different referrers still check for changes at a shared URI.
  The retained-source test now uses the real single-root snapshot path
  and the ordered path instead of making the second lookup succeed.

Each row records `git diff --numstat BASE HEAD`. The production column
includes the one change to CI tooling. The last row measures the final
difference including lines changed more than once during these commits.

| Base | Head | Production | Tests |
| --- | --- | ---: | ---: |
| `57442275e4` | `f68d416b6c` | +121/−84 | +42/−0 |
| `f68d416b6c` | `2d3af49bd8` | +100/−67 | +88/−1 |
| `2d3af49bd8` | `b47f6d9344` | +1/−0 | 0 |
| `b47f6d9344` | `4a9bf1eb64` | +274/−281 | +67/−1 |
| `4a9bf1eb64` | `ae71843841` | +384/−187 | +187/−0 |
| `ae71843841` | `f5e78c5e21` | +207/−249 | +22/−0 |
| `f5e78c5e21` | `299ce18ad2` | +63/−80 | +63/−11 |
| `57442275e4` | `299ce18ad2` | +1,112/−910 | +469/−13 |

At `f5e78c5e21`, the engine suite passed 1,337 tests. The separate source
reviews passed 48 with resident execution and 32 with source only.
All five engine feature checks from the previous section passed.
The runtime suite at `299ce18ad2` passed 1,546 tests, with one manual
timing profiler ignored. All 216 CLI tests passed. The test sets overlap.

```sh
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast
cargo test --locked --offline -p mech-engine --features full_compiler,full_source,serde,resident-artifact,mech-core/full --test canonical_source_review
cargo test --locked --offline -p mech-engine --no-default-features --features full_source --test canonical_source_review
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --no-fail-fast
cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
python3 -m unittest scripts.tests.test_canonical_cli_ci
python3 scripts/draft16_progress.py --check --audit-references
```

The retirement audit returned 1 at every checkpoint. The inventory at
`7e6bf7f6fa` is 4,754 lines. At `299ce18ad2` it covers 4,198 lines in
three files and 14 references, including the new state projection test.
`needs_type_environment` still selects checked lowering. Ordered and
detached dependencies still use `require_artifact_syntax`. The graph
builder for linked bodies still makes independent decisions about
expression emission, ownership and schedules. The new tests leave
C-0603 partial.

The earlier [hosted run on `57442275e4`](https://github.com/mech-lang/mech/actions/runs/52610850409)
also failed the same-binary controls with 63 passes, 10 failures
and two ignored tests. The [preceding run](https://github.com/mech-lang/mech/actions/runs/52594563059)
had the same 1,436 code generation policy hits and 29 overlong Windows
paths. The formatter reported 3,295 hunks across the same 356 files.
Hosted application checkout exceeded two minutes again. The static
summary inherited the architecture failure. The CLI inventory correction
above addresses one failure in that run. The remaining jobs still need
qualification on the accepted stack.

### Matrix receivers, tuple bindings and live observations

These tests cover [#1034](https://github.com/mech-lang/mech/issues/1034)
in group C-0603. At `204f395475`, inserting an unrelated meter declaration
could change which programs reached graph construction.

* At `0b81c7ab3e`, `Scalars::resolve_cell` replaces the matrix-only axis
  and gather arms of `aggregate`. Both use the original selector edge.
  `SemanticBuilder::gather_values` checks the actual axes before using
  a column slice. Previously a row could initialize a set via a temporary
  while direct assignment failed with `unsupported aggregate expression`.
  Row and gather now yield the same keys, first 1 and 2, then 1, 2 and 3.
* At `5a6bf1d67e`, `Scalars::producer` consumes binary and computed negation
  decisions before the receiver. It replaces `expression_in`, `comparison`,
  `numeric_ports`, `lower_binary`, `lower_comparison` and duplicate matrix
  dispatch. Ordinary arithmetic, linked expressions, comparisons and
  compound updates share `SemanticBuilder::emit_numeric_pair`. Comprehensions
  check their produced axes at the store. Direct addition, negation,
  comparison, ranges and comprehensions previously failed at the same
  aggregate gate. They now match a stored matrix with both optimization
  settings and after decoding. The verifier used to accept a missing
  computed negation decision. It now checks the occurrence, shape and
  result using the same `NumericKind::negated` as `Number::negate`.
* At `5badbff630`, `plan_document_inputs` drops its blanket refusal of
  checked resource contexts. The ordinary lexical grant walk now admits
  the reads. `checked_observation_schema` and `checked_observation_value`
  reuse one planned value per request. Selecting static dependencies
  before planning an explicitly typed read avoids a provider lookup
  for a discarded output. A default of 3 leaves the observation live
  only if a live expression uses it. With an offset of 2, decoded values
  are 42 and 9 for fresh samples of 40 and 7. Unit identity survives
  resource binding and decoding. An undeclared read, an import failure,
  a detached handler or an effectful write fails before inferred sampling.
* At `e7037f9219`, a retained tuple declaration no longer fails with
  `unsupported Platform node TupleDestructure`. The checker records
  one receiver per member. Verification rejects reordered sites even
  when the member types agree. Both members read one tuple edge, including
  in a local scope. Two disjoint affine members transfer once. A stale
  owner fails checking. The queue control prepares 7, 0 and 0 across
  three turns. Both failed attempts leave the output at 9 and the next
  queue item at 0.
* At `6a3b17af51`, `aggregate` passes a literal matrix through
  `store_member` as well. A direct literal previously failed while
  a stored literal succeeded. Both now produce the keys 1 and 2.
  The verifier also rejects an unresolved refinement substituted for
  a concrete negation input. The previous check looked through the wrapper.
* At `d2638c27ff`, `Statement::definitions` supplies machine locals,
  captured constants, event names and publication from the same list.
  `SemanticBuilder::tuple_member` supplies the positional selection
  for witnesses, conversions and declarations. `destructured_member`
  replaces separate host input allocation in `document_tuple_destructure`
  and the projection branch in `Scalars::tuple_bindings`. An ordinary
  tuple previously failed with `no default for requested compute input port`.
  Both forms derive 42 from a sample of 40. With a live input of 50,
  the sibling adds 3 and the decoded result is 53.

The counts below use `git diff --numstat BASE HEAD`. Tests include
the inline verifier tests. The last row compares the two endpoint trees.

| Base | Head | Production | Tests |
| --- | --- | ---: | ---: |
| `204f395475` | `0b81c7ab3e` | +57/−62 | +30/−0 |
| `0b81c7ab3e` | `5a6bf1d67e` | +163/−160 | +69/−0 |
| `5a6bf1d67e` | `5badbff630` | +249/−51 | +179/−1 |
| `5badbff630` | `e7037f9219` | +322/−32 | +122/−0 |
| `e7037f9219` | `6a3b17af51` | +4/−4 | +16/−2 |
| `6a3b17af51` | `d2638c27ff` | +118/−138 | +6/−0 |
| `204f395475` | `d2638c27ff` | +841/−375 | +420/−1 |

The core run passed 493 tests. At `d2638c27ff`, the engine passed 1,339
checks, the runtime passed 1,556 with one manual profiler ignored, and
the CLI passed 216. The separate source reviews passed 48 and 32 tests.
All five engine feature checks passed. These suites overlap.

```sh
cargo test --locked --offline -p mech-core --lib --features full,quantity-arithmetic
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --no-fail-fast
cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
cargo test --locked --offline -p mech-engine --features full_compiler,full_source,serde,resident-artifact,mech-core/full --test canonical_source_review
cargo test --locked --offline -p mech-engine --no-default-features --features full_source --test canonical_source_review
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
python3 scripts/draft16_progress.py --check --audit-references
```

The pinned seven files at `7e6bf7f6fa` contained 4,754 lines. The
retirement audit returned 1 after each commit. At `d2638c27ff` the
three remaining files contain 4,332 lines, up 134 since `204f395475`.
The 14 references include one test. `needs_type_environment` still
selects different checking paths. `require_artifact_syntax` and
`lower_linked_types` still gate some dependency and document paths.
`compile_checked_graph` still owns a second graph entry, and parts
of the scalar and aggregate emitters still select operations and
traversal independently. Detached host projections cannot run handlers
or write to providers. C-0603 remains partial.

On [the preceding hosted run](https://github.com/mech-lang/mech/actions/runs/52615294580)
at `204f395475`, the [native code generation check](https://github.com/mech-lang/mech/actions/runs/52615294580/job/162815961977)
flagged benchmark records and the process template. The [architecture job](https://github.com/mech-lang/mech/actions/runs/52615294580/job/162816134612)
failed its formatting check. The [Windows checkout](https://github.com/mech-lang/mech/actions/runs/52615294580/job/162816134694)
hit long fixture paths. The [hosted native checkout](https://github.com/mech-lang/mech/actions/runs/52615294580/job/162816135124)
exceeded two minutes. These results are separate from the local tests.

### Source import planning and ordered roots

These cases extend [#1034](https://github.com/mech-lang/mech/issues/1034)
in C-0603. They cover import order, named result receivers, lexical
scope across ordered files and observations before activation.

* At `12d66afa0c`, `canonical_document_requests` collects grants.
  `CanonicalDocumentRequests::plan` supplies samples in request order.
  The former combined `canonical_document_resources_with_read_planner`
  let detached planning sample a host before rejecting a conflicting
  name or a nonfinite input. `plan_document_inputs` now checks supplied
  values first. Ordinary and checked rejections both make zero requests.
* At `acf357e94f`, `Module::lower_function` retains named results
  in declaration order and `Kinds::resolve_signature_outputs` resolves
  all receivers with the parameter binders. The single-result
  `resolve_signature` delegates. Adding a meter declaration previously
  made the checker reject `FunctionOutArg` and `FunctionOutArgs`.
  Assigning the second output first now still yields `(8,true)`.
  Missing and duplicate outputs fail at compilation. The syntax
  `Function` keeps its first output and result fields. Rust callers
  constructing this public struct directly must also supply
  `additional_outputs`, empty for a single result.
* At `c87b11eefe`, `ProgramCompilerView::resolve_documents` replaces
  `collect_module_dependencies`, recursive `canonical_graph_imports`
  and the ordered loader's separate walk. It retains URI and content
  checks, source dependencies, module versions and dependency order.
  Mixed plans consume the same edges. Inline, rooted and ordered
  compilation use `compile_canonical_graph_document` and share
  `finish_source_artifact`. The optional program from `lower_linked_types`,
  the `allow_callable_linking` flag and the retry on
  `SourceFunctionLinkRequired` are gone. Importing data before a
  function previously planned a sample twice. Both orders now make
  one plan, zero live reads and retain two dependencies for one root.
  The linked checker checks grants before the first inferred sample.
  A denied path in the root or a sibling stops the earlier producer
  before it contacts the host. The graph step limit applies after
  binding live reads.
* At `9b039c3b96`, the final named read uses the completed frame.
  The single-output path no longer depends on observing a new binding.
  Returning the input itself yields 21 with and without a meter tag.
  The verifier previously accepted a swap of two identical kinds.
  A substituted single name and a reordered pair now fail at the
  final read before graph construction.
* At `eb6ebad4d9`, `Inliner::emit_documents` and `emit_body` replace
  the single-document emission loop for checked graphs. Ordered roots
  formerly rejected a quantity or a hidden function requiring a checked
  body. `check_ordered_module_with_read_schemas` passes earlier values
  in source order. Hidden functions retain their defining scope and
  decoded interfaces. `SemanticBuilder::publish_ordered_result` and
  `ordered_result_name` also serve ordinary files. A 3 m binding gives
  300 cm, while the imported function's own 5 m gives 500 cm. The
  second file tracks the first file's counter over two turns, yielding
  100 then 200 cm both directly and after decoding. A forward reference,
  an ambiguous enum or a dependency whose live work would be discarded
  fails during compilation.
* At `fed78bd4b6`, the artifact contract checker follows the resolver,
  grant checks, graph limits and finalization at their current owners.
  Nine stale checks and two failing tests led to 33 passing tests,
  including mutations that leave only comments or strings.
  At `d05813f66e`, the type-system checker follows
  `numeric_pair` through `CheckedOperation::resolve` and
  `emit_numeric_pair` to arithmetic, comparison and refinement.
  The prior direct-call expectation caused three local failures and
  failed [hosted mutation jobs](https://github.com/mech-lang/mech/actions/runs/52618759634).
  All 41 local tests now pass, including a second operand selection
  injected in the emitter.
* At `dd4e25a0f3`, `check_source_modules` reserves import names before
  allocating private root keys. Two distinct paths ending in `demo.mec`
  used to fail with `duplicate module demo`. Equal stems, invalid stems
  and a collision with an imported function's module now preserve the
  expected values through decoding. In interactive plans with a write,
  `validate_canonical_planning_candidate` used to pass zero to
  `preflight_canonical_artifact` after binding the reads. Passing the
  validated prefix from the graph instead brings two samples down to one
  for inline and rooted plans. Neither performs a live read.

`git diff --numstat BASE HEAD` covers Rust and the architecture
scripts. Test counts include the inline verifier test and the mutation
tests. The last row measures the whole range.

| Base | Head | Production and checks | Tests |
| --- | --- | ---: | ---: |
| `cde55b3a45` | `12d66afa0c` | +79/−39 | +40/−0 |
| `12d66afa0c` | `acf357e94f` | +141/−44 | +50/−0 |
| `acf357e94f` | `c87b11eefe` | +539/−580 | +67/−0 |
| `c87b11eefe` | `9b039c3b96` | +39/−24 | +43/−0 |
| `9b039c3b96` | `eb6ebad4d9` | +428/−132 | +248/−0 |
| `eb6ebad4d9` | `fed78bd4b6` | +200/−39 | +127/−35 |
| `fed78bd4b6` | `d05813f66e` | +10/−3 | +19/−0 |
| `d05813f66e` | `dd4e25a0f3` | +29/−13 | +65/−7 |
| `cde55b3a45` | `dd4e25a0f3` | +1,416/−825 | +652/−35 |

Local checks through `dd4e25a0f3` passed 493 core, 560 syntax, 1,340
engine, 1,568 runtime and 216 CLI tests. The manual source-admission
profiler was ignored. The runtime and CLI suites were repeated after
the last two fixes. Five engine and two runtime feature checks passed.
The reference audit checks test citations separately from execution.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --locked --offline -p mech-core -p mech-syntax --lib --features mech-core/full,mech-core/quantity-arithmetic,mech-syntax/full --no-fail-fast
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --no-fail-fast
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
```

The seven pinned files at `7e6bf7f6fa` contained 4,754 lines. The
retirement audit returned 1 at each checkpoint. The three remaining
files total 4,437 lines at `dd4e25a0f3`, up 105 since `cde55b3a45`.
Of 11 references, one is a test. `needs_type_environment` still
selects a checker based on document or import content. The detached
path uses that selection too. `require_artifact_syntax` still gates
mixed dependency snapshots. `compile_checked_graph` and
`compile_checked_roots` use the checked inliner. Ordinary files
retain a separate declaration and graph path. The scalar and aggregate
emitters still make some independent decisions.

Ordered checked files still have limits on handlers, provider contexts,
callbacks and presentation units. A requested root cannot depend on
a later root. Functions cannot capture a previous root's globals.
These restrictions and the remaining compiler split keep C-0603 partial.

### Value imports and declaration ranges

These tests extend [#1034](https://github.com/mech-lang/mech/issues/1034)
in group C-0603. At `f80f793b96` an unrelated `tag<m> := 1` in
a dependency or the importing file could prevent an otherwise valid
integer division from reaching graph construction.

* At `c6875bb5c5`, `Declarations::bind_values` and `bind_function`
  replace the independent local-name handling in `declare_units` and
  `Module::collect`. The first definition in `rate<u8> := 2` was
  reported as bytes 0..13 by the module checker. Both paths now report
  0..4. Checks cover both name spans, tuples and participating fences.
  `root_nodes` retains the distinction between executable members and
  declarations. Global bodies keep retained nodes through alias
  resolution. `Module::lower_statement` consumes each directly.
  Machine lowering no longer builds a one-element statement block.
* At `078a84265d`, `ResolvedDocuments::requires_source_linking`
  determines whether a dependency provides a body or type interface.
  `Declarations::visit_values` identifies value producers without
  interpreting a generic declaration as an absent value. A bracketed
  selector requires a kind. Ordinary and checked bodies share
  `publish_document_exports` for names, duplicates and output ordinals.
  The previous module path rejected `./data.mec` before checking
  `n<u32> := 5` followed by division by the exported `2u32`.
  The direct artifact, decoded artifact and interactive plan now
  produce `2u32` even with private quantities on both sides.
* `ProgramCompilerView::compile_projection` now takes inputs,
  static selections, dependency exports and single roots. It owns
  catalog selection and passes the selected bindings and read schemas
  to the frontend. `plan_document_inputs` and `lower_document_bindings`
  share this work. The previous checked host functions delegate to
  `compile_document_projection`. `DocumentUnit::entry_name` supplies
  the same root identity for linked and single files.
* The gate `require_artifact_syntax` and its loop in
  `mixed_dependency_imports` are gone. Direct and transitive snapshots
  now retain producer hashes. A private meter declaration leaves compute
  defaults at 2 and 3 and activation inputs at 4 and 6 respectively.
  A quantity named `value` cannot be transported as a bare f32.
  Publication rejects the export at its declaration before activation.
* An intermediate graph run failed 63 tests. Enum discovery had attempted
  to parse unrelated aliases, request planning had treated context
  parameters and queue operations as ordinary reads, and value selection
  had lost exported type declarations. Enum discovery now collects only
  enum declarations. A self-contained root requests additional read
  schemas on demand. The module checks its own explicit grants and
  retains the original take and send protocols. All 63 controls passed
  in a 110-test focused run and again in the full graph suite.

* At `078a84265d` the invalid selector `+> data/{missing}` caused
  one provider sample before failing. At `f177874398`,
  `ResolvedDocuments::declared_imports` uses `canonical_import_values`
  to validate export names and aliases across the graph first.
  `compile_linked_resolved_roots` no longer resolves each selection
  inside the observation loop. It consumes previously resolved names.
  `snapshot_imports` runs the same validation before materializing
  dependency values. Physical binding still checks the actual exports.
  Direct, nested and later-root errors now fail with zero planned reads
  and zero samples. The artifact contract and its mutation tests check
  that both paths retain this ordering.

The counts below use `git diff --numstat BASE HEAD -- src scripts`.
Tests include the Rust and Python test directories. The production
column includes the architecture checker. The last row compares the
two endpoints, so it excludes intermediate edits subsequently replaced.

| Base | Head | Production and checker | Tests |
| --- | --- | ---: | ---: |
| `f80f793b96` | `c6875bb5c5` | +142/−104 | +25/−0 |
| `c6875bb5c5` | `078a84265d` | +402/−174 | +147/−1 |
| `078a84265d` | `f177874398` | +52/−21 | +70/−0 |
| `f80f793b96` | `f177874398` | +595/−298 | +242/−1 |

Local checks passed 1,340 engine, 1,574 runtime and 216 CLI tests.
One manual source-admission profiler was ignored. The engine suite
covered `078a84265d`. The last change at `f177874398` touched the
runtime and artifact checker. The runtime and CLI suites passed again
on that code. Both architecture checks, 35 artifact and 41 type-system
mutation tests, five engine profiles and two runtime profiles passed.
The reference audit checks citations separately.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --no-fail-fast
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
```

The seven pinned files at `7e6bf7f6fa` totaled 4,754 lines. The
retirement audit returned 1 at each checkpoint. At `f177874398` three
files remain with 4,499 lines, up 62 since `f80f793b96`. Of eight
references, one is a test. `needs_type_environment` still chooses a
checker in `compile_projection` and `compile_canonical_graph_document`.
The latter handles linked interfaces and ordered roots. The checked
inliner and `compile_checked_graph` remain alongside ordinary graph
construction. Independent scalar, collection and call emission remains
in `typed_scalar.rs`, `typed_aggregates.rs` and `typed_calls.rs`.
Ordered checked roots still restrict handlers, provider contexts,
callbacks, presentation units, captures of earlier globals and imports
from later requested roots. C-0603 remains partial.

The [previous hosted run](https://github.com/mech-lang/mech/actions/runs/52622564512)
failed its public CLI inventory check. It selected 101 tests and
expected three. All 101 names match the expected list on the local
#1029 rehearsal at `63d62d9512`. The live parent still needs that
repair and a new qualification run.

### Ordered evidence and linked source identity

This series extends [#1034](https://github.com/mech-lang/mech/issues/1034)
and the intermediate arithmetic checks in
[#1075](https://github.com/mech-lang/mech/issues/1075). C-0603 remains
partial. The controls compare direct and decoded artifacts and use
`tag<m> := 1` or an equivalent private binding where the declarations
should have no effect.

#### Places and publication

* At `be4715fcd2`, `record.value += 2u32` could stop during checking
  with an invalid assignment target after adding the tag. At
  `e88ec3f9a4`, `Frame::update_cell` checks direct record destinations
  and both table cell spellings. It checks the receiver again after
  evaluating the right side. `Scalars::updated_value` addresses the
  field on the current version through `SemanticBuilder::addressed_field`.
  The sibling survives. Successive turns give 8, 10 and 12. A direct
  store gives 7. A meter plus 25 cm gives 1.25 m. A substituted field
  with the same kind used to pass verification and now fails.
* Exact field equality also rejected a valid two-column read under
  a declared wildcard width. At `e205caa0cb`, `Verify::field` checks
  the selected name against the retained selector and the result against
  the member. Reading a stored pair through either `[u32]:1,*` or
  `[u32]` yields `3u32`. A changed height or element kind and a narrowed
  write destination all fail before graph emission.
* Ordered checked documents previously rejected participating fences.
  A single document could lose its second output. At `8e25ddebd6`,
  `root_nodes` retains fence owners and output flags. The ordinary and
  checked paths both use `SemanticBuilder::publish_document_slot`.
  A pair of roots gives 4, 7, 3 and 7 including presentation outputs.
  A visible affine owner is rejected. Hidden results stay private,
  named and disabled fences stay outside the root, and a visible final
  result is published once.

#### Ordered state, effects and captures

* At `645824d467`, a requested root can use the existing observation
  and activation machinery. The blanket provider and handler rejection
  in `Module::collect` is gone. Both paths qualify inputs through
  `ordered_input_name`. `emit_documents` drops previous resource aliases
  at the root boundary. A later file inherits the sampled value. A new
  direct access needs its own grant. Live samples 41 and 9 yield 42
  and 10, with one plan and no live reads during compilation. Three
  ticks advance the earlier value through 1, 2 and 3 and the later
  result through 2, 3 and 4.
* `Program::ordered_dependencies` rejects a hidden handler or context
  instead of dropping it. Checking only the file asking for a schema
  still allowed an earlier file to plan once. At `11aa61d664`,
  `check_source_modules` checks every hidden ordered dependency through
  `DocumentUnit::require_declaration_dependency` before the first lookup.
  The first read now has zero provider plans and zero live samples
  for a later hidden handler, annotated view or inferred view.
* A later file carrying `~v<u64:1..=n>` previously failed verification
  with an unexpected interval. A subsequent assignment to `n` also
  exposed a missing evidence dependency. `Frame::with_live_globals`
  seeds the incoming versions for both handlers and ordered roots.
  The verifier checks the original predecessor's retained plans before
  local declarations. Deleting an inherited plan fails verification.
  Lowering the bound from 4 to 3 succeeds. Both attempts to lower it
  to 2 fail and leave 3 published.
* A named function previously reported an unknown `seed` from an
  earlier file. `ConstantSource` pairs a defining ordinal with a local
  statement. `Verified::constant_source` checks the producer before
  `Scalars::inline_body` replays its initializer in the defining module.
  This replaces replay by an index into the current module. The
  function converts 3 m to 300 cm. A tuple, a local constant and
  a separate hidden seed yield 1,100 cm. A mutable binding and an
  immutable alias of a live value are both denied.
* At `316de6407f`, each root retains one predecessor link and its
  ordinal. This removes the growing vector of all prior identities
  at every root. `Module::follows` checks name, instance identity and
  consecutive ordinals. Three roots requested in order z, a, middle
  yield 3, 5 and 800. Each defines a producer at local statement zero.

#### Source identity and arithmetic policy

A client could check `fixture/unsigned(12u64)` then supply
`fixture/unsigned(99u64)` with the same document id and revision.
At `72e5c69a0d`, `Module` retains the checked root for every entry.
`check_source_modules` has one call to `compile_checked_roots` for
single and ordered publication. Its independent call to
`compile_checked_graph` is gone. The public single-document methods
remain compatibility delegates. They do no type selection.
`Module::matches_source` accepts the same retained occurrence and
allows an identical reparse for a single module. A replacement snapshot,
a same-length edit and an incompatible intermediate float policy fail
before emission. Ordered roots still require their retained tree.

The first engine run also accepted a newly added mismatched-policy
control against the earlier library. At `78295e1b71`, `Program::link`
checks intermediate float policies on dependency edges before requesting
specializations. Both directions fail and both corrected clients link
without replacing the program. The interface encoding is unchanged.

#### Review boundaries

The table uses `git diff --numstat BASE HEAD -- src scripts`. Test
counts include the verifier's inline tests. Production includes the
architecture checker. The last row compares the endpoints.

| Base | Head | Production and checker | Tests |
| --- | --- | ---: | ---: |
| `be4715fcd2` | `e88ec3f9a4` | +109/−35 | +72/−0 |
| `e88ec3f9a4` | `8e25ddebd6` | +97/−51 | +131/−0 |
| `8e25ddebd6` | `645824d467` | +186/−57 | +260/−0 |
| `645824d467` | `8500c54d59` | +5/−4 | +0/−0 |
| `8500c54d59` | `e205caa0cb` | +68/−40 | +67/−28 |
| `e205caa0cb` | `72e5c69a0d` | +79/−66 | +54/−1 |
| `72e5c69a0d` | `316de6407f` | +46/−35 | +41/−0 |
| `316de6407f` | `11aa61d664` | +36/−8 | +8/−1 |
| `11aa61d664` | `78295e1b71` | +12/−2 | +32/−0 |
| `be4715fcd2` | `78295e1b71` | +553/−213 | +636/−1 |

#### Local checks

The final local runs at `78295e1b71` passed 1,345 engine, 1,587 runtime
and 216 CLI tests. The runtime skipped one manual source-admission
profiler. Both architecture checks, 76 mutation tests and seven feature
profiles passed. The reference audit covered 577 rows in completed
groups. All 18 controls on the ten new rows were checked separately
against their recorded revisions and execution logs.

The source-only profile repair passed 14 full-source catalog cases,
93 WASM tests and 56 scene tests. The browser release used the Rust
fallback for wasm-bindgen. Node validated the module and its project
exports before and after stripping debug names. These are local results.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --no-fail-fast
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
cargo +nightly-2026-03-03 run --locked --offline --manifest-path tests/fixtures/full-source-runtime/Cargo.toml
cargo test --locked --offline -p mech-wasm --no-default-features --features browser_project
cargo test --locked --offline -p mech-scene --all-features
out=$(mktemp -d)
wasm-pack build src/wasm --target web --out-dir "$out" --no-default-features --features browser_project --locked
python3 -B - "$out" <<'PY'
from pathlib import Path
import runpy,sys
tools=runpy.run_path("scripts/build-wasm.py")
pkg=Path(sys.argv[1])
glue=(pkg/"mech_wasm.js").read_text()
assert all(export in glue for export in tools["PROFILES"]["browser"][1])
tools["strip_debug_names"](pkg/"mech_wasm_bg.wasm")
PY
cd "$out" && node --input-type=module <<'JS'
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { initSync, WasmDocument, WasmProject } from './mech_wasm.js';
const code = readFileSync('mech_wasm_bg.wasm');
assert(WebAssembly.validate(code));
initSync({module: code});
assert.equal(typeof WasmDocument, 'function');
assert.equal(typeof WasmProject.validateStaticSources, 'function');
assert.equal(WasmProject.supportsServedDocumentProvenance(), true);
console.log('WebAssembly validated, loaded and verified project exports', code.byteLength);
JS
```

#### Hosted checks and remaining compiler work

The [previous hosted run](https://github.com/mech-lang/mech/actions/runs/52627017383)
checked merge `c69ba9b198` with base `2c084ec712` and head
`be4715fcd2`. Of 45 jobs, 31 passed, 13 failed including three
summary jobs, and one was skipped. The native plan passed.
The full-source fixture, scene, browser standard and
WASM owner logs each reported the unused `planned` parameter at
`compiler.rs:1023` in builds without the compiler. This regression
came from the new projection API. At `8500c54d59` the optional cache
parameter is named `_planned` and the architecture check still
requires that exact cache at schema lookup. No lint was disabled.

The [same-binary job](https://github.com/mech-lang/mech/actions/runs/52627017383/job/162856092821)
passed 63, failed ten and ignored two. All ten names and individual
diagnostics or value pairs matched the
[earlier base](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607946)
after accounting for the compiler location moving from line 139 to
140. This comparison cannot establish a common cause. The public CLI
job selected 101 unique names and expected three. All 101 match the
local parent rehearsal at `63d62d9512`. Native codegen and static
formatting failed. Windows hit the path length limit and hosted native
checkout timed out at two minutes. These checks remain open.

The retirement audit returned 1 at each checkpoint. The pinned seven
files at `7e6bf7f6fa` contained 4,754 lines. At `78295e1b71` the
remaining three contain 4,572 lines, up 73 since `be4715fcd2`.
One of seven references is a test. `needs_type_environment` still
selects a checker in `compile_projection` and
`compile_canonical_graph_document`. The checked inliner remains.
Scalar, collection and call emission still have independent decisions
in `typed_scalar.rs`, `typed_aggregates.rs` and `typed_calls.rs`.
Ordered checked roots still restrict callback bindings, inline and
comment presentation, imports from later requested roots and live
evaluation of hidden dependencies. Direct record fields are covered.
Nested record updates still need separate verification.

### Reusing a checked source tree

At `497089da23`, a host could pair a tree parsed from `1 + 2` with
the backing text for `12u64`. The document id, revision, byte range
and text matched. Both inputs were five bytes long. The admission
check accepted the substitution. This reproduces acceptance of a
stale root. The test makes no claim that an incorrect value ran.

At `742fcb2210`, `Module::matches_source` allows a different tree
only for two clean parser roots in the single-document case.
`compile_checked_roots` still admits a host wrapper around the same
retained tree with identical bytes. It rejects both mixed pairs before
calling the graph builder, with or without optimizations. The fresh
clean parse and original source still pass. There was no additional
caller to migrate. The range adds five lines and removes four in
production, and adds 18 test lines. It extends the source control in
[#1034](https://github.com/mech-lang/mech/issues/1034).

The [commands above](#ordered-evidence-and-linked-source-identity)
passed 1,345 engine, 1,587 runtime and 216 CLI tests at the code
revision, with one manual profiler ignored. Both architecture checks,
76 mutation tests and seven feature checks passed. The ledger audit
checked 577 credited rows. The new partial row was cross-checked with
the source at `742fcb2210` and the engine log. The retirement audit
still found the same three files and seven references.

### Shared result checks and ordered presentation

[#1034](https://github.com/mech-lang/mech/issues/1034) tracks this change.
The baseline is `497089da23`. The source provenance check above is part
of this range. C-0603 remains partial.

#### Callback scope

At `9df6195134`, `Module::collect` no longer rejects an entire requested
document containing a function binding. `Module::ordered_root` retains
the previous data values and interval witnesses. Callable aliases still
belong to the defining file. `emit_documents` drops the alias and its
write handle on entry to the next file. The original selector keeps
its call and replacement contracts. The earlier compiler stopped with
“ordered roots cannot publish a callback binding” for an ordinary use.

A saved function produces 41 and the next file computes 42. Both
function names are inaccessible there. Publishing the callable itself
fails. Selecting a replacement in the first file succeeds and selecting
one from the second fails. The next turn gives 400 after an initial
300. Both direct and reloaded artifacts pass.

#### Inline results, comments and versions

At `40cddcaa22`, `collect_checked_module` accepts inline expressions
and comments. Previously, ordered documents stopped at the presentation
check and a single document stopped at `EvalInlineMechCode`. The
collector reuses `inline_dependencies` and `ready_inlines` from ordinary
document processing. The checked expression enters normal evaluation,
and `publish_document_slot` keeps its presentation owner and unit key.

The first attempt read 13 where the expression should have observed 3.
The reader waits for a later declaration while a preceding variable
changes. `InlineSite` records where to capture each overwritten value.
The checker and graph builder use `Module::inline_capture_points` to
read the same version. Local and inherited counters now produce 3
initially and 13 on the next turn. A second ordinary expression could
also publish 4 ahead of 3 because it was ready first. Ordinary roots
now share the single-file source order. The checked path records each
slot by source position.

Two comments read the same preceding answer and show 8 and 9 while
the document retains 7. Missing answers and attempts to copy an
affine owner through `ans` fail. Adding a duration to a length fails
during checking. Capturing an earlier dependent interval across
an intervening write still needs the earlier witness and is refused.

#### Match results

A function returning `[f64]:1,*` chose between two and three columns.
`Scalars::match_result` used the last arm's physical schema, leading
to “guard or arm yield schema mismatch” during artifact construction.
At `9f7bec1971`, the independent control block loop is gone.
`SemanticBuilder::guarded_case_values` builds the selected blocks,
including guard and payload bindings. Provider expressions still
supply the already guarded edges, preserving the prefix of failed
guards and the exclusive effects of successful arms.

`lower_match_expression_inner` and the selected blocks both call
`join_arm_result`. It compares finalized schemas, preserves terminal
recursion and retains the existing rule for computed extents.
An open matrix result can accept differing axes only under the
declared constraints. `reify_selected_result` gives every returning
arm the same physical result schema. The architecture check follows
both callers, checks canonicalization and requires both conversions.
Mutation tests remove the common check in either caller and remove
the admission checks and conversions for either arm.

The first shared implementation compiled, then activation failed
with `UnsupportedLayout`. A fixed dense row can feed a snapshot with
a free axis. `bind_conversion` now resolves both physical extents
against that target and requires the closed body to equal the source.
`execute_kind_conversion` reuses the snapshot materialization budget
in `preflight_boxed_conversion`, formerly `preflight_present_option`.
The estimate includes the resolved shape parameters. Live snapshot
inputs still use their existing per-turn validation.

Both orders of the row arms work. A separate 2×3 to 3×2 transition
checks both coordinates and every value even though the cell count
is unchanged. These controls run with and without an unrelated unit,
with optimizations off and on, from source, artifact and bytecode.
The schema predicate also rejects a changed height, rank, element,
shared extent, bound or lifetime.

#### Change sizes and remaining decisions

`git diff --numstat BASE HEAD -- src scripts` counts the architecture
checker with production and inline test modules with tests. The last
row compares the endpoints. `52cfa2458c` only adds documentation.

| Base | Head | Production and checker | Tests |
| --- | --- | ---: | ---: |
| `497089da23` | `742fcb2210` | +5/−4 | +18/−0 |
| `52cfa2458c` | `9df6195134` | +28/−9 | +77/−0 |
| `9df6195134` | `40cddcaa22` | +361/−81 | +175/−0 |
| `40cddcaa22` | `9f7bec1971` | +297/−192 | +107/−12 |
| `497089da23` | `9f7bec1971` | +691/−286 | +377/−12 |

At each checkpoint the retirement audit returned 1. Three of the
seven files pinned at `7e6bf7f6fa` remain. They contain 4,622 lines
compared with the original seven files' 4,754. The seven references
include one compatibility test. `compile_projection` and
`compile_canonical_graph_document` still use `needs_type_environment`.
The checked inliner still has separate expression, aggregate and
call decisions. Ordered imports from later requested files and hidden
dependencies that require their own turn remain restricted.

#### Verification at 9f7bec1971

The engine passed 1,346 tests. The runtime passed 1,698 including
389 graph tests and the three extra document suites. The runtime
ignored one manual source-admission profiler. The CLI passed 216 tests.
Both architecture checks, 78 mutation tests and seven feature builds
passed. The reference audit checked 577 rows in complete groups. The
eight new partial rows have 11 distinct controls. Each name was checked
against the cited revision and the successful execution logs.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --no-fail-fast
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
```

The [hosted run for the starting revision](https://github.com/mech-lang/mech/actions/runs/52631950220)
passed all four profiles that had failed on the unused parameter.
The [full-source fixture](https://github.com/mech-lang/mech/actions/runs/52631950220/job/162872388145),
[browser canary](https://github.com/mech-lang/mech/actions/runs/52631950220/job/162872388265),
[WASM](https://github.com/mech-lang/mech/actions/runs/52631950220/job/162872388802)
and [scene](https://github.com/mech-lang/mech/actions/runs/52631950220/job/162872388896)
jobs all succeeded. The [hosted native job](https://github.com/mech-lang/mech/actions/runs/52631950220/job/162872388372)
timed out at checkout after two minutes. The Windows path limit
and native codegen guard also failed. The workflows, guard scripts
and PolyBench fixtures match the live parent at `2c084ec712`.
The local parent rehearsal includes checkout changes at `202e6538fb`
and the disassembly fix at `957f832403`. Both still need hosted
verification. Repository formatting failed, including files changed
on this branch. Two static jobs were cancelled. These hosted results
apply only to `497089da23`.

### Dormant handlers and dependent row generators

This part of [#1034](https://github.com/mech-lang/mech/issues/1034)
starts at `4f0a9e847a`. In a pair of value dependencies the only
difference was the private declaration `tag<m> := 1`. It made the
compiler reject an otherwise valid export with a tick handler. With
two row generators it failed at the second generator. Both failures
preceded artifact construction.

#### Importing an initial value

At `224b9c3bba`, `Module::collect` no longer rejects every handler when
planning reads are present. `CanonicalSourceFrontend::collect_checked_module`
knows whether it is planning explicit host inputs or taking the
initial value of a dependency. It rejects a detached host handler
before requesting schemas from the provider. A value dependency
checks the body and uses the initial snapshot. A tick and a true
trigger both leave the exported 7 unchanged through another turn in
the importing program, with the original and decoded artifacts.
A bad update in that dormant handler still fails during checking.

#### Checking and emitting a product

At `c0eaa6330d`, `Module::resolve_operand` retains the ordered generators
and an optional final predicate. The old single source in
`CheckedIteration` is gone. The checker binds each item before
checking the next source. `CheckedIteration::fixed_product` multiplies
known extents without enumerating a product. A filter or an unknown
axis keeps a live width. The language oracle can traverse dependent
sources with concrete values in tests. The runtime charges the
ordinary collection budget.

The first source was outside the write check. An external write
there passed the checker even though a write in the result was
forbidden. Its effects now join the body for that check. Writes in
either source and repeated transfers of an outer owner are rejected.
The verifier initially missed a corrupted element when two inputs
had different names. `Frame::element` and `Verify::expr` now use
`element_kind` for the relationship between each collection and
its binding. Six mutations of the source count, collection, element,
name, item and total width stop at the comprehension before emission.

The aggregate emitter dropped its only call to `Scalars::iteration`
and removed that single-source helper. `SemanticBuilder::resolved_row` accepts a sequence of events.
The outer source is evaluated once. `row_generator` puts later
sources inside the lexical scope of the preceding bindings.
`collection_bind_pattern` creates local identities for both paths.
`constant_yields` replaces the two fixed-width calculations in the
builder. `matrix_schema` and `finish_collection` own the physical
shape, captures, filtering and publication.

Crossing [1, 2] with itself gives [11, 12, 21, 22] for
`10 * x + y`. Constructing the second source from two copies of
`x` gives [11, 11, 22, 22]. Selecting `x < y` gives one column
and zero columns respectively. Direct and decoded results agree
with both optimization settings and both versions of the dependency.
Under a 16 step limit, crossing a four-cell input with itself fails
during planning. The same compiler returns 2 for a single cell
before and after that failure.

#### What still needs a common implementation

Two experiments in a separate checkout tested whether routing could
already be removed. At `4f0a9e847a`, sending every linked graph
through the checked path in `compile_canonical_graph_document`
gave 1,682 passes and 16 failures with the runtime command below.
Eleven rejected relative imports. One missed an exported value, one
lost the nominal collision diagnostic, two failed on graph search
declarations and one failed lexical integrity at activation after
a live mask change. Routing all exports through the checked path in
`compile_projection` exposed the handler refusal. That experiment
passed 1,699 runtime tests with the handler change, yet a separate
two-generator dependency still failed. Neither routing experiment
is included in the branch.

The checked row cases here cover distinct names in lexical order
and one optional trailing guard. Ordinary scheduling, repeated
patterns, interleaved filters, later requested imports and the
remaining expression, call and aggregate traversal still need
review. The pinned `7e6bf7f6fa` inventory has seven files and
4,754 lines. The retirement audit exits 1 with three files and
4,633 lines. Its seven references are the environment predicate,
its two runtime callers, the checked call wrapper and handoff,
the checked graph entry and a compatibility test. C-0603 remains
partial.

#### Counts and verification at c0eaa6330d

`git diff --numstat BASE HEAD -- src scripts` gives these totals.
Test counts include the inline test modules and the test-only
oracle and instrumentation blocks in `aggregate.rs`.

| Base | Head | Production | Tests |
| --- | --- | ---: | ---: |
| `4f0a9e847a` | `224b9c3bba` | +12/−3 | +43/−0 |
| `224b9c3bba` | `c0eaa6330d` | +432/−273 | +241/−23 |
| `4f0a9e847a` | `c0eaa6330d` | +444/−276 | +284/−23 |

The engine passed 1,349 tests, the runtime passed 1,701 and
the CLI passed 216. One manual runtime profiler was ignored.
The 389 graph tests took 124.04 seconds in total. Both architecture
checks, 78 mutation tests and seven feature profiles passed. The
reference audit checked 577 rows from 88 revisions in completed
groups. The five additional partial rows name six controls. All six
were located at their cited revisions and in the passing logs.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --no-fail-fast
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
git ls-tree -r --name-only 7e6bf7f6fa -- src/engine/src/source_semantics/ | grep '/typed_.*\.rs$'
python3 "$HANDOFF/landing/stack_audit.py" --retirement HEAD
```

In the [hosted run for the baseline](https://github.com/mech-lang/mech/actions/runs/52634854555)
the [same-binary policy tests](https://github.com/mech-lang/mech/actions/runs/52634854555/job/162882334141)
recorded 63 passes, ten failures and two ignored tests
([#1055](https://github.com/mech-lang/mech/issues/1055)).
[Formatting](https://github.com/mech-lang/mech/actions/runs/52634854555/job/162882333850)
failed before the architecture checks. The
[codegen guard](https://github.com/mech-lang/mech/actions/runs/52634854555/job/162882227279)
matched benchmark data and the thin-process template.
[Windows](https://github.com/mech-lang/mech/actions/runs/52634854555/job/162882333966)
hit the path limit. The
[hosted native job](https://github.com/mech-lang/mech/actions/runs/52634854555/job/162882334083)
timed out at checkout after two minutes. These results apply to
`4f0a9e847a`.

### Relative imports and live value exports

The [#1034](https://github.com/mech-lang/mech/issues/1034) work here
starts at `e7eb29ea25`. The previous experiment found 16 failures
when all linked sources used the checked path. Adding a private
`tag<m> := 1` to a small program made several of the same failures
reproducible on the normal path. The comparisons below keep the
provider, inputs and optimization setting fixed within each pair.

#### Open axes and fixed returns

At `31a35de81d`, `kind::parse::matrix` handles an entire `_` axis as
`Size::Any`. It previously passed that axis to `Size::parse`, which
rejected the identifier while resolving a row alias. An exported
`<[word]:1,_>` now retains the producer's u64 and fixed height.
Zero and three columns fit. Rank, height and element mismatches
fail, as do uses of the placeholder inside an expression or range.

At `f84d075436`, the checked aggregate emitter passes a fixed
one-row return width to `SemanticBuilder::resolved_row`. A known
yield count or indexed mask population still takes precedence.
Previously the filter slot was open in one graph and fixed in
the other. Shortening a mask at a tick failed with
`LexicalIntegrity` at a later assertion in the checked graph
and `InvalidShape` at the ordinary filter. Both slots are now
1 by 3. The shared `completed_matrix_shape` check rejects a
two-cell yield at activation with `InvalidShape` on both attempts
and keeps the committed [1, 2, 3]. The direct and decoded
artifacts agree with optimizations off and on. The parity test
no longer accepts a different failure for each path.

#### Retained file imports

At `b27f18e2ca`, `check_source_modules` stopped rejecting relative
paths without a module name. It uses the resolved target for
each declaration and the ordinary `canonical_import_values`
selector before provider planning. The compiler keeps separate
keys for files with identical stems. `check_resolved_module`
takes the named interfaces, file grants and scope. The existing
module entry points delegate to it. `Module::collect` consumes
the retained grants in source order and `Module::import_items`
binds the exported names for both kinds of import. A bare row
alias no longer needs a value constructor.

Namespace, item and wildcard imports of a helper with private
captures produce 10. Two referrers that each import a different
`./step.mec` produce 37 together. Choosing either file globally
would give 33 or 77. A private selector fails before any read
plan. The exported function plans once and uses current samples.

#### Dependency order and publication

At `ffb88a91ae`, an exported sensor value that previously failed
with `cannot export unknown value reading` carries its kind in
a read-only `Export::Value`. Interfaces with these entries use
version 18. Existing version 17 interfaces and the version 16
constructor compatibility rule remain in place. The interface
contains no body. A client cannot write the export or name a
private value. A mismatched producer fails at link time and
changing the checked origin to a private name fails verification
before graph emission. The owned-value and obsolete-version
controls also fail as required.

`check_source_modules` now follows the retained dependency order
instead of requiring earlier requests to be the only producers.
`compile_checked_roots` delegates to `compile_resolved_sources`.
`emit_checked_graph` selects the transitive live producers and
checks the order before emission. `emit_documents` shares pending
values by producer identity, isolates each hidden environment and
publishes only the requested roots in caller order. Importing
one live value directly and through another file makes one plan
and performs one read per turn. Samples 21 and 4 produce 63 and
12. Requesting the producer second also publishes 21 and 4 in
the second slot. Both optimization modes and bytecode agree.

At `38baf70043`, a single linked root previously named its answer
`result` in one compiler path. Both paths now take the same
publication decision in `compile_canonical_graph_document`.
`check_source_modules` uses the request count separately for
dependency restrictions and interface encoding. A rooted program
publishes `answer` and its interactive plan keeps `result`.
A private alias was already rejected but the error only said
`unknown kind 'word'`. `Module::lower_statement` and the ordinary
annotation checks now share `SourceSemanticError::unsupported_kind`
and retain the detail. An alias collision still reports
`duplicate-kind-declaration`.

#### Remaining differences for linked programs

In a separate working copy at `38baf70043`, replace only the
compiler-enabled `let checked = linked && ...` condition in
`compile_canonical_graph_document` with `let checked = linked;`
and run the runtime command below. This reproduces the earlier
experiment at `4f0a9e847a`. The production branch still uses its
existing condition. Twelve of the original 16 failures now pass.
The experiment gives 1,704 passes, four failures and one ignored
profiler. The four cases pass on the normal path.

| First failing operation | Work that remains |
| --- | --- |
| Bare `secret` in an ordered root | Preserve a free source input through `SemanticBuilder::variable` and the checked host input environment. The hidden module's private 200 must stay inaccessible. The earlier root's seed 41 still produces 42 with the public import. |
| `@scene/points <- [value; value]` in the valid retry | Infer the unannotated write schema at the checked write as `emit_resource_write` does. Keep provider preflight, explicit contracts and zero effects on rejection. Compare the retry with a fresh compiler. |
| `edge-index.mec` line 55 | Share lazy match lowering in `group-start` so the first element never reads index zero. Tuple bindings in the following set and matrix expressions also need coverage. |
| `graph/search/a-star.mec` line 65 | Share set comprehension traversal for the selected batch. Later steps interleave generators, definitions and predicates. |

These are the first failures reached by this experiment. Passing
these cases alone would leave other work under C-0603. The
retirement audit still exits 1. The pinned inventory at
`7e6bf7f6fa` has seven files and 4,754 lines. The current three
files contain 4,772 lines, including the new dependency traversal.
The seven references are the environment predicate, two runtime
callers, the checked call wrapper and its handoff, the checked
graph entry and a compatibility test. The two routing decisions
and the separate call, scalar and aggregate emitters remain.

#### Counts and verification at 38baf70043

These counts come from `git diff --numstat BASE HEAD -- src scripts`
with test paths and inline test hunks in `verify.rs` and
`comprehension.rs` counted as tests.

| Base | Head | Production | Tests |
| --- | --- | ---: | ---: |
| `e7eb29ea25` | `31a35de81d` | +5/−1 | +22/−0 |
| `31a35de81d` | `f84d075436` | +16/−2 | +60/−10 |
| `f84d075436` | `b27f18e2ca` | +184/−44 | +233/−0 |
| `b27f18e2ca` | `ffb88a91ae` | +268/−47 | +135/−2 |
| `ffb88a91ae` | `38baf70043` | +53/−23 | +39/−7 |
| `e7eb29ea25` | `38baf70043` | +525/−116 | +484/−14 |

The core suite passed 494 tests at `31a35de81d`. No subsequent
change in this series touched core. At `38baf70043`, the engine
passed 1,350 tests, runtime passed 1,708 and the CLI passed 216.
One manual profiler was ignored. All 390 graph tests passed in
173.39 seconds in the normal run and 180.33 seconds in the
experiment. These concurrent runs establish correctness only.
Both architecture checks, 78 mutation tests and seven feature
profiles passed. The audit verified 577 rows from 88 revisions in
completed groups. The eight new partial rows name nine tests,
each located separately in its cited revision and passing log.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --locked --offline -p mech-core --features full --lib
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --no-fail-fast
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
git ls-tree -r --name-only 7e6bf7f6fa -- src/engine/src/source_semantics/ | grep '/typed_.*\.rs$'
python3 "$HANDOFF/landing/stack_audit.py" --retirement HEAD
```

The [hosted run at e7eb29ea25](https://github.com/mech-lang/mech/actions/runs/52638209868)
reported ten failed, 63 passed and two ignored
[same-binary checks](https://github.com/mech-lang/mech/actions/runs/52638209868/job/162893459274)
([#1055](https://github.com/mech-lang/mech/issues/1055)). The
[public native CLI job](https://github.com/mech-lang/mech/actions/runs/52638209868/job/162893459094)
expected three tests. Its 101 selected names exactly match the
parent rehearsal at `63d62d9512`. The
[format check](https://github.com/mech-lang/mech/actions/runs/52638209868/job/162893458627)
blocked the static architecture job and its summary. The
[codegen guard](https://github.com/mech-lang/mech/actions/runs/52638209868/job/162893340060),
[Windows checkout](https://github.com/mech-lang/mech/actions/runs/52638209868/job/162893458797)
and [hosted native checkout](https://github.com/mech-lang/mech/actions/runs/52638209868/job/162893458999)
also failed. The last two hit a path limit and a two-minute
timeout respectively. Those results are for the preceding revision.

### Write schemas and free inputs in ordered roots

The [#1034](https://github.com/mech-lang/mech/issues/1034) work here
starts at `3da096e1c6`. Two of the four differences in the linked
source experiment also reproduced on the normal path with the
same private declaration `tag<m> := 1` in the first requested file.
The compilation of the valid scene retry stopped at the context
declaration. The second program rejected an unqualified free
input at its addition. Neither reached graph activation.

#### Checking concrete writes

At `083241ec76`, `Access::for_path` took over clause selection
from `context_inputs::operation`, `Module::bind_view` and
`Frame::access`. It picks the most specific clause of the
requested protocol. This removed the first-match loops, including
the alias loop that synthesized a clause before testing it.
A wildcard cannot erase a narrower unit requirement by being
listed first. A read cannot become a take. `Access::covers`
still compares exact payloads in signatures and grants.

For a host-checked write with no declared payload, `bind_view`
keeps the view open until the concrete send or assignment.
`Frame::statement` checks the value once, applies an explicit
destination if present and records the resulting kind in the
action. It rejects a transfer of an affine value. `Frame::access`
no longer adds an action before the payload check. A read or
take still needs a resolved reply. The runtime still has to
validate the provider contract before accepting the graph.

A mutation showed that changing a recorded payload could pass
`Program::verify_checked`. The emitter's private match in
`effect_site` is now `ProviderAccess::matches_port`. Both that
site and `Verify::block` use the provider, path, operation,
intent and kind. A missing kind or a change to bool fails at
the affected statement, including a tick writing the same path
as the top-level code. Each region needs its own evidence.
`finish_effects` also returns an error on a dormant write with
no payload.

The wider engine suite caught a regression. The standalone
module API accepted `other://cli/stderr` with an untyped write
despite having no host to check it. At `4a882230c3`,
`CanonicalSourceFrontend::check_module` checks completeness of
the returned views, including silent ones. The terminal alias
test passes. Explicit standalone payloads and the built-in CLI
schemas still work.

The invalid second root now has to report a missing selector.
Compiling the corrected root sends the two-row matrix through the
normal provider checks. The rejected attempt and the successful
retry perform zero reads, preparations or deliveries. The retry's
bytecode is identical to a fresh compiler's bytecode. In another
control, an unannotated panel view preserves its named sample
across assignment and send through both direct and narrowed aliases.

#### Ordered input slots

At `0bd7e5a9a7`, the list of binary operations in
`SemanticBuilder::resolve_declared_call_context` moved to
`infers_peer_input`. The ordinary call site and
`infers_peer_operand` share that predicate. The latter uses
`CheckedOperation` and `operator_name` for arithmetic and
comparison expressions in a requested root. `check_source_modules`
now uses `ModuleScope::Independent` for the hidden dependencies
that previously received `Ordered(None)`. A dependency cannot
borrow an earlier root or claim a host input through this path.
`Program::ordered_dependencies` checks its eligibility before
emission.

`Frame::free_operand` excludes declarations, even later ones,
existing bindings, captures, qualified names and provider paths.
For an eligible bare name, the check evaluates its peer once.
`bind_peer_input` uses the concrete representation, including a
numeric suffix, without treating a literal's singleton range as
the domain of future samples. The inferred slot is read-only.
Two unknown peers, a quantity that would require inferring a
unit and a free function capture are rejected. `Verify::module`
rejects changed and duplicated slots. The existing
`emit_body` and `input_for_name` consume the module's host
inputs.

The ordered-root tests use a dependency with a private
`secret := 200`. The earlier root still publishes 41 and
`seed + 1` produces 42. Supplying 20 and then 3 yields 21 and 4
for both `secret + 1` and `1 + secret`, just as for `outside`.
The same assertions run on the decoded artifact. A qualified
reference to the hidden value fails during compilation.

A sorted map reversed the input slots for `zeta` and `alpha`.
Preserving insertion order fixed separate statements but left
a second problem. At `0bd7e5a9a7`, the isolated experiment below
still allocated `alpha` first for `zeta + (alpha + 1)` and
`zeta + (1 + alpha)`. The inner expression established its type
first. At `2f91d7f833`, `free_operand` records each occurrence
before visiting its peer. `bind_peer_input` no longer allocates
slots. After checking, `Module::check` takes the first occurrence
of each name and reads its verified storage kind. Both examples
now allocate `zeta` then `alpha` with and without the private
quantity, as does `zeta + (alpha + (zeta + 1))`. Reusing the name
adds no third slot. The direct and decoded plans agree.

#### Isolated compiler comparison

In a separate copy of `0bd7e5a9a7`, change the compiler-enabled
condition in `compile_canonical_graph_document` to
`let checked = linked;` and run the runtime command below. The
normal and experimental runs selected identical test names.
The experimental run passed 1,706 with two failures and one
ignored manual profiler. The scene retry and the free input
now pass, leaving two of the original 16 differences at
`4f0a9e847a` and two of four at `38baf70043`. At `2f91d7f833`
the focused rerun of both corrected cases includes the nested
slot checks. The forcing change is confined to the separate copy.

Both remaining programs pass on the normal path. In the
experiment the first stops at the lazy match in
`edge-index.mec` line 55. The first element must never evaluate
the predecessor at index zero. The second stops at the filtered
set comprehension in `graph/search/a-star.mec` line 65.
Tuple patterns, interleaved steps and set generators need
coverage beyond those first failing nodes. The ordered peer rule
also leaves the general call and collection inference paths
separate.

A separate two-file probe on the unmodified compiler at
`2f91d7f833` reproduces these differences without forcing a route.
Use `seed := 41` in the first root, then repeat with
`tag<m> := 1` before it. Use the body of `group-start` from
`edge-index.mec` in the second root and call it with
`[3u64; 3u64]`, `1u64` and `3u64`. The untagged pair compiles.
The tagged pair rejects the match and, in isolation, the Boolean
disjunction. For `open := {1u64,2u64}`, selecting
`[item | item <- open]` or `{item | item <- open, item == 1u64}`
also compiles without the tag. With the tag the former requires
a matrix source and the latter rejects the set syntax. All four
differences occur before activation.

The retirement audit still exits 1. At `7e6bf7f6fa` seven files
had 4,754 lines. Three remain with 4,771 lines. The seven hits
are the environment predicate, two routing callers, the checked
call wrapper and its handoff, the checked graph entry and one
compatibility test. Separate scalar, aggregate and call emission
and both routing decisions remain under C-0603.

#### Counts and verification at 2f91d7f833

The counts use `git diff --numstat BASE HEAD -- src scripts`.
Test paths and inline test hunks in `verify.rs` and
`comprehension.rs` count as tests.

| Base | Head | Production | Tests |
| --- | --- | ---: | ---: |
| `3da096e1c6` | `083241ec76` | +102/−78 | +108/−12 |
| `083241ec76` | `4a882230c3` | +15/−3 | +18/−12 |
| `4a882230c3` | `0bd7e5a9a7` | +135/−41 | +105/−5 |
| `0bd7e5a9a7` | `2f91d7f833` | +27/−17 | +20/−10 |
| `3da096e1c6` | `2f91d7f833` | +262/−122 | +231/−19 |

Core passed 495 tests at `083241ec76`, the last core change.
At `2f91d7f833`, engine passed 1,353, runtime passed 1,708
and CLI passed 216. One manual profiler was ignored. The 390
graph checks took 115.78 seconds. Both architecture checks,
78 contract tests and seven feature profiles passed. The ledger
audit verified references for 577 completed-group rows from 88
revisions. The seven new partial rows cite eight distinct tests.
Each name was also checked at its cited revision and in the
passing logs.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --locked --offline -p mech-core --features full --lib
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --no-fail-fast
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
git ls-tree -r --name-only 7e6bf7f6fa -- src/engine/src/source_semantics/ | grep '/typed_.*\.rs$'
python3 "$HANDOFF/landing/stack_audit.py" --retirement HEAD
```

The [preceding run at 3da096e1c6](https://github.com/mech-lang/mech/actions/runs/52642690193)
recorded 63 passes, ten failures and two ignored tests in the
[same-binary job](https://github.com/mech-lang/mech/actions/runs/52642690193/job/162908512270)
([#1055](https://github.com/mech-lang/mech/issues/1055)). The
[public native CLI check](https://github.com/mech-lang/mech/actions/runs/52642690193/job/162908512565)
expected three tests and selected exactly the 101 names from
the parent rehearsal at `63d62d9512`. The
[static checks](https://github.com/mech-lang/mech/actions/runs/52642690193/job/162908511603)
stopped at formatting and the
[native codegen check](https://github.com/mech-lang/mech/actions/runs/52642690193/job/162908380326)
reported fixture and process changes. The
[Windows checkout](https://github.com/mech-lang/mech/actions/runs/52642690193/job/162908511551)
hit a path limit. A
[hosted native checkout](https://github.com/mech-lang/mech/actions/runs/52642690193/job/162908512171)
exceeded two minutes. These results predate this set of changes.

### Graph search and checked collection order

The two remaining differences in the earlier linked-root experiment
also occur without changing the runtime. Start with the programs in
`standard_graph_search_uses_unique_neighbors_and_reachable_distances`
and `resident_weighted_search_preserves_imported_row_widths`. Place
`tag<m> := 1` immediately after the import in the requesting root.
Leave the standard library modules unchanged. The original programs
return true. The added declaration selects the other checker and
does not participate in the computation.

The following controls extend [#1034](https://github.com/mech-lang/mech/issues/1034)
on [#1030](https://github.com/mech-lang/mech/pull/1030). The changes
are measured from `d57fce6d7f`. They leave the group C-0603 open.

#### Reading sets and selecting an arm

At `d57fce6d7f` the first rejected constructs in the graph examples
included a guarded result at `edge-index.mec` line 55 and a filtered
set at `graph/search/a-star.mec` line 65. Smaller paired sources
isolated the operator, expression, pattern and source decisions.
A set used as a generator failed the matrix-only source check.
A filtered set result stopped during operand construction.

* `7aa3de4b83` replaces the row-only calls to `row_generator` and
  `resolved_row` with `resolved_generator` and `resolved_collection`.
  `SemanticBuilder::generator_element` and `set_yield_schema` now serve
  ordinary and checked loops. Both use `finish_collection`. The
  checked result distinguishes a set from a row. The resident loop
  orders keys and removes duplicates. A source with keys 2 and 1
  yields the row [1 2]. Filtering can leave one key or none.
  Changing the recorded set result to a row fails verification.
* `30fc161f4d` replaces `set_operator` with `catalog_operator` and
  factors `logic_operator` out of `emit_catalog_operator`. The
  operand builder sends negation and logical expressions through
  `Expr::Call`. `Frame::call_with_receiver` evaluates each input once.
  A word peer supplies the representation for a bare integer.
  Boolean, word and mixed operands have distinct outcomes.
* `230293135f` replaces the inline arm conversion in
  `Module::lower_function` with `lower_arm`. Function and expression
  matches share `Frame::match_arms`, `Verify::arms` and the graph
  builder's `match_result`. Only the first successful arm supplies
  the result. The comparison of adjacent entries is unreachable
  at either endpoint. The ordered-root regression previously
  failed at `Expression` with the extra declaration.
* `455555d499` removes the synthetic export from
  `CatalogScope::operator`. A standalone symbolic operation can
  defer its binding. A configured source keeps the chosen export.
  `CatalogBinding::resolve` checks the installed operation before
  `emit_resolved_catalog_call`. Substituting a deferred operation
  for a named export fails verification.
* `d4c487b4e8` preserves inferred host slots across arm restoration.
  The initial negative controls caught a changed result that
  passed verification and a lost input. `ArmExit` records each
  result, destination, guard and write bound. `Flow::sequence`
  separates a branch from the preceding effects. A bare integer
  can still take its peer's representation in either arm order.
  The maximum u64 survives and a decimal paired with u64 fails.
  A single open result admits widths 2 and 3 on different calls.

The first and last graph positions and both interior positions
produce true, false, true and true in order. With a live input
the sequence 0, 1, 1, 0 succeeds, fails twice at index 5 and
succeeds again. The output stays true on both failures.
The original and decoded artifacts agree with and without the tag.

#### Interleaved qualifiers and recursion

* `0e71d13c26` replaces the single-name binding in
  `resolved_generator` with the ordinary `collection_pattern` and
  `collection_tuple_pattern`. `GeneratorPattern` preserves field
  order. The catalog projects tuple kinds in both directions and
  `checked_payload_schema` uses `function_argument_shape::tuple`.
  `set_data` leaves keyable tuples for resident ordering. A batch
  of repeated priorities yields 3 and 4 once each. The tagged
  graph programs then reach a local definition at line 129 and
  a filter before another generator at line 71.
* `3a89109a09` replaces the list of generators and single trailing
  guard with `Clause` entries. `comprehension_order::qualifier_order`
  owns the dependency ordering for both paths. Definitions use
  `Frame::statement`, `Verify::block` and `Scalars::lexical_statement`.
  The checked order feeds `resolved_collection`. Both a forward
  dependency and a source-order loop skip a lookup at position 3
  and yield [3 2] or the set {2,3}. A cycle fails before emission.
  The next failures were the empty sets on lines 139 and 86.
* `3712e9affc` replaces inline ordinary empty-set construction with
  `empty_set_schema` and `SemanticBuilder::empty_set`. An empty
  `Expr::Set` takes its key from the receiver. `Verify::keys` checks
  the domain and exact zero cardinality before construction.
  A node width stays open. A missing key, a changed schema or
  a nonzero cardinality is rejected.
* `4be8e378ee` moves the two recursive binding comparisons in
  `document_functions` to `RecursiveBindings::require_same` on
  `CallFrame`. The old `argument_edges` attempted to build a
  function payload. `recursive_arguments` carries data and
  observations while keeping named callbacks and context grants
  at their original formal positions. Forwarding two callbacks
  returns 10 in ordinary and checked execution, before and after
  decoding. Reversing callbacks of identical type or changing the
  provider, name or position fails.
* `fca4fd5694` removes the second `Signature::specialize` for
  resolved catalog calls. At `contains-at` line 90 it compared an
  absent axis list with two open axes. Both `ids_length` and
  `sequence/length(ids)` now retain the selected input conversion.
  Source functions still specialize and argument stores still
  check the producer.
* `c2cc3ac740` closes a hole in the order proof. A permutation
  could keep the guards in order and move a lookup ahead of its
  guard. `QualifierOrder::valid` checks the original sequence or
  uses `ready_order` with the resolved dependency edges. No name
  lookup is repeated. The enclosing result, line and facts survive
  the local definitions. The previously accepted swap now fails
  at the comprehension.
* `84b7b0379d` replaces `Site::logical` and `logical_name` with
  `Site::catalog_operator` and `catalog::operator_name`.
  `goal ∈ ready` at line 67 had been treated as a named call to
  an unavailable function. The symbols ∈, ∉, ⊃ and Δ can select
  their installed internal operations. A named call cannot use
  those internal bindings. Ordinary and checked graphs agree
  on the operation, and a missing operator fails before execution.
* `f9f09cbdc2` replaces the unsigned-only path in
  `Frame::ordinal` and removes the scalar-only `Frame::index`
  wrapper. The first failure after the length fix was an overflow
  converting `ids[-1]` to u64 in `locate` at line 81. A
  `CheckedSelection` now preserves the integer representation.
  Known extents use `relative_positional_index` and live extents
  use the resident selector. Both optimization settings return
  24 for 9 + 8 + 7 before and after decoding. Zero, out-of-range
  values, dimensions, floats and missing proofs are rejected.
* `eec53912d7` corrects an earlier regression in
  `Frame::aggregate`. Moving the leading generator to a symbolic
  frame had erased the actual range at execution. The full
  engine suite at `f9f09cbdc2` failed
  `fresh_filter_witnesses_do_not_follow_the_input_capacity`.
  The caller now evaluates a leading source once. The body
  checks its effects and retains its own bindings. A preceding
  guard or definition stays in the ordered prefix. The three
  filtered widths are 2, 0 and 3 and the wrong fixed width is
  rejected. The collection and empty-set tests use
  `compile_checked_roots` in place of `compile_checked_graph`.

#### Remaining graph differences

At `f9f09cbdc2`, 18 paired small sources agree on acceptance.
Both paths reject the one deliberate decimal mismatch. Both
original graph programs still return true. With the tag, both
now stop at the missing export `search/a-star`, in the graph
module for the first program and the main module for the second.

To isolate that failure, qualify the first client's calls with
`edge-index` and import it directly. The client returns true
in both modes. For the second client expose the same
`graph/search` source under the single name `weighted` and
import `weighted/*`. The untagged client returns true. The
tagged one fails in `seen ∪ {key(4)}` during overload resolution
because a fixed width of 2 meets an open row width. These probes
only change the in-memory resolver and client. The shipped
modules, runtime routing and the original checks are unchanged.

The checked importer still needs the resolved nested selection.
Set operands still need the ordinary fixed-to-open key conversion.
The callback comparison covers fixed named targets. It leaves
selected and inline callbacks across a back edge open. Scalar,
aggregate and call emission remain separate. At the pinned
`7e6bf7f6fa`, seven parallel files had 4,754 lines. The retirement
audit at `eec53912d7` exits 1 with three files totaling 4,891 lines.
Its seven hits cover the environment predicate and two callers,
the checked call wrapper and handoff, the checked graph entry
and a compatibility test.

#### Counts and verification at eec53912d7

The counts use `git diff --numstat BASE HEAD -- src scripts`.
Test paths and inline test hunks in `verify.rs`, `comprehension.rs`
and `document_functions.rs` count as tests. The final line compares
the endpoints directly.

| Base | Head | Production | Tests |
| --- | --- | ---: | ---: |
| `d57fce6d7f` | `7aa3de4b83` | +155/−97 | +109/−2 |
| `7aa3de4b83` | `30fc161f4d` | +121/−22 | +43/−0 |
| `30fc161f4d` | `230293135f` | +351/−98 | +115/−0 |
| `230293135f` | `455555d499` | +100/−77 | +67/−4 |
| `455555d499` | `d4c487b4e8` | +92/−18 | +61/−9 |
| `d4c487b4e8` | `0e71d13c26` | +172/−41 | +128/−35 |
| `0e71d13c26` | `3a89109a09` | +319/−180 | +104/−0 |
| `3a89109a09` | `3712e9affc` | +108/−23 | +110/−0 |
| `3712e9affc` | `4be8e378ee` | +158/−46 | +103/−0 |
| `4be8e378ee` | `fca4fd5694` | +9/−1 | +29/−0 |
| `fca4fd5694` | `c2cc3ac740` | +70/−33 | +5/−4 |
| `c2cc3ac740` | `84b7b0379d` | +47/−23 | +82/−2 |
| `84b7b0379d` | `f9f09cbdc2` | +103/−42 | +103/−0 |
| `f9f09cbdc2` | `eec53912d7` | +23/−3 | +12/−2 |
| `d57fce6d7f` | `eec53912d7` | +1,686/−562 | +1,016/−3 |

The syntax suite passed 614 tests after its last source change at
`230293135f`. At `eec53912d7` the full engine rerun passed 1,370
tests, the runtime passed 1,709 with one ignored manual profiler
and the CLI passed 216. The runtime count includes all 390 graph
tests in 122.34 seconds. This includes the orbit and Kalman filter
comparisons. The CLI checks cover the configured choice of
floating intermediates for source builds and the mode retained in
bytecode. Both architecture scripts, 78 contract tests and seven
feature profiles passed. The reference audit checked 577 completed
rows across 88 revisions. Separately, all 20 controls on the ten
new partial rows were present at their cited revisions and ran
successfully.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --offline --locked -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --no-fail-fast
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
git ls-tree -r --name-only 7e6bf7f6fa -- src/engine/src/source_semantics/ | grep '/typed_.*\.rs$'
python3 "$HANDOFF/landing/stack_audit.py" --retirement HEAD
```

The [preceding run at d57fce6d7f](https://github.com/mech-lang/mech/actions/runs/52646901317)
recorded 63 passes, ten failures and two ignored tests in the
[same-binary job](https://github.com/mech-lang/mech/actions/runs/52646901317/job/162922612671)
([#1055](https://github.com/mech-lang/mech/issues/1055)). The
[public native CLI check](https://github.com/mech-lang/mech/actions/runs/52646901317/job/162922612620)
expected three tests and selected exactly the 101 names from
the parent rehearsal at `63d62d9512`. The
[static checks](https://github.com/mech-lang/mech/actions/runs/52646901317/job/162922612280)
stopped at formatting and the
[native codegen check](https://github.com/mech-lang/mech/actions/runs/52646901317/job/162922518913)
reported fixture and process changes. The
[Windows checkout](https://github.com/mech-lang/mech/actions/runs/52646901317/job/162922612360)
hit a path limit. A
[hosted native checkout](https://github.com/mech-lang/mech/actions/runs/52646901317/job/162922612748)
exceeded two minutes. These results predate this set of changes.


### Linked roots share one compiler path

At `305ec58afe`, adding `tag<m> := 1` after a graph import
changed the compiler path. Both example programs above then failed
at import checking. Selecting the search modules directly exposed a
second failure in weighted search. The union of a stored open set and
a fixed row key failed when matching their widths. Neither failure
reached execution. Both programs now return true with and without
the extra declaration. The standard library sources are unchanged.

* `9b80212f18` shares the conversion at the call boundary.
  `SemanticBuilder::resolve_declared_call_context` and
  `Module::select_call` use `row_set_peer` through the ordinary and
  checked schema projections. The existing `widens_row_set` relation
  decides whether just one formal parameter can widen. The stored
  producer, recorded argument and row domain keep their exact kind.
  `store_member` conforms a set to its destination after the fixed
  producer has been materialized. Both argument orders work. Changing
  the tag, integer sign or opposing fixed width still fails.
* `3454658bcf` stops binding a nested selector to the outer
  group. `check_source_modules` and `preflight_linked_imports` use
  `nested_selector` and `require_named_export`. Each occurrence reaches
  `Module::import_resolved` with the leaf and producer selected by the
  resolver. `check_resolved_module` delegates to
  `check_resolved_module_with_selectors` for existing callers. Two
  distinct functions named `step` now compose to give 13 before and
  after decoding. Missing private exports fail before host planning.
* `60f94726ec` replaces the scalar-only return from
  `checked_observation_schema`. In a local trial of the linked route,
  adding a second constant root to a matrix read caused an explicit
  kind error. `Module::bind_view` now checks the provider schema and
  retains it for the emitted observation. The ordinary caller and the
  linked module share the planned value cache. The scalar callback
  APIs delegate through `scalar_read_schemas`. A 1×2, 2×1 or 2×3
  observation keeps its schema key and result order after decoding.
* `7da39615f8` removes the call to `needs_type_environment`
  from `compile_canonical_graph_document`. In compiler builds every
  linked request goes through `check_source_modules`. Source-only
  builds keep `compile_linked_resolved_roots` for ordered requests.
  Both retain the resolver, dependency hashes, caller order and
  planning limit. A CLI, rooted or interactive caller needs no flag.

Three additional controls explain the change to linked requests.

1. A hidden module exports a live reading and a function. The old
   unchecked route could plan a hidden turn for the function alone.
   The first trial of the checked route rejected the reading as well.
   `preflight_ordered_dependencies` now follows selected value imports
   from each requested root through direct and re-exported bindings.
   `SourceImportDeclaration::selected_binding` also supplies the names
   for `canonical_import_values`. The decoded interface determines
   the final role and the live graph. The reading plans once, supplies
   21 then 4 and creates no extra public output. The function alone
   cannot start a hidden turn.
2. Before the alias check, renaming a value as `<alias>` made one
   provider request before rejection. `Module::check_selector_alias`
   now checks both early admission and module binding. A role mismatch
   or a collision with a live value leads to zero plans and zero
   reads. Selecting the same origin twice remains valid.
3. The first interactive trial returned a result but dropped `seed`.
   `with_interactive_bindings` carries the request to `emit_body`,
   which publishes eligible root locals and `ans` without exposing
   the defining module. Direct planning, compilation and bytecode
   reload give 7, 14 and 14 for `seed`, `answer` and `ans`. The
   ordered product still publishes `answer` alone.

The wider run found a separate failure in the frozen EKF tests.
At `305ec58afe`, `rejected_artifact_execution_appends_without_publication`
already recorded an execution error where the test expected an
integrity error. The frozen source uses the ordinary document API.
It never enters the linked request above. The 15 finite-result checks
recorded in `d9680a955d` run before the three Boolean assertions.
The old activation expectation counted only the other 24 steps.

At `41855cb319`, the activation test locates each finite guard
exactly once. Checked and unchecked execution run 39 and 36 nodes.
NaN and both infinities fail at the motion Jacobian's finite guard
in either mode. The recorder reports `Execution` and `ResidentKernel`.
A separate finite-input control replaces a predicate with false for
one test turn, restores it and verifies `Integrity` and
`ResidentIntegrity`. Both failures preserve the epoch and state.
Valid retries agree with fresh instances. The 4,096-step trajectory
still matches source, decoded bytecode, the independent EKF control
and the expected hash. These changes affect tests only. They leave
the [IEEE intermediates policy](https://github.com/mech-lang/mech/issues/1075)
unchanged.

Changes from `git diff --numstat 305ec58afe 41855cb319` are grouped
below. Inline Rust tests and Python mutation tests count as tests.

| Revision | Production +/− | Tests +/− | Checker +/− |
| --- | ---: | ---: | ---: |
| `9b80212f18` | 107/24 | 113/0 | 0/0 |
| `3454658bcf` | 189/47 | 74/0 | 32/2 |
| `60f94726ec` | 95/27 | 29/3 | 6/1 |
| `7da39615f8` | 185/60 | 230/24 | 71/10 |
| `41855cb319` | 0/0 | 161/40 | 0/0 |
| Combined diff | 568/150 | 607/67 | 109/13 |

The retirement audit still reports three of seven original files.
Their current sizes are 2,044 lines in `typed_calls.rs`, 1,656 in
`typed_scalar.rs` and 1,283 in `typed_aggregates.rs`. The pinned
inventory was 4,754 lines in seven files. The audit found seven
references at each of the first three revisions and six at the last
two. Single-document `compile_projection` still selects by
`needs_type_environment`. The checked expression, aggregate and call
emitters, ordinary document traversal and module checks still make
independent decisions. The work to retire them, verify the remaining
profiles and qualify the stack keeps C-0603 partial under
[#1034](https://github.com/mech-lang/mech/issues/1034).

The final local runs passed 1,386 engine tests, 1,727 runtime tests and
216 CLI tests. One manual runtime profiler was ignored. The 390 graph
tests took 125.41 seconds. The 26 EKF activation, execution and recording
tests are included in those totals. Both architecture checks, their 80
unit tests and the seven build profiles passed. The reference audit
checked 577 completed evidence entries from 88 revisions. A separate
comparison verified execution of all 12 test names cited in the seven
new partial entries. The overall count remains 282 of 283 groups.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --test standalone_enum_documents --no-fail-fast
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test resident_ekf_contract
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --test resident_ekf_program_execution --test resident_ekf_program_activation --no-fail-fast
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
git ls-tree -r --name-only 7e6bf7f6fa -- src/engine/src/source_semantics/ | grep '/typed_.*\.rs$'
python3 "$HANDOFF/landing/stack_audit.py" --retirement HEAD
```

The [hosted run for 305ec58afe](https://github.com/mech-lang/mech/actions/runs/52652745427)
preceded these changes. The [native policy tests](https://github.com/mech-lang/mech/actions/runs/52652745427/job/162941819875)
had 63 passes, ten failures and two ignored. The
[public CLI job](https://github.com/mech-lang/mech/actions/runs/52652745427/job/162941819898)
expected three tests and selected the same 101 names as the parent
rehearsal. The [architecture job](https://github.com/mech-lang/mech/actions/runs/52652745427/job/162941819692)
stopped on formatting, which also failed the static contracts summary.
The [native codegen contract](https://github.com/mech-lang/mech/actions/runs/52652745427/job/162941723351)
flagged fixture and process changes. The [Windows checkout](https://github.com/mech-lang/mech/actions/runs/52652745427/job/162941819753)
exceeded path limits. The [hosted application checkout](https://github.com/mech-lang/mech/actions/runs/52652745427/job/162941819911)
timed out. At 20:34 EST on 29 December, 35 jobs had passed,
seven had failed, one dependent job was skipped and the native plan
was running. Qualification on a new integration base remains open.

### Single-document observations and logical masks

On `9db56f408e`, adding an unrelated `tag<m> := 1` to three ordinary
programs exposed three different failures. The tests now run both
forms through the public compiler. The routing decision itself remains
open under [#1034](https://github.com/mech-lang/mech/issues/1034).

* At write preflight the checked request sent the alias `out` where
  the provider expected `sink`. In `56eb7dc00b`, `ProviderAccess::request`
  and `RuntimeContextBinding::from_source_with_registry` share
  `context_path::provider_context_name` for URI writes. The old
  `canonical_context_name_from_base_uri` is gone. CLI stream mapping,
  read grants and consuming inputs keep their original contracts.
  The paired write test verifies a transactional artifact, one schema
  check and one preflight, with no preparation or delivery. Two read
  aliases still share one sample across four staged effects.
* In the snapshot program, input drain started a turn before the
  explicit step. In `6d6917f956`, `Inliner::emit_body` no longer publishes
  every immutable intermediate merely because the document has a
  handler. Programs with global observations keep captures out of
  implicit outputs. Interactive and explicitly requested names stay
  visible. Self-contained tick programs still publish their lexical
  outputs. State is named for handlers and detached projections.
  Draining a sample of 9 now leaves the program idle. The explicit
  step and replay publish the sample. In `Module::bind_view`, an
  absent schema from the host no longer rejects an unused read
  declaration. `Frame::access` requires a concrete payload at the
  actual read. Standalone `check_module` still requires complete views.
  Both document and resolved-root tests require a timer only when
  the program uses it.
* At the selector on line 5, the checked path rejected a Boolean
  mask as an invalid integer gather. In `8ce9b6ee2b`, `Frame::index_parts`
  shares `selector_extent` with `ordinal`. `Frame::selected` keeps a
  single column and uses only a closed mask as evidence for its row
  count. `Verify::expr` checks the selected layout and element.
  `Scalars::resolve_cell` passes masks to the ordinary
  `SemanticBuilder::select_values`. Integer matrices still use
  `gather_values` with their own axes. A mask cannot authorize an
  ordered scatter. Source and decoded artifacts publish a one-by-one
  f64 matrix holding 42. The verifier tests also cover a short mask,
  a live population and corrupted result axes.

| Revision | Production + / − | Tests + / − |
| --- | ---: | ---: |
| `56eb7dc00b` | 19 / 11 | 10 / 5 |
| `6d6917f956` | 8 / 10 | 13 / 1 |
| `8ce9b6ee2b` | 102 / 19 | 51 / 1 |
| Total | 129 / 40 | 74 / 7 |

`git diff --numstat 9db56f408e 8ce9b6ee2b` includes inline verification
tests and the runtime query fixtures in the test count. Each retirement
audit still lists six references. Three of the seven files from the
4,754-line starting inventory remain, with 4,992 lines in all.
`compile_projection` still calls `needs_type_environment`.
Checked body, scalar and aggregate emission still have independent
owners. Removing that choice requires matching ordinary single-file
behavior, including ranges, matrix indexing, nonreal arithmetic,
diagnostics and publication. The ledger keeps C-0603 partial.

At `8ce9b6ee2b`, 1,387 engine tests, 1,727 runtime tests and
216 CLI tests passed. One manual profiler was ignored. All 390 graph
tests passed in 161.44 seconds. Both architecture checks, their
80 unit tests and all seven build profiles passed. The reference audit
checked 577 completed rows from 88 revisions. All eight tests named
in the four new partial entries passed. The progress count remains
282 of 283 groups.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast --test resident_ekf_program_activation --test resident_ekf_program_execution
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --test standalone_enum_documents --no-fail-fast --test resident_ekf_contract
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
git ls-tree -r --name-only 7e6bf7f6fa -- src/engine/src/source_semantics/ | grep '/typed_.*\.rs$'
python3 "$HANDOFF/landing/stack_audit.py" --retirement HEAD
```

### CI before the single-document controls

On `9db56f408e`, the [public CLI job](https://github.com/mech-lang/mech/actions/runs/52655990537/job/162952819500)
selected 101 distinct tests in the previous run's order. It expected
three and selected all three plus 98 extra tests. The
[same-binary job](https://github.com/mech-lang/mech/actions/runs/52655990537/job/162952819553)
reported 63 passes, two ignored tests and the same ten failing names as
[the previous run](https://github.com/mech-lang/mech/actions/runs/52652745427/job/162941819875).
The [native codegen contract](https://github.com/mech-lang/mech/actions/runs/52655990537/job/162952723280)
flagged fixture and process changes. The
[architecture job](https://github.com/mech-lang/mech/actions/runs/52655990537/job/162952819266)
stopped at formatting, and its static contracts summary failed.
[Windows](https://github.com/mech-lang/mech/actions/runs/52655990537/job/162952819365)
hit path length limits during checkout. The
[hosted application checkout](https://github.com/mech-lang/mech/actions/runs/52655990537/job/162952819658)
timed out. At 21:00 EST on 29 December, 35 jobs had passed, seven
had failed, one was skipped and the native plan was running.
These jobs predate the three commits above. The new candidate still
needs hosted qualification and review on the rebuilt parents.

### Host inputs, static evaluation and value exports

[Issue #1034](https://github.com/mech-lang/mech/issues/1034) remains open.
At `5183f909f9` four of 20 focused cases failed before execution.
An unrelated `tag<m> := 1` could turn a scalar input on line 2 into an
unsupported variable or lose an index at the host boundary. One plain
host projection let a handler through to sensor planning. Another
rejected a granted send before schema preflight when the tag was present.
The paired checks now exercise both spellings.

* In `6a9559a8f6`, `Kind::Index` retains its own storage identity.
  `RuntimeHostInputValue::from_numeric_value` checks positivity and host
  width for scalar and matrix indexes. `checked_observation_schema` admits
  the same representation. Arithmetic still requires a numeric kind.
* The first rerun exposed a tuple that dropped member axes and a
  nested guard that lost its selector on line 3. In `0fc346ccd4`,
  `Frame::convert_aggregate` retains each converted member's axes even without
  a sample. `Arm::binding`, `Frame::match_arms` and the verifier restrict
  bindings to one copyable selector. `Scalars::match_result` passes it
  to the guard and result through the existing case block or ordered
  region. Both call emitters use `partial_function_match`. An unselected
  partial function stays dormant, and enums still require coverage.
* In `09cd9d3333`, `collect_checked_module` calls
  `declare_checked_inputs` after aliases and machine signatures are
  known. This replaces the closed-schema loop in
  `compile_document_projection_with_schemas`. The document and inline
  input walks validate each occurrence. Open declared axes can be
  specialized by a compatible shape. Lambda parameters stay local and
  unused machine declarations need no host port.
* The static projection exposed an old positive case capturing a live
  value through `hidden := input<f32>`. Section 6.3 requires explicit live
  arguments. In `5722390248` the ordinary function frame excludes live
  producers from the defining environment. Capturing a constant or
  passing the sample explicitly yields 42. Direct and computed aliases
  fail at the reference, including with a supplied sample.
* A range argument to `last` failed on line 4 because an inferred
  unsigned integer matrix could not convert losslessly to f64.
  In `a2835621ec`, `Expr::Range` replaces the two-input
  `CheckedOperation::Range` case. `Frame::range` uses canonical range
  counting and visitation for two bounds or a written increment.
  The verifier checks the terminal operator, arity, representation and
  result axes. The existing `emit_resolved_range` consumes the decision.
  The inclusive, stepped and exclusive cases select 3, 7 and 7.
  Invalid combination counts fail before lane promotion.
* In `bb822339a4`, `compile_projection` no longer consults
  `needs_type_environment` for host inputs, static results or exported
  values in compiler builds. Its input-default fallback is confined
  to profiles without this compiler. The public schema entry delegates
  to `compile_document_projection_with_grants` without adding authority.
  Only live host inputs can supply the explicit write map. Unsupported
  sinks fail before inferred reads. Static and exported values still
  reject detached writes. The architecture check now verifies that
  order and the profile guard.
* At write preflight, the tagged program used to fail on node 0 after
  its sole read plan. `preflight_canonical_artifact` now checks the
  exact cached request against the default observation contract when
  the planning provider supplied no override. A subsequent explicit
  read without a provider contract still fails. The paired checks observe
  one plan, no live read, no preparation and no delivery. Resident
  binding still requires the provider's own contract.

* In `d8604d0c49`, the query comparison fixture now passes its live
  offset as a function argument. Before this change it failed at the
  function's reference to `captured`. The iteration still has one
  captured operand. Reordering unrelated constant slots or decoding
  the artifact preserves equality. Changing the trip count or the
  operation still breaks equality.

| Revision | Production + / − | Tests + / − | Architecture checker + / − |
| --- | ---: | ---: | ---: |
| `6a9559a8f6` | 34 / 12 | 40 / 1 | 0 / 0 |
| `0fc346ccd4` | 159 / 35 | 40 / 17 | 0 / 0 |
| `09cd9d3333` | 177 / 33 | 100 / 0 | 0 / 0 |
| `5722390248` | 49 / 2 | 57 / 29 | 0 / 0 |
| `a2835621ec` | 273 / 110 | 94 / 9 | 0 / 0 |
| `bb822339a4` | 73 / 36 | 124 / 69 | 9 / 3 |
| `d8604d0c49` | 0 / 0 | 8 / 2 | 0 / 0 |
| Total | 765 / 228 | 463 / 127 | 9 / 3 |

`git diff --numstat 5183f909f9 d8604d0c49` covers 32 files.
The test column includes inline Rust tests and checker mutation tests.
Each retirement audit still returns six references. Three of seven
files in the 4,754-line baseline remain, totaling 5,079 lines.
Single roots still consult `needs_type_environment`. The ordinary
call frame still checks whether a producer is closed separately from
the module's constant analysis. Declaration, expression and aggregate
emission still have separate owners. A bare name without an annotation
or receiver can still create a dynamic input on the ordinary path and
fail on the checked path.

In an isolated experiment, forcing all single documents through the
checked path first exposed 126 failures. Later experiments with
additional uncommitted changes had 53 and then 33 failures. These
runs include work outside the revisions above. A focused follow-up
reran all 33 failures with more experimental changes. Twelve of the
33 passed, including both IEEE cases, and 21 still failed. Two new
controls also passed. These counts diagnose the remaining differences.
The follow-up has not had a full regression run.

The focused run passed 29 tests. The engine suite passed 1,391
tests, the runtime suite passed 1,731 with one manual profiler ignored,
and the CLI suite passed 216. The runtime count includes 390 graph
cases. Both architecture checks, 80 checker tests and seven build
profiles passed. The reference audit covered 577 rows across 88
revisions. The seven additional partial rows cite 18 controls, checked
separately against the source and the successful test logs.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast --test resident_ekf_program_activation --test resident_ekf_program_execution
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --test standalone_enum_documents --no-fail-fast --test resident_ekf_contract
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
git ls-tree -r --name-only 7e6bf7f6fa -- src/engine/src/source_semantics/ | grep '/typed_.*\.rs$'
python3 "$HANDOFF/landing/stack_audit.py" --retirement HEAD
```

### CI before the projection changes

On `5183f909f9`, the [public CLI job](https://github.com/mech-lang/mech/actions/runs/52659540004/job/162964411902)
selected the same 101 names in order as on `9db56f408e`, including the
three expected tests and 98 extra names. The [same-binary job](https://github.com/mech-lang/mech/actions/runs/52659540004/job/162964412143)
passed 63 tests, ignored two and failed on the same ten names as
[the preceding run](https://github.com/mech-lang/mech/actions/runs/52655990537/job/162952819553).
The [native codegen contract](https://github.com/mech-lang/mech/actions/runs/52659540004/job/162964315484)
reported fixture and process template matches. The
[architecture job](https://github.com/mech-lang/mech/actions/runs/52659540004/job/162964411370)
reported formatting differences starting in `build.rs`. The static
contracts summary also failed. [Windows checkout](https://github.com/mech-lang/mech/actions/runs/52659540004/job/162964411352)
hit long paths. The [hosted application checkout](https://github.com/mech-lang/mech/actions/runs/52659540004/job/162964412296)
timed out. At 21:34 EST on 29 December 2026, 35 jobs had passed, seven
had failed, one was skipped and the native plan was running.
This comparison does not establish the first responsible layer.
Qualify the rebuilt parents before attributing these failures.

### One checked path for runtime source roots

[Issue #1034](https://github.com/mech-lang/mech/issues/1034) remains open.
At `998463c0a3`, a single root could still select its compiler from the
presence of an unrelated declaration. Forcing the checked path in a
private comparison produced 126 failures and 1,589 passes, with one
manual profiler ignored. That count describes the comparison, not CI.
After correcting input and projection handling, the broader trial
had eight failures in 1,744 executed tests. They exposed an activation
width lost at a forwarding node, conversions of retained integers,
a map and nested generator bindings. The 45 focused cases then passed.

* `d5c87ae81c` shares `complex_literal_parts` between literal parsing and
  quantity resolution. A combined spelling such as `1+2i` previously
  failed before receiving a representation. Both components now round
  at the destination, including the paired C32 rounding boundary.
  `629444e00a` uses the retained identifier grammar for symbolic bindings.
* `439803ab50` makes checked specialization available with
  `semantic-compiler`. A source-only build can check the same bodies
  without the bytecode writer. `61778a9062` forwards the activation
  extent through `SameAsInput` operations. A height change succeeds
  within bounds, a width change fails and a corrected packet can retry.
* In `5f64daeb12`, `select_catalog_call` binds the chosen declaration's
  arguments before emission. `index_parts`, `selector_offsets` and
  `gather_axes` retain each occurrence and both axes. The verifier
  checks the result and the receiver separately, including the slots
  of nested generators. `structurally_irrefutable_shape` and
  `collection_offset` are shared with artifact or resident code.
  The repeated-store tests compare source and decoded bytecode, including
  rounding after each write and the version visible at the next store.
* `ea1a88af96` removes `needs_type_environment` from the frontend and
  both syntax-dependent bodies from the runtime. The execution planner
  and graph loader no longer call `compile_linked_resolved_roots` or
  `compile_resolved_documents`. Linked roots use `check_source_modules`
  and `compile_resolved_sources`. The single-root caller in
  `lower_document_bindings` goes through `compile_projection` and
  `compile_document_projection_with_grants`. This replaces the runtime
  calls to both document planning variants and
  `compile_document_with_input_defaults`. The common path retains
  dependency identities, source references and limits.
* The same change deletes the four forwarding methods
  `compile_checked_document_with_inputs`,
  `compile_checked_document_with_observations`,
  `compile_document_projection` and
  `compile_document_projection_with_schemas`. Both root forms call
  `collect_checked_module` and reach `emit_checked_graph` through the
  checked program. `Program::verify_checked` runs before graph emission.
  A provable `120 + 8` overflow in i8 now fails during compilation with
  `integer-interval-violation` instead of failing a resident turn.
  The test still checks the original source and a successful retry.
* The first full CLI pass had 202 successes and 14 failures. In
  `638c126d87`, a requested live root can infer a read-only input from
  a lexical peer in `value * 2.0`. The slot is verified. A dependency,
  detached projection or explicit closed host does not gain an input.
  In `9920cbd0f3`, `materialize_inline_context_imports` records the
  configured URI and exported operations for both roots. `cli_port`
  replaces `cli_output` when building the request. A configured
  `term/env` accepts the granted key and denies its neighbor. Both
  dimensions of a byte sample belong to the turn. The terminal provider
  checks row shape. A text grant cannot send bytes. A raw sample
  including zero and 255 round-trips once under an explicit grant.
* Adding `canonical_document_state` exposed one wrong diagnostic in
  1,538 engine tests. `f38023e30a` keeps an open fractional operand
  out of integer interval analysis in `CheckedOperation::failure`.
  `a += 0.5` on i32 fails at peer selection. A provably out-of-range
  integer operation keeps its interval diagnostic.

| Revision | Production + / − | Tests + / − | Architecture checker + / − |
| --- | ---: | ---: | ---: |
| `d5c87ae81c` | 46 / 32 | 24 / 0 | 0 / 0 |
| `439803ab50` | 84 / 101 | 1 / 1 | 0 / 0 |
| `629444e00a` | 3 / 6 | 8 / 0 | 0 / 0 |
| `61778a9062` | 10 / 0 | 28 / 8 | 0 / 0 |
| `5f64daeb12` | 2,763 / 584 | 772 / 1 | 0 / 0 |
| `ea1a88af96` | 120 / 501 | 480 / 52 | 48 / 46 |
| `638c126d87` | 16 / 3 | 68 / 0 | 0 / 0 |
| `9920cbd0f3` | 144 / 42 | 123 / 0 | 8 / 1 |
| `f38023e30a` | 6 / 2 | 5 / 0 | 0 / 0 |
| Net | 3,187 / 1,266 | 1,509 / 62 | 56 / 47 |

`git diff --numstat 998463c0a3 f38023e30a` covers 64 files. Net changes
exclude intermediate edits. The test column includes inline test modules,
integration tests and architecture mutations.

The retirement audit still finds `typed_scalar.rs` (1,883 lines),
`typed_aggregates.rs` (1,457) and `typed_calls.rs` (2,012).
Its three name hits are the two compatibility declarations
`compile_checked_calls` and `compile_checked_graph` and the call between
them. These forward to `compile_checked_roots` and
`compile_resolved_sources`. They make no inference decisions.
Direct engine documents, named scopes and mixed compute partitions
still reach `compile_document_units_inner`. The direct expression and
definition APIs also use `SemanticBuilder`. Receiver and conversion
decisions in `definition_with_expected_bindings` and
`document_assignment`, overload resolution in
`resolve_declared_call_context` and capture eligibility in
`closed_document_value` still need consolidation. Provider imports
outside the built-in terminal protocol need separate coverage.
The audit remains red. The original seven files total 4,754 lines at
`7e6bf7f6fa`.

The checkpoint passed 495 core tests, 615 syntax tests, 1,538 full
engine tests, 1,787 runtime tests (including all 391 graph tests),
219 CLI tests, 18 standard library tests and 81 architecture tests.
One manual runtime profiler was ignored. Both architecture scripts
passed. The compiler-only profile passed 607 tests and the source-only
profile passed 297. These profiles exercise overlapping tests.
The isolated full-source executable checked 14 catalog cases through
compiled bytecode. Nine feature checks and core `no_std` passed.
The evidence audit covered 577 completed rows, 369 Rust names and
three CLI controls at 88 revisions. The ten new partial rows have
22 separately checked names and passing test log entries. This evidence
does not establish browser or native target parity.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR="$PWD/target/graph-tests"
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
cargo test --offline --locked --target-dir target/graph-tests -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --offline --locked -p mech-engine --lib --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --target-dir target/graph-tests --no-fail-fast
cargo test --locked --offline -p mech-stdlib --test profile_contracts --test managed_functions --no-default-features --features standard_compiler
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
export CARGO_TARGET_DIR="$PWD/target/draft16-profile-checks"
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast --test resident_ekf_program_activation --test resident_ekf_program_execution --test canonical_document_state
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --test standalone_enum_documents --no-fail-fast --test resident_ekf_contract --test config_profile
cargo test --offline --locked -p mech-runtime --no-default-features --features full_source,resident-routing-source --test canonical_declaration_handoff --test canonical_document_outputs --test canonical_document_render --test canonical_source_index --test source_document --test canonical_config_profile --test config_profile --test source_acceptance --no-fail-fast
export CARGO_TARGET_DIR="$PWD/target/draft16-capability"
cargo +nightly-2026-03-03 run --locked --offline --manifest-path tests/fixtures/full-source-runtime/Cargo.toml
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
cargo check --locked --offline -p mech-engine --no-default-features --features semantic-compiler && cargo check --offline --locked -p mech-runtime --no-default-features --features full_source,resident-routing-source
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
git ls-tree -r --name-only 7e6bf7f6fa -- src/engine/src/source_semantics/ | grep '/typed_.*\.rs$'
python3 "$HANDOFF/landing/stack_audit.py" --retirement HEAD
```

### CI before runtime source unification

The [run on 998463c0a3](https://github.com/mech-lang/mech/actions/runs/52664284366)
finished with 34 successful jobs, eight failures, two cancellations and one
skip. [CLI selection](https://github.com/mech-lang/mech/actions/runs/52664284366/job/162980498004)
still picked 101 tests, including the expected three and 98 others.
[Policy controls](https://github.com/mech-lang/mech/actions/runs/52664284366/job/162980498040)
passed 63, failed ten and ignored two. The 101 names and the ten failure
diagnostics match the preceding run on `5183f909f9`.
[Native codegen](https://github.com/mech-lang/mech/actions/runs/52664284366/job/162980266786)
again flagged 1,435 PolyBench entries and one process-template comment.
[Architecture](https://github.com/mech-lang/mech/actions/runs/52664284366/job/162980497705)
reported formatting differences. The [Windows checkout](https://github.com/mech-lang/mech/actions/runs/52664284366/job/162980497748)
reported long paths, and the [hosted native checkout](https://github.com/mech-lang/mech/actions/runs/52664284366/job/162980498060)
timed out. The static summary and PR gate failed as well.
The first responsible layer still needs a clean parent comparison.

### Input bindings and provider reads

[Issue #1034](https://github.com/mech-lang/mech/issues/1034) remains open.

In `4959f7a8b9`, `declare_unit_input_annotations` no longer collects
names independently. It checks the initializer in the preceding scope.
`Declarations::visit_values` then adds the variable or tuple bindings.
The shared visitor reports missing names at the definition or stem.
In the tuple control, only `port` is live. Both local members convert
at their use sites. A sample of 50 yields 104 in the direct frontend,
runtime compiler and decoded artifact. Five focused tests also cover
lexical annotations, machine input scope, duplicate definitions and
the version of a binding visible to an earlier inline expression.

In `97819df549`, the inline import walk passes exported operations
and base URIs to the checker. Previously, `Module::import` could
resolve only built-in terminal ports, even after the host had supplied
a valid manifest. `canonical_document_requests` records the admitted
paths and `Module::bind_view` uses the existing schema resolver.
The wildcard clause preserves the unobserved part of a narrowed view.
Only a concrete admitted read obtains a schema. The compiler still
refuses unsupported operations.

`check_source_modules` caches the result of preflight for the closure.
A missing write grant on a later root now fails before the earlier
sensor can be planned. Compiling a legitimate graph plans one read
and performs no live reads. Decoding retains the exact request. The
linked control doubles samples of 21 and 4. The initial test placed
a live context in a declaration-only callable dependency and correctly
failed the ordered dependency check. The corrected fixture keeps the
context with the producing value and leaves the callable closed.

The direct `emit_catalog_operator` previously accepted a replacement
`string/concat` carrying an observation. A focused comparison on the
preceding implementation passed the numeric control and failed the
string control because compilation succeeded. In `cf45e525cb` a free
operand first takes its concrete peer's schema. Two string inputs
go straight to `emit_string_concatenation`, which now checks the
maintained declaration and the purity of the selected implementation
for all source profiles. The emitter no longer selects an overload
for an already concrete string pair. Two literals and either free peer
fail at the exact expression with `incompatible-operator-contract` if
the catalog introduces a read. Incompatible operands and explicit
named calls retain their original diagnostics and visibility rules.

| Revision | Production + / − | Tests + / − | Architecture checker + / − |
| --- | ---: | ---: | ---: |
| `4959f7a8b9` | 13 / 32 | 24 / 0 | 0 / 0 |
| `97819df549` | 140 / 55 | 140 / 0 | 6 / 1 |
| `cf45e525cb` | 11 / 3 | 21 / 4 | 0 / 0 |
| Net | 164 / 90 | 185 / 4 | 6 / 1 |

`git diff --numstat 54b7bcdbbd cf45e525cb` covers 11 files including
the new mutation checks. The baseline inventory still totals 4,754
lines. The retirement audit still lists `typed_aggregates.rs`,
`typed_scalar.rs`, `typed_calls.rs` and the three compatibility hits
described above. Direct document definitions, assignments, capture
selection and general catalog calls still make independent decisions.
The manifest controls cover read and write exports. Custom actions
and consuming protocols need their own verified participants.

There were 1,539 engine passes, 1,790 runtime passes including 391 graph
cases, 219 CLI passes and 297 source-only passes. The source-only
profile repeats some of the runtime cases. One manual profiler was
ignored. Nine feature checks, both architecture scripts and 81
architecture tests passed. The references for 577 completed rows
passed the ledger audit. Four new partial rows reference 13 checks
verified separately against their revisions and successful logs.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR="$PWD/target/graph-tests"
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
export CARGO_TARGET_DIR="$PWD/target/draft16-profile-checks"
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --test canonical_source_review --test canonical_source_semantics -- semantic_annotations_follow_value_roles_and_lexical_scope declared_fsm_input_predeclaration_preserves_every_lexical_scope review_duplicate_definitions_fail_at_the_second_name
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --lib --test draft16_graph -- ordered_inline_snapshots_keep_each_version_before_a_later_definition tuple_occurrence_annotations_do_not_declare_host_inputs
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --test canonical_call_literal_context -- string_addition_rejects_an_observing_replacement_at_the_operator numeric_operator_rejects_catalog_observation_with_identical_types
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast --test resident_ekf_program_activation --test resident_ekf_program_execution --test canonical_document_state
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --test standalone_enum_documents --no-fail-fast --test resident_ekf_contract --test config_profile
cargo test --offline --locked -p mech-runtime --no-default-features --features full_source,resident-routing-source --test canonical_declaration_handoff --test canonical_document_outputs --test canonical_document_render --test canonical_source_index --test source_document --test canonical_config_profile --test config_profile --test source_acceptance --no-fail-fast
export CARGO_TARGET_DIR="$PWD/target/draft16-capability"
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
cargo check --locked --offline -p mech-engine --no-default-features --features semantic-compiler && cargo check --offline --locked -p mech-runtime --no-default-features --features full_source,resident-routing-source
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
git ls-tree -r --name-only 7e6bf7f6fa -- src/engine/src/source_semantics/ | grep '/typed_.*\.rs$'
python3 "$HANDOFF/landing/stack_audit.py" --retirement HEAD
```

### CI before the input and provider checks

On [54b7bcdbbd](https://github.com/mech-lang/mech/actions/runs/52672020563),
[native codegen](https://github.com/mech-lang/mech/actions/runs/52672020563/job/163005326474)
reported the same 1,436 entries as `998463c0a3`. The
[Windows checkout](https://github.com/mech-lang/mech/actions/runs/52672020563/job/163005444002)
had the same long-path diagnostics, and the
[hosted checkout](https://github.com/mech-lang/mech/actions/runs/52672020563/job/163005444276)
again timed out after two minutes.
[Architecture](https://github.com/mech-lang/mech/actions/runs/52672020563/job/163005443984)
reported 3,278 formatting differences across the same 356 files,
down from 3,281. The count fell by two in `frontend.rs` and one in
`document_lowering.rs`. The static summary failed.
At 22:47 EST on 29 December 2026, 23 jobs had passed, five had
failed, one was cancelled and 11 were still running. This snapshot
does not qualify the stack.

### Recursive frames, exports and provider operations

[Issue #1034](https://github.com/mech-lang/mech/issues/1034) stays open.
The controls below exercise production compilation. The separate experiment
at the end measures what would break if the remaining direct entries were
removed today.

#### Pattern calls and export positions

In `34525c7c26`, the first match in the checked countdown changed from
one synthetic wildcard with a nested match to two source arms. Previously
the nested frame exhausted the default stack during the direct entry
experiment. `Module::collect` identifies cyclic calls before lowering.
`Module::lower_function` retains the formal positions bound by each arm.
`Verify::module` rejects missing or reordered bindings before emission.
The direct `inline_pattern_function_body` and checked
`Scalars::recursive_body` use `SemanticBuilder::with_pattern_frame`.
For a closed, fully bound subject the latter no longer sends the match
through `inline_function_body_frame`. Extra observations, free formals or
a different carrier still need a wrapper. The one and two argument cases
ran with optimization off and on, before and after decoding. Depth 24
succeeds. At 25 and 300 the call fails without publishing a result or
advancing the epoch. The same instance then accepts depth 5.

In `9e73388922`, `Inliner::emit_documents` stopped publishing live
exports from the name map. `Module::value_exports` selects value
declarations in source order. `publish_document_exports` assigns their
slots before inline expressions. The browser edit used to give the
same ordinal to both versions. The new control places `z` and `a` at
1 and 2, skips callable and type declarations, and places the inline
use of `a` at 3. The source ranges point to the exports. Decoding
preserves the unit on `z` and the shared producer for slots 2 and 3.
Detached snapshots retain their own binding.

#### Provider operations and guarded updates

Five of ten native source planning tests failed before `a6d72d40ef`.
The runtime's `context_operation` and checked `Frame::access` now share
`mech_core::type_system::context_path::select_operation` for concrete
sends. This removes the local specificity loop. Exact paths outrank
prefixes and wildcards. Ambiguous choices fail. `Module::bind_view`
retains the payload kind and `CheckedWrite.operation` carries the selected
verb through verification. `stage_write`, `effect_site` and
`ProviderAccess::matches_port` no longer match by intent alone.
The robot send retains `move` through bytecode. A substituted verb fails
verification. Preserving every written URI broke the standalone alias
control. `RuntimeResourceRegistry` now supplies the registered bases to
`ProviderAccess::request`. A registered `cli://stdout` survives planning
while standalone aliases still resolve to `cli://cli/stdout`.

Only the dormant handler then failed native planning. In `3acbae73f9`
the retained statement collector stopped rejecting all patterned
activation scopes. `Module::lower_statement` lowers `Form::MatchUpdate`
to one lazy `Expr::Match` and one update when every arm updates the
same binding with the same operator. The first graph exposed a captured
input as a second trigger. `Inliner::emit_body` now omits unrequested
intermediate publications for handlers with host inputs. Explicit
outputs and retained state remain visible. Only the event starts a turn.
The direct, checked and decoded programs publish 23, 20 and −1. All ten
native plans pass. Multiple statements per arm, distinct destinations
and richer patterns remain open.

| Revision | Production + / − | Tests + / − |
| --- | ---: | ---: |
| `34525c7c26` | 242 / 58 | 94 / 1 |
| `9e73388922` | 32 / 8 | 54 / 0 |
| `a6d72d40ef` | 155 / 55 | 37 / 1 |
| `3acbae73f9` | 75 / 4 | 30 / 0 |
| Net | 504 / 125 | 215 / 2 |

`git diff --numstat e115dd2131 3acbae73f9` covers 20 files. The test
counts include inline test modules. The inventory at `7e6bf7f6fa`
still totals seven files and 4,754 lines. At `3acbae73f9` the retirement
audit finds `typed_aggregates.rs`, `typed_calls.rs` and `typed_scalar.rs`
with 5,470 lines in total and three references to `compile_checked_calls`
and `compile_checked_graph`. Direct declaration, capture and catalog
decisions still need to converge.

#### Verification at 3acbae73f9

The engine passed 1,543 tests. Native planning passed 151 library and
ten source tests. Browser passed 93 and syntax passed 615. Runtime passed
1,790 including 391 graph tests and skipped one manual profiler. The
source-only profile passed 297 overlapping tests and the CLI passed 219.
Both architecture scripts, 81 architecture tests and ten feature checks
passed. The ledger audit checked references for 577 completed rows.
The five new partial rows reference 12 tests separately checked against
their recorded revisions and passing logs.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR="$PWD/target/graph-tests"
cargo test --offline --locked -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo test --locked --offline -p mech-build --all-features --lib --test standard_host_source_planning --no-fail-fast
cargo test --locked --offline -p mech-wasm --no-default-features --features browser_project
cargo test --offline --locked -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast -- --test-threads=2
export CARGO_TARGET_DIR="$PWD/target/draft16-capability"
cargo check --locked --offline -p mech-core --no-default-features --features no_std
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
for features in full_source full_compiler
do
  cargo check --locked --offline -p mech-runtime --no-default-features --features "$features" || exit 1
done
cargo check --locked --offline -p mech-engine --no-default-features --features semantic-compiler && cargo check --offline --locked -p mech-runtime --no-default-features --features full_source,resident-routing-source
export CARGO_BUILD_JOBS=3 CARGO_TARGET_DIR="$PWD/target/draft16-profile-checks"
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast --test resident_ekf_program_activation --test resident_ekf_program_execution --test canonical_document_state
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --test standalone_enum_documents --no-fail-fast --test resident_ekf_contract --test config_profile
cargo test --offline --locked -p mech-runtime --no-default-features --features full_source,resident-routing-source --test canonical_declaration_handoff --test canonical_document_outputs --test canonical_document_render --test canonical_source_index --test source_document --test canonical_config_profile --test config_profile --test source_acceptance --no-fail-fast
python3 -B scripts/check-program-artifact-contract.py && python3 -B scripts/check-type-system.py && python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
```

In a separate copy, redirecting four direct document entries through
collection, linking and checked graph emission passed 1,348 of 1,541
engine cases at `34525c7c26`. At `3acbae73f9` it passed 1,352 of 1,543.
Two existing cases recovered, covering a forwarded current-turn input
and a guarded activation. Both new tests passed. No previous pass failed.
The 191 remaining failures include missing environment and diagnostic
information in the experiment itself. They measure the risk of deleting
the current entry points. No trial switch is present in the branch.

#### Hosted checks on the preceding revision

The [run on e115dd2131](https://github.com/mech-lang/mech/actions/runs/52673936531)
had 34 passes, ten failures and one skip. The
[browser](https://github.com/mech-lang/mech/actions/runs/52673936531/job/163011982504)
and [native plan](https://github.com/mech-lang/mech/actions/runs/52673936531/job/163011982065)
failures above have local regression coverage.
[Same-binary tests](https://github.com/mech-lang/mech/actions/runs/52673936531/job/163011982084)
passed 38, failed 35 and ignored two in the hosted artifact suite.
Fourteen failures report an integer selector error in `frequencies`.
The [CLI selection](https://github.com/mech-lang/mech/actions/runs/52673936531/job/163011982200)
listed 101 ignored cases where the check expects three.

Compared with `54b7bcdbbd`, the
[codegen job](https://github.com/mech-lang/mech/actions/runs/52673936531/job/163011875014)
reported the same 1,435 PolyBench entries and one template comment.
The [Windows checkout](https://github.com/mech-lang/mech/actions/runs/52673936531/job/163011981964)
had the same 29 filename errors and the
[hosted checkout](https://github.com/mech-lang/mech/actions/runs/52673936531/job/163011982187)
again timed out. [Architecture](https://github.com/mech-lang/mech/actions/runs/52673936531/job/163011982232)
reported 3,278 formatting differences across the same 356 files.
The static summary and PR gate also failed. These comparisons alone
do not establish which parent introduced a failure.

### Index, text and tuple selection

[Issue #1034](https://github.com/mech-lang/mech/issues/1034) remains
open. This range starts at `88fdc909c7`. The native comparison below
uses the same local cases at both ends. Hosted checks are deferred.

#### Where each decision lives

* In `6d79f6fa14`, `[keys[i] | i <- order]` previously failed at the
  subscript when `sequence/sort-indices` produced `index`. The old
  `axis_ordinal` exception moved to `Frame::ordinal`. Scalar and vector
  selections retain the original kind in the checked instruction.
  `Verify::operand` verifies the selector and `Scalars::index_ordinal`
  no longer assumes an arithmetic operand. The optimized `keys[order]`
  then reached `access/columns` but failed to bind its string layout.
  `bind_string_vector_access` delegates a single row or column to
  `bind_string_gather` after checking the element and both shapes.
  Counts 4, 8, 8 with keys a, z, c yield c, z, a through the loop,
  vector, explicit row and explicit column forms.
* In `94e331936c`, a text range used to reach matrix selection during
  checking. `Frame::selected` and `CheckedAxes::result` now check text
  positions, masks, ranges and full selections. `Scalars::resolve_cell`
  sends text to `select_values`. `element_kind` and the ordinary
  collection builder iterate the current graphemes without deriving a
  length from bytes. The older rejection of `-1<i64>` on nonempty text
  conflicted with `mech_core::relative_positional_index` at `0d3ea8d105`.
  The updated control accepts the last grapheme and still rejects −1 on
  empty text and −4 on three graphemes.
* In `16f268f1c9`, machine outputs and guarded tuple matches previously
  stopped at unsupported tuple syntax or a literal-only arm check.
  `DeclaredFsm::check_operands` delegates tuple payloads to
  `MachineArm::tuple_bindings`, which shares `binding_pattern` and
  `GeneratorPattern::project` with comprehensions. `Module::lower_match_arm`
  retains field positions. `Frame::match_arms` binds names for the guard
  and result and removes them on exit, including a false guard.
  `CheckedMatch::validate` checks the order before `Scalars::match_result`
  emits bindings. Effectful tuple captures and more general nested
  match patterns remain outside this change.
* In `a4ec07fe96`, `x<u64> <- parsed` previously failed at the pattern.
  Accepting the syntax alone exposed a second lookup of local aliases
  during graph generation. `binding_pattern` retains the annotation from
  the module. `GeneratorPattern::project` distinguishes a binding of the
  option itself from a binding of its payload. The latter can skip an
  item, so the source width cannot establish the result width.
  `PatternScope::annotation` uses the checked field schema during the
  ordinary lexical collection walk. That path no longer sends a linked
  annotation to `annotation_schema_draft` for another lookup.
  `CheckedCast::initializer` uses `mech_core::plan_checked_store` for
  a text matrix stored as optional numbers. A typed numeric loop over
  text lines uses the same plan and `apply_resolved_conversion`.
  The verifier rejects a missing parse or a lost filter before emission.
  The two spellings produced widths 2, 0 and 3 over successive turns
  with optimizations both off and on, before and after decoding.
  Direct documents still discover text conversions independently in
  `numeric_text_generator`.

#### Native launcher and factory selection

[Issue #1055](https://github.com/mech-lang/mech/issues/1055) tracks the native cases.
The launcher failure on the original #1029 stopped before the count
check. At `2c084ec712`, the test expected the shared decoder but the
launcher cloned the schema table. The local #1029 rehearsal fixed
that in `e7131b9408`. Its two-line change is also on this branch as
`5ebc679f10`. The same resource image, expected revision and schema
owner reach `decode_build_owned_image_with_shared_schemas` before
capture. The previous `decode_build_owned_image` call and table copy
are gone from the hosted launcher.

This exposed a second failure in the Draft 16 layer. The test expected
the 20 native factories used by the earlier compiler. In separate
copies, logging the selected factory paths for the same k-nucleotide
input at parent `63d62d9512` and at the rehearsed Draft 16 tree
`d053e7c1e4` showed one addition, `NUMERIC_REQUIRE_FINITE`, and no
removals. In `5e2e3c67b7` the launcher test requires 21 operations
and explicitly checks `core/require-finite`. It retains the checks for
unneeded arithmetic factories, registration, ordering and pins.
The test runs on both original and decoded artifacts. No changes were
made to floating-point policy.

#### Code and test changes

The split includes inline tests in `verify.rs` and `comprehension.rs`.
The range totals compare the endpoints, so edits to a new test between
commits only count once.

| Revision | Production added | Production removed | Tests added | Tests removed |
| --- | ---: | ---: | ---: | ---: |
| `6d79f6fa14` | 70 | 34 | 110 | 1 |
| `94e331936c` | 80 | 15 | 122 | 11 |
| `16f268f1c9` | 122 | 32 | 128 | 0 |
| `a4ec07fe96` | 285 | 61 | 128 | 9 |
| `5ebc679f10` | 2 | 2 | 0 | 0 |
| `5e2e3c67b7` | 0 | 0 | 7 | 1 |
| Range | 553 | 138 | 487 | 14 |

`git diff --numstat 88fdc909c7 5e2e3c67b7 -- src hosts` produced the following.

```text
2  2  hosts/gpu/src/native_artifact/launch/hosted/mod.rs
7  1  hosts/gpu/tests/support/canonical_hosted_factory_linkage.rs
172  35  src/engine/src/draft16/aggregate.rs
21  2  src/engine/src/draft16/call.rs
5  0  src/engine/src/draft16/eval.rs
86  23  src/engine/src/draft16/instruction.rs
14  0  src/engine/src/draft16/machine.rs
29  11  src/engine/src/draft16/operands.rs
177  17  src/engine/src/draft16/verify.rs
31  0  src/engine/src/resident/numeric/mod.rs
78  19  src/engine/src/source_semantics/comprehension.rs
21  13  src/engine/src/source_semantics/document_fsms.rs
35  13  src/engine/src/source_semantics/typed_aggregates.rs
17  5  src/engine/src/source_semantics/typed_scalar.rs
107  0  src/engine/tests/canonical_source_semantics.rs
70  11  src/engine/tests/canonical_string_selection.rs
68  0  src/stdlib/tests/sequence_sort.rs
100  0  src/stdlib/tests/string_generators.rs
```

The pinned `7e6bf7f6fa` inventory has seven files and 4,754 lines.
The retirement audit exited 1 at all six revisions. The remaining
three files have 5,504 lines at `a4ec07fe96`. The three references
to `compile_checked_calls` and `compile_checked_graph` still need
review. Document entry selection and independent declaration,
capture and catalog decisions remain open.

#### Local compiler and native checks

At `a4ec07fe96` the production engine passed 1,558 tests.
Runtime passed 1,790,
including 391 graph tests, with one manual profiler ignored.
The source-only run passed 297 overlapping tests. The standard library
passed all 15 sort tests and ten string generator tests. Both architecture
scripts and 81 architecture tests passed. Six engine feature
configurations and the core `no_std` build passed.
The ledger still records 282 of 283 required groups complete. Its
reference audit checked 577 completed rows. The four additional partial
rows link 13 separately verified tests to their source revisions and
passing logs.

On the same Mac, the 76-case native artifact test binary went from
38 passed, 36 failed and two ignored at `3acbae73f9` to 55 passed,
19 failed and two ignored at `a4ec07fe96`. Seventeen cases recovered.
No passing case started failing. Of 15 failures initially reporting
an integer selector in `frequencies`, 14 passed. Both the complete
k-nucleotide CLI test and the 100 and 400 stage test ran. At this revision the
remaining case in that group reached the launcher assertion in `canonical_hosted_factory_linkage.rs`.

After both launcher changes, `5e2e3c67b7` and the rehearsed #1030
source tree `7a06784c09` each passed 56, failed 18 and ignored two.
The same 18 names failed on both. This restored all 15 cases that had
stopped at the selector and 18 total, with no new failures. The two
explicit performance runs remain manual. Four failures now reach
`records_sort-indices(...)`. Other cases still require set conversion,
optional and enum matching, lexical captures or changes to lowering.
These results cover the selected tests on macOS.

A private index applied the source increment to both rehearsed layers.
Independent merges produced the same trees. The launcher change was
already present on the parent. The MachSuite tree at `4920bf4e27`
merged cleanly in memory. The original #1031 tip still conflicts in
`hosts/gpu/examples/polybench_qualification.rs`. The frozen #1000 and
#1001 heads still have five content conflicts. No source branch was
rewritten in this rehearsal.

An isolated copy redirected four direct document entry points through
the checked path. It passed 1,370 of 1,558 engine tests, up from
1,352 of 1,543. Three existing cases recovered. These covered aliases
on generator bindings, forward comprehension clauses and structured
machine states. All 15 added cases passed. The remaining 188 failures
include gaps in the experiment's own setup. The switch is absent from
the branch. Those 188 failures and the 19 native failures measure
different things and cannot be added.

#### Reproduction

The native runs used separate source copies with the same pinned
toolchain. The large PolyBench qualification archive was excluded.
The compiled inputs, native test sources and manifests in those copies
were compared against their Git trees.

```sh
export MECH_REQUIRE_GPU=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_BUILD_JOBS=3
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast --test resident_ekf_program_activation --test resident_ekf_program_execution --test canonical_document_state --test canonical_string_selection
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --test standalone_enum_documents --no-fail-fast --test resident_ekf_contract --test config_profile
cargo test --offline --locked -p mech-runtime --no-default-features --features full_source,resident-routing-source --test canonical_declaration_handoff --test canonical_document_outputs --test canonical_document_render --test canonical_source_index --test source_document --test canonical_config_profile --test config_profile --test source_acceptance --no-fail-fast
python3 -B scripts/check-program-artifact-contract.py && python3 -B scripts/check-type-system.py && python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 scripts/draft16_progress.py --check --audit-references
for features in source resident-artifact resident-artifact,quantity-arithmetic compiler full_compiler
do
  cargo check --locked --offline -p mech-engine --no-default-features --features "$features" || exit 1
done
cargo check --locked --offline -p mech-engine --no-default-features --features semantic-compiler && cargo check --locked --offline -p mech-core --no-default-features --features no_std
cargo +nightly-2026-03-03 test --locked --offline -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy --test sequence_sort --test string_generators -- --test-threads=1
cargo +nightly-2026-03-03 test --locked --offline -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy --test canonical_hosted_artifact -- --test-threads=1 --nocapture
git ls-tree -r --name-only 7e6bf7f6fa -- src/engine/src/source_semantics/ | grep '/typed_.*\.rs$'
python3 "$HANDOFF/landing/stack_audit.py" --retirement HEAD
```

### Collecting scalar sets into rows

[Issue #1034](https://github.com/mech-lang/mech/issues/1034) remains
open. At `19c538eed8` the checked path rejected a sequence receiver
for a set during aggregate conversion. A local annotation also stopped
at `CheckedCast::new`. In `c05afdc1ed`, both `CheckedCast::initializer`
and `CheckedCast::new` call `collect_set`. For a compatible scalar key
and an open row, the plan records a single row and a fresh width.
The verifier recomputes that decision. It rejects a forged fixed width
even when the set literal happens to have that many elements.

`Scalars::checked_value`, local casts and typed generators now use
`Scalars::checked_cast` in place of three separate calls to
`apply_resolved_conversion`. The collection case goes through
`conform_schema_draft` to the existing `SemanticBuilder::set_row`.
The builder owns ordering and the output width. The two forms preserve
canonical order and deduplication. An empty selection produces a row
with zero columns. The controls exercised both optimization settings
and both original and decoded artifacts.

The local native run went from 56 passed, 18 failed and two ignored to
57 passed, 17 failed and two ignored. The standalone recursive word
sequence and direct set case now passes. Across the full comparison
from `3acbae73f9`, 19 of the 36 failures recovered and no previous pass
failed. In the set algebra example the diagnostic moved from
the receiving declaration to native lowering of `set/difference`.
The result bound refers to a parameter while the left input is a union
with a sum as its bound. In two other examples the attempted conversion
has optional numeric keys. This change does not discard absent values
or bypass the native schema checks. [#1055](https://github.com/mech-lang/mech/issues/1055)
tracks the remaining native work.

The production engine passed 1,560 tests. The runtime passed 1,790
including 391 graph tests, with a manual profiler ignored.
Both architecture scripts and 81 architecture tests passed. The ledger
audit verified references for 577 completed rows. The new partial row
was checked against three test definitions and their passing logs.
A separate copy with the four direct entry points redirected passed
1,372 and failed 188. Both new cases passed. The same 188 names failed
as before, but `sequence_annotations_collect_runtime_sized_set_algebra_results`
moved from an incompatible aggregate to missing visibility of
`set/difference` in the experimental entry. The experiment is absent
from the production tree.
The retirement audit still identifies the three remaining files
and three call or definition sites. Those files total 5,520 lines
against 4,754 across seven files at `7e6bf7f6fa`.

Production added 107 lines and removed 47. Tests added 62 and
removed one, including inline verifier controls.
`git diff --numstat 19c538eed8 c05afdc1ed` produced the following.

```text
7  2  src/engine/src/draft16/aggregate.rs
9  1  src/engine/src/draft16/eval.rs
42  11  src/engine/src/draft16/instruction.rs
4  4  src/engine/src/draft16/mod.rs
39  1  src/engine/src/draft16/verify.rs
1  6  src/engine/src/source_semantics/typed_aggregates.rs
44  23  src/engine/src/source_semantics/typed_scalar.rs
23  0  src/engine/tests/canonical_source_semantics.rs
```

The engine, runtime and native artifact runs used the same commands,
features and toolchains as the [preceding checks](#reproduction). The set cases are in
`canonical_source_semantics`, the engine library and
`canonical_hosted_artifact`. Hosted CI remains deferred.

### Compiler checkpoint history

#### Published combined candidate

The [review branch](https://github.com/mech-lang/mech/tree/codex/v0.4-compiler-integration)
starts from [`b195551e26`](https://github.com/mech-lang/mech/commit/b195551e263a777df5dc8d37855427d0b9000d54).
The draft PR and integration target keep their own heads. The following
commits are in the ancestry of the published candidate.

| Checkpoint | Commit | Git tree |
| --- | --- | --- |
| Net profile and definition budget, #1001 | `b9f5f29025` | `b83b34af37645f8b6a7ba9959b0c35d44f4ab195` |
| Native launcher and shared decoder, #1029 | `066178efe5` | `86db3f54aba10af815a3d90210e861eeadd795c0` |
| Checked compact invocation, #1024 | `ae8dd08283` | `d8655ab95909ee7460226ed5316abb4dba7b20a3` |
| Draft 16, #1030 | `fe2bc16295` | `ae47739b2366d2f0dc2cf0a60894e82006ad8a8d` |
| Arrays, #1031 | `f1fcbcf70e` | `6c6604c3f4069d315e023227c752b6744c8b5710` |
| Loops, #1020 | `bb124d87bc` | `3f4b926eb22b02c55bf08bfa1e4c8114b3924b0e` |
| Shared contracts and emission | `d3186ae295` | `2aa430a79ab67be92e421373d97c262dd7b6a8f3` |
| Unified output ownership | `e74bd34108` | `766f482343321d9e88f40897a5cf522ed34d2853` |
| Initial public checkpoint | `6dcd7a1260` | `52e416dd7892263e8bb1157b5f020022d639de72` |
| Activation follow-up | [`40f5da1f29`](https://github.com/mech-lang/mech/tree/40f5da1f29c418e2af3c5f586e22760cd13c2e90) | `9e5fdbae4a9de6815e797ab6dfbe83700d0bcbde` |
| Shared schemas and publication | `d0c757cd1b` | `2867f8141acde3bc3c90dde93cc23a69d8180d75` |
| Common activation root selection | `5c8cfbe4cd` | `4d174c58a93fa86b21ab6c413f4e8b5214218aaa` |
| Snapshot replay and owner checks | [`6d6bbadf67`](https://github.com/mech-lang/mech/tree/6d6bbadf67b5e94f3c7f70dcce98e9595c646f0e) | `de6f32adbbfe471dd1ae0b1e70918c0d0b0926f1` |
| Matrix axes in tuple and function types | `9ecf8eb4c7` | `48e858216c6bf412db6678ae66135e69f05e2d9c` |

##### Matrix axes in value positions

Draft #1030 at `403f5ebfc9` and the combined tree at `9ecf8eb4c7`
passed the same focused checks. The core parser keeps a pair of matrix
axes in one field and leaves the next field, result and temporal clause
intact. The two new tests are `matrix_axes_end_before_the_next_tuple_member`
and `matrix_axis_commas_are_local_to_their_value_position`.

```sh
cargo test --offline --locked -p mech-core --features full,semantic-compiler,serde --lib
cargo check --offline --locked -p mech-core --no-default-features --features no_std
cargo test --offline --locked -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
```

##### Rechecking the combined compiler

The engine and runtime changes through #1030 at `20f80a7bfc` are present
in `6d6bbadf67`. The following differences mattered when testing beyond
the seven review cases.

- At `d0c757cd1b`, eight engine and nine graph tests failed. Some fixtures
  expected a literal to arrive on a step. Those fixtures now declare a
  tick or supply a versioned packet. Separate controls keep fixed values
  dormant. Dense ingress was also skipping the sparse path's activation
  root selection. Both now select from the same admitted occurrences.
- At `5c8cfbe4cd` all 470 graph tests passed but 48 runtime library
  tests failed. Treating a driver as evidence of a new version prevented
  authorized snapshot reads. A driver can wake the coordinator. The
  version determines whether an observation occurred. An explicit step
  can still sample an authorized capture. Four replay cases then exposed
  a further distinction between a capture-only publication with no batch
  and the following explicit snapshot. Replay now checks the actual batch
  at the corresponding turn and still rejects conflicting data.
- The engine owner test uses the intrinsic source catalog for its shape
  query. The owner profile passed 669 tests. The CI guard checks exercise
  both paths through the effective condition. Hosted checkout and Windows
  path settings still need the corresponding hosted jobs.

| Suite on `6d6bbadf67` | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| Engine, full compiler and resident artifact | 1,886 | 0 | 1 |
| Runtime library | 1,001 | 0 | 1 |
| Draft 16 runtime graph | 470 | 0 | 0 |
| Source acceptance | 69 | 0 | 0 |
| Apple M3 development harness, selected temporal and activation cases | 64 | 0 | 0 |

The two ignored cases require an explicit legacy capture directory and
manual source profiling. The M3 run took 325.02 s with hardware required.
It filtered out 423 tests. C1 produced 30 from three snapshots, one firing,
zero guard evaluations and zero kernels on the GPU executor in each route
and optimization setting. The unannotated orbits source control with
optimization off used 3,420 kernels and 3,420 readbacks. The annotated
optimized flight bytecode ran 12 frames with 16 checks, nine deliveries,
27 GPU kernels and 27 readbacks. These counts describe different workloads.
They establish placement for the tested paths only.

Run the following at `6d6bbadf67`, in addition to the release gates.
These are development profiles on the Apple M3. The hardware selection
covers temporal and activation tests. Counts from overlapping test
selections stay separate.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
CARGO_TARGET_DIR="$PWD/target/full-source-runtime" \
  cargo test --offline --locked -p mech-engine \
  --features full_compiler,serde,resident-artifact,mech-core/full --tests --no-fail-fast
CARGO_TARGET_DIR="$PWD/target/graph-tests" \
  cargo test --offline --locked -p mech-runtime --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute,resident-recovery \
  --lib --test draft16_graph --test source_acceptance --no-fail-fast -- --test-threads=3
MECH_REQUIRE_GPU=1 CARGO_TARGET_DIR="$PWD/target/graph-tests" \
  cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features \
  --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu,mech-gpu/resident-recovery \
  --test draft16_conformance --no-fail-fast -- --nocapture --test-threads=1 temporal_ activation_tree
```

##### Activation follow-up evidence

The companion patch was unavailable. Two engine and five runtime probes
recreated from the review failed against `e74bd34108`. These are the first
seven follow-up probes from `cf21ec7fae`. The review's uncompiled test
predictions and the compiler results are separate evidence.

At `40f5da1f29` the combined build includes the compiler changes through
`3840b09f7b` on #1030. All nine selected engine activation tests, 18 selected
document tests, 60 runtime tests and 619 syntax tests passed.
All 63 selected tests passed in the Apple M3 development harness in
489.36 s with required device availability. C1 recorded three snapshots,
one firing, zero guards and zero kernels on the GPU executor. The orbits
source control with optimization off recorded 3,420 GPU kernels and 3,420
readbacks. These are different workloads.

| Evidence | Result |
| --- | --- |
| Formatting-only replacement | After a(2), insert blank lines, migrate with an explicit state map and send c(10). The retained alternative still produces 12. |
| Unit and provider changes | Holding 100 cm cannot silently produce 100 m. Changing the endpoint alone also rejects strict replacement. The previous published hash survives. Reset waits for both inputs. |
| Repeated pattern names | A length and acceleration produce a static error. One meter matches 100 cm and fails against 1 cm. The ordinary equality decision precedes the authored guard. |
| Selected blocks | [Split state](../../../src/engine/tests/fixtures/activation/split-state.mec) emits 20, 23 and 46. The joint arm writes both slots in a single firing. |
| Aliases and attempts | An immutable GPS alias and the IMU contribute two checks on failure and two on retry. Success publishes 12. The alias inherits the original read only. |
| Explicit step | A fixed 7 stays dormant while tick increments the counter from zero to one to two. A user-defined tick still follows ordinary admission. |
| Prior activation controls | All eight C traces, sparse captures, version refusal, guarded failure, suspension, recovery and retry remain in the runtime filter. |

Source offsets no longer determine choice identity. The retained owner
compares the ordered tree and mapped destinations alongside input roles,
schemas, unit keys, shape and resolved observation contracts. Checkpoint
restoration still checks the program revision and retained layout. The
compiler removed the same-target and single-assignment restriction from
the activation adapter. Match arms now use the ordinary block checker,
lexical scope and publication operations. The ordinary producer path
preserves the admitted input through finite-value checks. In the intermediate
build `9af9ac4b58`, all five new runtime cases passed while 12 existing
temporal cases failed. The intermediate build was withheld from the review branch
until `40f5da1f29` passed the full filter.

The additional [block rollback test](../../../src/engine/tests/fixtures/activation/block-retry.mec)
first tried to read an output before any successful pairing. Seeding an
observable result of 78 exposed a separate retry failure. A capture-only
packet was discarded when the next body rejected. At `eb8b8a0ae2` the
resident coordinator consumes those packets at publication. The probe
checks that a failing guard and a failing division after a write each
leave the two states at 7 and 8. Retrying the same second arrival then
produces 23. The next fallback produces 24. No rejected occurrence
becomes a new sample.

##### Follow-up schema measurements

At `0025c8aceb` on #1030, the canonical artifact revision consumes a
stream of the original bytes. Constant axes no longer force a rewrite
of closed shared choices. Tiny variant sets use bounded pairwise name
checks. The scalar bound on schema bytes remains 512 per producer. A
fixed row also budgets the encoded matrix schema where revision 25 stores
a leaf, including the simultaneous alternative and projection. The
first fixed-row test used the scalar bound and failed at 8,507 bytes.

| Input | Grouping | Allocation requests | Cumulative bytes | Compile µs | Schema bytes | Wire bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 4 scalar | Left | 6,553 | 2,281,040 | 23,246 | 1,223 | 5,653 |
| 8 scalar | Left | 12,521 | 3,742,628 | 41,938 | 2,534 | 8,037 |
| 12 scalar | Left | 55,770 | 17,696,106 | 255,306 | 3,822 | 10,389 |
| 16 scalar | Left | 689,677 | 230,814,042 | 3,291,137 | 5,128 | 12,773 |
| 32 scalar | Balanced | 41,338 | 9,912,445 | 101,252 | 8,900 | 20,893 |
| 16 rows of four | Left | 5,414,366 | 587,493,628 | 7,980,507 | 8,507 | 16,189 |
| 32 rows of four | Balanced | 99,893 | 15,137,787 | 169,632 | 13,495 | 25,485 |

These are individual debug observations on the calling thread under
concurrent build load. They do not measure peak memory. Both scalar and
fixed-row chains of 17 inputs hit the unchanged 262,144 expansion limit
before payload construction. The 32-leaf balanced tree is a different
source program with different tags. The compiler never reassociates it.
All accepted samples survived bytecode round-trip. Compilation still
allocates heavily at the left-associated boundary.

##### Native integration status

At `dd083e2016`, both composition test callers use the shared phase
policy. 107 selected GPU library tests passed, one failed. The memory
contract passed. The linked checked-invocation test passed from source
and bytecode with the same runtime host digest. Four scalar calls cost
147 work each, 588 cumulatively, with zero allocation attempts. The
denied append spent 17,781 work and released all 1,368 bytes of
infrastructure. The retained six bytes fell to zero on drop. That
run failed the fixed-loan witness, the large scan parser test, the
sampler setup limit and the level-six round trip. A follow-up run reproduced the setup refusal at 1,000,016,375
units of requested work against a limit of 1,000,000,000. The released
budget remains unchanged. The source sampler passed zero and duplicate
inputs, then stopped at the 4,097-input case capped to 4,096. The recursive
carrier packs a row with a known first axis on entry and two open axes
on return. The different field schemas prevent private frame selection.
The canonical pack then charges repeated setup work. Retain the exact
frame check and the original limit while reconciling the two schemas.

Use the commands under [Replay commands](#replay-commands) at the listed
revisions. For `40f5da1f29`, include both `activation_trigger` and
`temporal_` in the engine filter. The hardware harness uses a separate
profile with `MECH_REQUIRE_GPU=1`. Each test run records its actual
selected inventory. Empty filters count as no evidence.


#### Shared compiler and compact invocation replay

**December 30, 2026** · The release target remains `b195551e26`.
These results separate the PR, the array and loop replay and the replay
that also includes checked compact invocation. A test on one tree gives
no qualification credit to a different tree.

##### Original hosted regressions

The unmodified
[word-set and open-matrix tests](../../../hosts/gpu/tests/support/canonical_hosted_thin.rs)
passed at the common parent `2c084ec712`. The first failures on the
reviewed line were both at `ea1a88af96` after `5f64daeb12`, while
resolving `cli/stdin`. Classifying only by pass and fail would have
attributed the later diagnostics to that earlier failure.

| Original case | First observation of the reviewed diagnostic | Repair |
| --- | --- | --- |
| `standalone_emits_word_set_algebra_and_sequence_conversion` | `19c538eed8` still rejected the aggregate. `c05afdc1ed` reached `WitnessTypeMismatch` at node 9. | `5d81665063` carries the solved upstream count bounds to the immediate native set operands. The output still needs its own bound. |
| `standalone_preserves_flat_length_through_an_open_matrix_state` | `6d79f6fa14` still rejected indexing. `94e331936c` reached `MatrixRequireWhole` at action 12. | `3fef33b98c` checks a bare comprehension literal against the declared numeric element before materializing it. A computed fractional result still needs the whole-number check. |

At `5d81665063`, the original two tests passed with source and decoded
artifacts. The full hosted suite recorded 65 passes, 9 failures and
2 ignored. Two assertions compare slot counts. The other seven concern
optional parse results, collection kinds or live captures.
[#1055](https://github.com/mech-lang/mech/issues/1055) tracks these
separately from the missing `matrix/horzcat` catalog entry.
The native engine profile passed 2,270 tests and the resident profile
passed 1,879. Each ignored one test. The hosted suite uses the native
benchmark policy and has its own test inventory.

The checked invocation line already had an exact public filter list.
At `b955360cac` both CI stages read that single validated list, retaining
the seventh Draft 16 unit contract. The harness must report exactly
three public process tests and all twelve child outcomes. The ten
receipt tests exercise the evidence checks. At `14bf044711` all seven unit cases,
three process tests and twelve receipts passed. The three process tests
took 648.08 s.

##### Projection cost

Starting with `360c2b4af9`, the core schema table retains canonical component
projections once per verified subtree. This removes the engine's
separate recursive retention walk. The code verifies the complete key
and schema before sharing. Wire lengths agree with the [previous
sample](#choice-growth-and-pending-storage).

| Producers | Allocation requests | Requested bytes | Compile µs | Schema bytes | Bytecode bytes |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 4 | 6,442 | 2,288,326 | 10,838 | 1,226 | 5,661 |
| 8 | 12,556 | 4,100,242 | 19,003 | 2,526 | 8,021 |
| 12 | 62,959 | 22,568,898 | 104,351 | 3,823 | 10,389 |
| 16 | 819,080 | 311,420,898 | 1,491,620 | 5,146 | 12,797 |

Each row is one debug run under load at `14bf044711` using the shared
allocation probe from the core suite. Counts cover cumulative requests
on the calling thread during parsing and artifact construction. Large
left-associated choices remain expensive. The table does not establish
peak memory, asymptotic behavior or a release timing result.
The four resident and five document tests selected by `activation_trigger`
passed at `14bf044711`. The guard against oversized expansions remains
in place.

##### Integration trees

The shared decoder change is in the published #1029 layer. The array driver
uses the public compiler for checked and IEEE arithmetic. The shape query
constructs a synthetic signature. The source functions keep their actual
temporal requirements. #1020 and #1031 now share one finite-matrix recipe
and one owner transfer. An unsupported layout remains eligible for
checked lowering. In the selected route the magnitude check must succeed
before descriptor publication. A masked phase records selected stores
and copies at their actual emission sites with the existing optional
observer.

| Layer | Replay before checked invocation | Replay with checked invocation |
| --- | --- | --- |
| #1001 | `b9f5f29025` | `b9f5f29025` |
| #1029 | `066178efe5` | `066178efe5` |
| #1024 | Omitted from this control | `ae8dd08283` |
| #1030 | `f0478cf1e5` | `fe2bc16295` |
| #1031 | `17a1f4a37c` | `f1fcbcf70e` |
| #1020 | `38549a5095` | `d3186ae295` |

The left column passed 80 filtered tests at `38549a5095`. These include
59 GPU library cases, 17 example cases, two original hosted cases and
one case each in engine and runtime. The filter selected zero tests in
`canonical_artifact_program`. This leaves checked invocation open.
The linked masked-map test observed 27 selected cells in three passes
and verified both the new and old matrices after failure and retry.
The finite-matrix test checks an unchanged output on failure, aliasing,
empty and odd inputs and one release on success.

The right column carries the checked entry, context reuse, prepared
sampler and library machinery. The numeric executable and package
commands use one source-or-bytecode selection. The compiler has one
typed backend selection. The compressor source lives in
`libraries/mechdeflate/mechdeflate.mec`. The loop header receives only the kernel authorized by the checked
read plan. A resumed latch contributes to the same owner and retirement
records as every other emission. The compact inventory counts trigger
nodes and protected uses. All six libraries, both native test targets
and the three examples passed `cargo check` together on `d3186ae295`.
The module layout, artifact contract, semantic authority, type-memory
boundary, type-system architecture and ten CLI evidence checks passed
on that tree.

The CLI library, build example and canonical native build test passed
`cargo check` at `d3186ae295`. The six mutation shards passed 405 tests.
The focused runs passed nine engine and 55 runtime cases. Two composition
test callers still supplied the previous Boolean phase policy. The
compiler accepted both after the phase update in `dd083e2016`.

At `e74bd34108` the packaged standalone test compiled with warnings
denied and passed the scalar (41), pair (45), grouped (48), inline (57)
and canonical (54) controls. The unsafe boundary check still flags the
build script at `hosts/gpu/build.rs` line 77. The combined release still
requires its distribution, hosted and platform checks.

##### Replay commands

Run in the recorded checkout with a separate Cargo target directory
per profile. The following filters intentionally select the same names
as the recorded control.

```sh
cargo test --offline --locked -p mech-engine --features full_compiler,serde,native-artifact,mech-core/full --tests --no-fail-fast
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --tests --no-fail-fast
cargo +nightly-2026-03-03 test --locked --offline -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy --test canonical_hosted_artifact -- --test-threads=1 --nocapture
cargo +nightly-2026-03-03 test --locked --offline -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy --lib --test canonical_hosted_artifact --test canonical_artifact_program --example polybench_qualification --example array_fp32 --example fused_qualification --no-fail-fast -- --test-threads=1 --nocapture standalone_emits_word_set_algebra_and_sequence_conversion standalone_preserves_flat_length_through_an_open_matrix_state finite_matrix require_finite qualification::tests nested_provider_values_are_checked_before_public_read checked_matrix_scans numeric_map_dots::cells compact::owner_flow compact::linear_map_body compact_range_runs compact_automatic_products packed_f32_blocks_select rectangular_numeric_maps:: native_artifact::program::prepare::numeric_maps::dots::cell_tests::
cargo +nightly-2026-03-03 check --locked --offline -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy --lib --test canonical_artifact_program --keep-going --test canonical_hosted_artifact --example polybench_qualification --example array_fp32 --example fused_qualification
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --test canonical_document_state --test activation_resident --no-fail-fast -- activation_trigger --nocapture --test-threads=1
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute,resident-recovery --test draft16_graph --no-fail-fast -- activation_tree temporal_ --nocapture --test-threads=1
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu,mech-gpu/resident-recovery --test draft16_conformance --no-fail-fast -- --nocapture --test-threads=1 temporal_ activation_tree
cargo test --offline --locked -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --test canonical_document_state --test activation_resident --no-fail-fast -- --test-threads=1 activation_trigger temporal_ --nocapture
cargo +nightly-2026-03-03 test --locked --offline -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy --lib --test memory_contract --test canonical_artifact_program --no-fail-fast -- --test-threads=1 --nocapture every_maintained_runtime_entry_declares_one_closed_memory_class compact_runtime::bounded compact_runtime::f64_output compact_runtime::byte_context production_reads::tests:: adopting_a_pair_transfers_both_slots recipe_binds_the_exact_current_source_values compact::phases::function::tests:: compact::compile_jobs::tests:: compact::inlining::tests:: compact::phases::private::tests:: compact::phase_bodies::tests:: compact_runtime::owner_registry:: compact_runtime::zero_pages:: compact::prepared_sample:: compact::checked_entry::work_function:: checked_nested_byte_table_executes_sampler_in_source_and_decoded_forms checked_block_scan_production_premises_follow_the_public_caller compact_checked_invocation::linked_source_and_decoded_checked_calls mechdeflate_level6_roundtrips_blocks_and_preserves_prefix
python3 -B libraries/mechdeflate/tests/check_fixed_bound.py
python3 -B libraries/mechdeflate/tests/check_stored_bound.py
python3 -B scripts/check-rust-module-layout.py
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/tests/test_canonical_cli_ci.py
```

Keep C-0603, T01–T22 and A01–A12 open. Recheck source, artifact,
decoded, standalone, hardware placement, transactional recovery and
release measurement on the same candidate before landing.


#### Activation review and stack replay

**December 30, 2026** · [#1076](https://github.com/mech-lang/mech/issues/1076)
tracks the activation gate. The review described an external patch that
was absent from this checkout. The regressions below reproduce the
specified observations in the production suites. They include a separate
control for a locally bound `tick`. The existing
[fixtures A–E](../../../src/engine/tests/fixtures/activation) are unchanged.

| Probe | Earlier observation | Checked behavior |
| --- | --- | --- |
| Explicit replay | A deferred proof could be discarded while the reused version still scheduled another observer. | At `aa8e80babf` the coordinator rejects the stale batch before installing captures. An absent version remains lazy until a protected read. |
| Units | Opening an enum erased the physical kind of a projected number. | At `92691bc733` the common matcher follows variant and tuple fields. The GPS arm forwards meters. Adding meters to acceleration fails at line 7, byte 38 and byte 43 in the nested case. |
| Step | A packet appeared as a joint arrival with the implicit step. | An ordinary packet produces `:a(7)`. A requested step produces `:tick(true)`. A bound Boolean called `tick` still carries false. |
| Capture | A rejected first `b(true)` leaked into a later guard and produced 102. | With no committed b the selected guard rejects the read. With committed false, aborting true and submitting a(2) yields 2. |
| Joint input | Only unpacked fields carried both current observations. | Direct conjuncts and destructured inputs both need their two live checks. A waiting comma child supplies no current guarantee. |
| Migration | Replacing an identical handler dropped its pending value. | After a(2), identity migration and c(10) produce 12. Reversing the alternatives fails strict migration before publication. |

[Engine tests](../../../src/engine/tests/activation_resident.rs) exercise
source and decoded graphs. [Public document tests](../../../src/engine/tests/canonical_document_state.rs)
cover the unit diagnostics. [Runtime tests](../../../src/runtime/tests/support/activation.rs)
cover the five admission, evidence and capture probes. The publication,
capture, check and migration changes are at `92691bc733`. Corrections at
`796abda840` and `b9f0c30d1c` keep optional presence and empty explicit
steps working. The paired-axis scanner repair from `f9ece938a5` is in
`c0c6e8f89f` with temporal split tests. The public driver subsequently
exposed a separate shape problem. At `f4817f4162` a paired selector
constrains an open matrix to two live extents. Its row block and column
control pass source and bytecode construction.

##### Choice growth and pending storage

At `86eb0f59d0` the checker shares child evidence and coverage spaces.
The artifact shares enum tables. A second disjunction uses graph revision
25 with backward references. The decoder rejects cycles, forward references
and excessive expansion. Single-choice C still uses revision 24.

| Producers | Earlier compile bytes | Compile requests | Compile bytes | Compile µs | Schema bytes | Bytecode bytes |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4 | 2,587,195 | 6,835 | 2,329,239 | 37,286 | 1,226 | 5,661 |
| 8 | 16,911,503 | 18,129 | 5,343,019 | 23,171 | 2,526 | 8,021 |
| 12 | 358,844,971 | 169,780 | 55,654,359 | 169,710 | 3,823 | 10,389 |
| 16 | 7,803,927,607 | 2,735,226 | 1,061,741,859 | 3,025,377 | 5,146 | 12,797 |

These single debug observations count cumulative allocator requests on
the calling thread through artifact construction. The earlier 16-leaf
run took 21.853421 s and produced a schema section of 30,957,453 bytes
that exceeded admission. The current wire round-trips at every measured
size. The 32-leaf control refuses structural expansion before construction.
The 16-leaf allocation volume remains expensive. These trials establish
neither peak resident memory nor a release-build speedup.

For C the tracked bytes were 19,554 before waiting, 22,743 with one
pending child, up to 25,932 during replacement and 32,310 at pairing.
After 256 commits, 255 aborts and one refused allocation, dropping the
instance left zero charged bytes. Firing, guard evaluation and delivery
are independent. See the [eight traces](#committed-results) for C.

##### Reproduction

```sh
cargo test --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --test activation_resident --test canonical_document_state --no-fail-fast -- activation_trigger --nocapture
cargo test --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute,resident-recovery --test draft16_graph --no-fail-fast -- activation_tree temporal_ --nocapture
MECH_REQUIRE_GPU=1 cargo test --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu,mech-gpu/resident-recovery --test draft16_conformance -- --nocapture --test-threads=1 temporal_ activation_tree
python3 scripts/draft16_progress.py --case C-0603
python3 scripts/draft16_progress.py --check --audit-references
```

The resident profile at `b9f0c30d1c` passed 1,876 tests with one ignored.
The locked comparison recovered all 188 failures and lost no earlier pass.
All 619 syntax tests passed. The six local mutation shards passed
68, 68, 68, 67, 67 and 67 tests in index order. The mutation repair at
`e65860bf4d` removes one checked join at a time and tests the multiline
guard. Track the missing `matrix/horzcat` declaration independently. The
extended core run also found the explicit F64-to-R64 cast policy failure
on the pre-repair control `7e9be88de4`.

The resident suite at `00e30616d8` passed 1,877 tests and ignored one.
The subsequent change at `6313f133e1` updates a runtime test constructor.
The CPU recovery suite recorded 464 passes before the optional refinements.
The Apple M3 run started at `b9f0c30d1c` and finished after the two
native buffer-frame iterator edits at `b1e8f74c49`. It passed 58 tests.
Treat this as a development run and repeat on a fixed candidate.

The M3 log has 48 route, optimization, executor and annotation combinations
per program for flight, EKF and array orbits. In optimized GPU flight,
both versions made 9 deliveries over 12 frames with 30 nodes, 30 slots,
63 device lanes and 27 kernels. The qualified program ran 16 live checks
and the plain program ran zero. EKF and orbits used 855 and 3,420 device
lanes respectively. Fixture C executed on the shared resident path with
zero device kernels. This gives no standalone activation claim.

The local replay starts on `b195551e26`. It preserves the target profile
limits in `b9f5f29025` and reaches `4e89803842` after native packaging.
The compiler replay is `1a6fadd1e2`, followed by arrays at `b193dd3938`.
The original array helper selected its own environment and linked a
program. Its successor sends both arithmetic choices through the public
compiler. Only the synthetic grid query receives empty temporal contracts.
On `99c50e4eb1` 22 of 23 example tests passed. The packed f32 row block
failed at line 2, byte 3. At `b193dd3938` all 23 passed, including
the 2 × 3 output, negative zero, width checks and both arithmetic choices.
The combined loop and array candidate at `ae3a3a6a0e` still needs
separate qualification.

In the checked invocation comparison, 24 distinct commits on the seven
diverged lines lie outside `0dcba62963`. Seventeen have patch equivalents
on that line and four are merges. The remaining three cover the offline
dependency pin, mutation checkout and generated invocation driver.
This ancestry check cannot certify the exported entry, budget denial,
charged context reuse, prepared sample or second compressor. Keep
[#1073](https://github.com/mech-lang/mech/issues/1073) open.

#### Activation triggers and pattern matching

**December 30, 2026.** [Typed triggers](https://github.com/mech-lang/mech/commit/cc1cfb24227e0b9a4a4dc9a0ed51960f13ebf008)
and [resident state](https://github.com/mech-lang/mech/commit/82106f27d4387932ef1b1b9953c4c8f0d4b06025)
extend [Revised Proposal A](../draft16-temporal-coeffects.md#1194-activation-conformance)
under [#1032](https://github.com/mech-lang/mech/issues/1032). All
12 activation cases have partial evidence. T01–T22 keep their own
denominator. The historical rows and the original 283 groups retain
their earlier meaning.

The parser originally rejected `~> c, (a || b)`. A retained tree
replaces the printed event name. The checker types the emitted subject
once and retains the unit of each tuple member. A pattern no longer
evaluates the trigger a second time. An immutable alias keeps the
producer identity while the arm keeps its source label. The resident
plan distinguishes a scheduled reduction from an enabled body. Graph
revision 24 encodes that reduction. Earlier graphs keep their existing
revision when the new operation is absent.

##### Committed results

The [five fixtures](../../../src/engine/tests/fixtures/activation) run
through [the public runtime](../../../src/runtime/tests/support/activation.rs)
from source, compiled artifacts and decoded bytecode, with optimizations
off and on. A and B distinguish observers, Boolean false, simultaneous
tags and a fallback. D covers all six arrival orders, two cycles and
changes to the sampled limit. E produces 11 m, and swapping acceleration
and position is a static error.

| C input sequence | Observed payload | Firings | Result | Trigger snapshots |
| --- | --- | ---: | ---: | ---: |
| a(2) → b(3) → c(10) | `(10, :b(3))` | 1 | 30 | 3 |
| b(3) → a(2) → c(10) | `(10, :a(2))` | 1 | 12 | 3 |
| {a(2), b(3)} → c(10) | `(10, :both((2, 3)))` | 1 | 15 | 2 |
| {a(2), b(3)} → b(4) → c(10) | `(10, :b(4))` | 1 | 40 | 3 |
| c(10) → {b(3), a(2)} | `(10, :both((2, 3)))` | 1 | 15 | 2 |
| c(8) → c(10) → a(2) | `(10, :a(2))` | 1 | 12 | 3 |
| {b(3), c(10), a(2)} | `(10, :both((2, 3)))` | 1 | 15 | 1 |
| a(2) → b(3) | No payload | 0 | 0 | 2 |

C executes zero user guards. D executes one guard per completed triple
and zero for a partial triple or a change to the limit. A companion
C run exposes the tag and every bound value. The sink test stages a
send, fails arithmetic, and observes zero deliveries. The retry stores
30 with one delivery. An additional c waits. A later simultaneous tag
selects the pure arm with zero staged sends and no additional delivery.

The [resident probe](../../../src/engine/tests/activation_resident.rs)
inspects one activation and two retained slots. Aborting replacement by
b kept the published hash and a. Then c yielded 12. Aborting c after b
kept b for an identical retry yielding 30. The restart test loaded a
source journal through bytecode, saw the last complete tag and recovered
the consumed state on the next restart. A duplicate version failed
admission. An equal value with a new version fired.

| Debug turn on Apple M3 | Heap requests | Requested bytes |
| --- | ---: | ---: |
| Partial a or b, including an aborted replacement | 7 | 768 |
| c completing the a arm | 386 | 96,184 |
| c completing the b arm, aborted or retried | 392 | 96,736 |
| Another c alone | 4 | 640 |

Counts cover preparation through publication or abort on the calling
thread. The direct and decoded artifacts agreed. Each turn above
materialized one trigger snapshot. The heap totals include the matcher
and the rest of the turn. They measure cumulative requests. Peak live
bytes, sustained replacement and release timing remain open.

##### Protected observations

[Use-site checks](https://github.com/mech-lang/mech/commit/9dd9d56017d51b5a67202438daac9975ff9d4a8e)
and [the joint packet tests](https://github.com/mech-lang/mech/commit/078a1d7bc395b74853bb218eceb4e05cafe59c84)
precede the trigger change. The flight replay used four executors,
three loading routes, two optimization settings and both the qualified
and unrestricted programs. In the failed joint frame GPS version 8
and IMU version 4 published no send. Retrying them published one send
and rows of lengths 3, 1,080 and 1,080. The protected trajectory made
16 live checks and the unrestricted trajectory made zero. Optimized
Metal dispatched 63 lanes in 27 kernels. These are measurements of
the earlier flight revision. Transfer them only after a repeat.

##### Test revisions and routes

The [syntax suite](../../../src/syntax/tests/canonical_draft16.rs) passed
618 tests at `cc1cfb2422`. The wider build then found missing cases in
the native eligibility and test visitors. Opening an optional numeric
value had also lost its payload kind. The two optional controls and the
three activation controls passed together after `78c445bc95`.

At `82106f27d4` the resident engine suite passed 1,870 tests with one
ignored. The CPU recovery and Apple M3 runs each passed all 12 focused
activation tests. For each row of C the runtime compared the three
loading routes under the interpreter, resident, native and Metal
executor settings with optimization disabled and enabled. All 24
observations agreed. Both numeric lane counters and the device kernel
counter were zero for C. Its control flow and integer work stayed in
the shared resident implementation. The restart control has a separate
journal path and runs once per test binary.

Use separate Cargo targets for the engine and the runtime. All commands
below use the pinned toolchain and lockfile. Run from the repository root.

```sh
cargo test --offline --locked -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --test activation_resident --test canonical_document_state --no-fail-fast -- activation_trigger --nocapture
cargo test --offline --locked -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute,resident-recovery --test draft16_graph --no-fail-fast -- activation_tree --nocapture
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu,mech-gpu/resident-recovery --test draft16_conformance --no-fail-fast -- --nocapture --test-threads=1 activation_tree
python3 scripts/draft16_progress.py --case C-0603
python3 scripts/draft16_progress.py --check --audit-references
```

The historical reference audit checked 577 rows at 88 revisions. It does
not execute the cases. The release, integration and downstream repeats
remain outstanding.

#### Standalone expressions and state machines

**December 30, 2026.** [Compiler 3c5baf59c7](https://github.com/mech-lang/mech/commit/3c5baf59c7bdc80347073f9a3608929ab54e260d)
includes the [standalone change](https://github.com/mech-lang/mech/commit/a9793e27ede6d88a7d95ebd69a718e775bbfba2b)
and [shared statement emission](https://github.com/mech-lang/mech/commit/389dcda9ef87fd9d85381c734725f29b1e8da3ba).
The [architecture tests](https://github.com/mech-lang/mech/commit/68fad414570ec622c7794a5981529d07f31e0cc1)
follow the operator decision through checking, selection and emission.

##### One value or a document

`compile_expression` and `compile_definition` select an isolated root
in the same document compiler. They retain their own source anchors and
visibility rules. The verifier rejects a missing or mismatched decision
before the builder receives the program. The standalone comparison used
the public APIs, the default test stack and the same ten suites as the
[preceding replay](#joint-observations-and-the-standalone-replay).

| Comparison | Previous pass | Previous fail | Now pass | Now fail | Missing |
| --- | ---: | ---: | ---: | ---: | ---: |
| Standalone cases present in both runs | 1,511 | 31 | 1,542 | 0 | 0 |
| New standalone cases | — | — | 6 | 0 | 0 |

The separate comparison with `b2f41ecb3c` recovered all 80 original
standalone failures. No case was ignored. The 50 Boolean tests are part
of the 1,548. The resident and native suites also include standalone
tests, so their totals should be read independently.

```sh
cargo test --offline --locked -p mech-engine \
  --features full_compiler,serde,resident-artifact,mech-core/full \
  --lib --test canonical_source_semantics --test canonical_source_structures \
  --test canonical_source_review --test canonical_source_profile \
  --test canonical_source_collections --test canonical_source_completion \
  --test canonical_executable_semantics --test canonical_boolean_match \
  --test canonical_string_selection --no-fail-fast
```

##### Checked operations and removed code

The [common emitter](../../../src/engine/src/source_semantics/emission/mod.rs)
uses one receiver for document and lexical statements. Machine starts,
guards, transitions, statements and returns use the same checked
operands. Removing or exchanging the initial state and return records
failed at the affected operand in
`machine_operands_require_their_own_decisions_before_emission`.

The change removed the recursive expression walker, the separate state
machine lowering and the last computed-pattern call into that walker.
The surviving code from `typed_calls.rs`, `typed_scalar.rs` and
`typed_aggregates.rs` now sits with its consumers in the shared emitter.
From `3d59a35343` to `3c5baf59c7`, `git diff --shortstat` for
`src/engine/src` reports 36 files, 3,624 insertions and 6,584 deletions.
The supplied retirement audit found zero old files and zero review hits.
The compiler-boundary and type-system audit suites each passed 44 tests,
including mutations that bypass or repeat operation selection.

##### Wire identity and diagnostics

Three of the 52 grammar fingerprints changed. The reified type now has
the same 32-byte output key as the whole document. The graph uses the
existing revision 18 for this key. Previously these isolated outputs
used revision 14. The graph and payload schemas matched in the comparison.
The unrelated `factor` and `slice` controls were byte-identical.
`standalone_reified_outputs_keep_the_document_type_witness_after_decode`
checks the decoded identity and distinguishes `<u8>` from `<u16>`.

| Grammar case | Earlier fingerprint | Current fingerprint |
| --- | ---: | ---: |
| `kind` | 6823104737634814890 | 12158970134160690898 |
| `kind-annotation` | 12792190477286037086 | 3968811123216854353 |
| `kind-kind` | 15938200688830283513 | 7606497178671171968 |

At `389dcda9ef`, four runtime cases failed when a fallback decoder
replaced the module's unknown-kind diagnostic. Two also failed under
recovery. The checker now preserves the module diagnostic for unresolved
names and the exact token for invalid dimensions such as `300u8`.
The four focused runtime cases passed on `3c5baf59c7`.

##### Qualification on this revision

| Check | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| Core | 503 | 0 | 0 |
| Syntax | 617 | 0 | 0 |
| Resident engine | 1,865 | 0 | 1 |
| Native engine | 2,255 | 0 | 1 |
| Explicit legacy bytecode fixtures | 1 | 0 | 0 |
| Browser compiler default | 1 | 0 | 0 |
| Runtime | 1,822 | 0 | 1 |
| Recovery | 433 | 0 | 0 |
| Focused temporal recovery subset | 24 | 0 | 0 |
| Metal required on Apple M3 | 24 | 0 | 0 |
| CLI | 219 | 0 | 0 |
| Native capability tests | 66 | 0 | 0 |
| [Hosted native](https://github.com/mech-lang/mech/issues/1055) | 63 | 11 | 2 |

Both engine profiles retained all 188 fixes and the 1,372 earlier passes.
The ignored fixture passed separately. The runtime ignored a manual
profiler. The core `no_std` and WebAssembly checks passed. The comparison
with `3a04c4f3fa` kept all previous resident, native and runtime outcomes.
The hosted failures and their diagnostics matched `389dcda9ef`.
Compared with the previous public compiler, two diagnostics now use
`source-semantics/incompatible-local-kind` for the same incompatible
annotation. The affected hosted cases use split rows and tuple generators.

With Metal required, 48 GPS measurements each added one live check.
The 48 joint measurements each added two. Numeric operation counts stayed
the same for the interpreter, native, resident and GPU routes. The 24 joint
retry traces retained 12 on all three refusals and published 13 on retry.
These measurements establish work counts only.

Three additional runtime tests failed against this compiler. The checker
rejected a direct and a joint handler sharing one GPS observation. Entry
checks required a current version on a skipped branch and masked a prior
division by zero. These cases fall outside the passing subset above.
Their fixes still require qualification.

##### Local integration rehearsals

Applying the 78-file change from `7699845738` through `68fad41457`
to each saved rehearsal gave the same tree as an independent Git merge.
The two resident runs matched the branch by test name and outcome.

| Rehearsal | Local tree | Passed | Failed | Ignored |
| --- | --- | ---: | ---: | ---: |
| Through #1030 | `110c38ab1fe664741310516ac0924f9e56ceb4fa` | 1,865 | 0 | 1 |
| With #1031 | `7923aa528fe0bd0883b80b6cdab5a5cf60e81dad` | 1,865 | 0 | 1 |

A separate local [CLI selection experiment](https://github.com/mech-lang/mech/issues/1055)
used `389dcda9ef` with an exact filter for the three required public
process tests. All three passed. The checker verified the 12 child receipts.
The remaining 98 ignored tests were outside that job. The filter change
belongs to the earlier #1029 layer and is absent from both trees above.

C-0603 remains partial. The [22 temporal cases](../draft16-temporal-coeffects.md)
are separate from the original score. The full GPS/IMU, EKF, array
N-body, conditional use and suspension checks remain open. The combined
integration candidate still needs its own evidence and review.

#### Joint observations and the standalone replay

**December 30, 2026.** [Compiler 3a04c4f3fa](https://github.com/mech-lang/mech/commit/3a04c4f3fa0f4d7b002e731ae52249ffd2693425)
includes [lexical inference and collection fixes](https://github.com/mech-lang/mech/commit/c03c9b28aecef50cf4ccbe464e9da6df8af873cc).
The public entry points still use their established routes. PR #1030 remains
a draft and the downstream array recheck is outstanding.

##### What changed

The checker follows dependencies through a match arm, definition,
generator and filter. A row containing a tick-driven number and a literal
keeps its known length. Selecting the literal from a tuple keeps the known
value. Selecting the changing field retains the tick dependency. A yield
with no guaranteed iteration cannot prove a current contribution.
`temporal_lexical_dependencies_survive_arms_and_comprehensions` and
`temporal_arm_data_and_loop_cardinality_control_freshness` exercise these
distinctions on the document route.

The [joint program](../../../src/engine/tests/fixtures/temporal/15-joint-observations.mec)
previously failed with `unknown temporal producer gps`. On the new compiler,
the provider associates `main/both` with two separate producer identities.
The checked call to `fuse` needs a contribution from each one. The result
stores a single `f64`. The assignment to `total` follows the `both` handler.
An `:on(gps)` destination fails. Replacing the sum by either input or a
literal fails the compound argument contract.

The old single-observation field has been removed. The same verified handler
contract now retains each required producer and its exact port. The graph
emitter looks up those checked observations after binding the inputs.
The resident coordinator checks versions against the scheduler's activation
roots. Removing one input requirement leaves both triggers intact. An
IMU-only turn still cannot use a held GPS reading as current.

Graph revision 21 carries the required activation. The decoded pairs
were `main/gps → main/both` and `main/imu → main/both`. Removing one
association failed decode. A provider that still attested the individual
events but lacked the joint declaration failed linking. Direct observations
still use graph revision 20. No module interface revision changed here.

##### Attempts and work counts

The [version trace](../draft16-temporal-coeffects.md#a-joint-observation-in-t08-and-t21)
matched across 24 combinations of route, optimization and backend. After
versions (1, 9) published 12, the pairs (2, 9), (1, 10) and (2, absent)
each failed and preserved 12. Retrying with (2, 10) published 13.

The Apple M3 run with Metal required passed all 24 focused tests. For each
backend the source, artifact and decoded bytecode agreed with optimizations
off and on. Each row covers 12 joint samples across those six combinations
with and without requirements. Counts are per successful turn.

| Backend | Host lanes | Dispatched lanes | Kernels | Readbacks | Ordinary checks | Qualified checks |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Interpreter | 1 | 0 | 0 | 0 | 0 | 2 |
| Resident | 0 | 1 | 1 | 0 | 0 | 2 |
| Native | 0 | 1 | 1 | 0 | 0 | 2 |
| GPU | 0 | 1 | 1 | 1 | 0 | 2 |

The 48 corresponding direct GPS measurements still matched the
[previous counts](#current-and-historical-gps-contributions). These probes
count operations and live version checks. They do not measure elapsed time,
total guard cost or a performance improvement.

##### Merge checks

The resident engine passed 1,858 tests and the native engine passed 2,248.
Each ignored one test. Both kept all 188 fixes and all 1,372 earlier passes.
The separate legacy fixture passed. All 503 core tests and the core
`no_std` check passed. All 433 tests in the recovery profile passed,
including the pairwise orbit and matrix EKF controls. The 11 hosted
failures in the table are the last complete [native comparison](https://github.com/mech-lang/mech/issues/1055).

Run `python3 -B scripts/draft16_merge_progress.py --status` to check the
source revision. For the resident recovery run use the following command
from the repository root.

```sh
cargo test --offline --locked -p mech-runtime --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute,resident-recovery \
  --test draft16_graph --no-fail-fast
```

Run the hardware comparison with Metal available. Requiring the GPU
prevents a missing device from being credited as successful placement.

```sh
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib \
  --no-default-features \
  --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu,mech-gpu/resident-recovery \
  --test draft16_conformance --no-fail-fast -- --nocapture --test-threads=1 temporal_
```

The isolated switch replay passed 1,511 of 1,542 tests. Of the previous 1,541 cases,
21 more passed. One new joint-event verifier case also passed. All 50 Boolean tests passed. No previous success failed or went
missing. The 31 failures include open input and slice handling, patterns,
nested annotations and diagnostics. A later experiment with additional
pattern changes overflowed the stack during the depth test and omitted
cases. That experiment is excluded from the draft and the reported totals.
The retirement check still found `typed_aggregates.rs`, `typed_calls.rs`
and `typed_scalar.rs`.

Keep all 22 temporal cases open. The joint example isolates two scalar
readings. Full GPS/IMU, EKF and array N-body comparisons remain open.
Guarded consumers, suspension, optimized code inspection, the combined
candidate and the downstream recheck still require production evidence.

#### Current and historical GPS contributions

**December 30, 2026.** [Compiler 3d3114badf](https://github.com/mech-lang/mech/commit/3d3114badf2bac8181a0329092c237cf76b892ca)
implements a first live path for the [revised Proposal A](../draft16-temporal-coeffects.md).
T09 now permits history alongside a current contribution. All 22 rows have
partial evidence. None has finished qualification on the combined tree.

##### What the checker proved

The [unannotated counter](../../../src/engine/tests/fixtures/temporal/14-inferred-minutes.mec)
retained `u64` at all four bindings. The checker knew `rate = 60`, found the
tick writer for `counter` and propagated the union of each division's inputs.
It inferred `:constant` for the rate and `:on(tick)` for the counter, seconds
and minutes. The fixed call still reports the argument and writer described
in the [earlier control](#inference-and-refusal).

Single clauses and clause sets use the same representation. A change bound
and a current contribution are separate obligations. Substituting an IMU
reading into the GPS consumer produced `requires :fresh(gps), inferred :fresh(imu)`.
Returning a held fix, a literal, or an ignored argument's replacement also
failed. The [history test](../../../src/runtime/tests/support/temporal.rs)
started at zero. For three successive GPS versions at 10, 14 and 14 metres,
subtracting the previous fix and adding one metre returned **11, 5 and 1**.
Equal consecutive positions still produced a new reading.

The [interface comparison](../../../src/engine/src/draft16/verify.rs)
retained the same constant, symbolic call dependencies and tick writer in a
direct client and after decoding. Re-exporting `north/gps` as `relay/fix`
retained its original identity. The checker rejected `south/gps` at the same
boundary. Interface v20 invalidates assumptions made under the earlier T09
rule. Absent facts in v17 and v18 stay unrestricted. Graph v20 independently
retains required live sample checks.

##### Aborting and retrying a GPS update

The [transfer and delivery test](../../../src/runtime/tests/support/scheduled_writes.rs)
used a single reading for an encoder transfer and a pure correction. The
provider attests a module and producer for the observation. The coordinator
requires a positive version greater than the last committed one. This is
the current provider convention. It does not compare payloads or clocks.

| Attempt | Visible fix, encoder position, rate | New deliveries |
| --- | --- | --- |
| Version 1, reading 4 | 5, 1, 2 | `fix`, then `rate` |
| Version 2, reading 10, division by zero after staging the first write | 5, 1, 2 | None |
| New attempt with the same uncommitted version 2 and restored divisor | 11, 2, 5 | `fix`, then `rate` |
| Replay of committed version 2 | 11, 2, 5 | None |
| Version 3, reading 12, write grant revoked | 11, 2, 5 | None |
| Version 3 after restoration | 13, 3, 6 | `fix`, then `rate` |

The two version-2 attempts had different admission sequences and equal
payload hashes. A failed attempt did not publish an updated owner or
advance the committed sample. A dormant observation can remain absent
through activation, an unrelated turn and recovery.

##### Numeric work and qualification

On Apple M3, `temporal_live_guard_is_separate_from_numeric_work` recorded
**48 measurements**. Four executors each ran source, artifact and decoded
bytecode with optimizations off and on, with and without the GPS requirement.
The observed work counts agreed within each pair.

| Executor | Host lanes | Dispatched lanes | Kernels | Device readbacks |
| --- | ---: | ---: | ---: | ---: |
| Interpreter | 2 | 0 | 0 | 0 |
| Resident CPU | 0 | 2 | 2 | 0 |
| Native | 0 | 2 | 2 | 0 |
| GPU | 0 | 2 | 2 | 2 |

An unrestricted GPS turn performed zero live checks. The protected version
performed one, reused across consumers. IMU alone added none. A stale sample
failed before numeric work. These counts establish no elapsed-time speedup.

The production engine ran 1,853 resident and 2,243 native-artifact tests
with one ignored in each. The separate native legacy fixture passed. The
runtime passed 1,817 with one ignored, including the 4,096-turn N-body
reference, pairwise orbit and matrix EKF controls, and platform composition.
Every earlier test name in these three suites kept its result. The same
comparison found 16 new runtime passes and three new passes in each engine
profile. The recovery harness passed 428, and the hardware-required temporal
run passed 19. Core passed 503 and built with `no_std`. The CLI and its
host passed 219. Syntax passed 617. The browser default test and the
WebAssembly build passed. Five additional host and library suites passed
66 cases. The test groups overlap. Counts must not be summed.

Both production engine profiles kept all 188 fixes and 1,372 earlier passes.
The isolated standalone replay passed 1,489 and failed 52, retaining all 50
Boolean passes. Relative to the original 80 failures it fixed 28, with no
new failures or missing names. The switch remains experimental.

From `7699845738` through `3d3114badf`, `git diff --numstat` under `src/`
counts 2,426 additions and 195 removals including tests. This replaced the
single-clause parser and removed the history veto. No remaining compiler
file was retired. The [unification gate](https://github.com/mech-lang/mech/issues/1034)
stays open. The [native backend run](https://github.com/mech-lang/mech/issues/1055)
passed 63, failed 11 and ignored two. All 76 outcomes and all 11 diagnostics
matched the last checkpoint. The first build lacked its sparse test fixtures.
The rerun used the exact tracked native fixtures at the tested revision.
The engine's native-artifact suite and this backend gate exercise different targets.

**Still required** · Attest both observations on a joint activation, check
the first protected use on conditional and resumed paths, qualify all
selector lifetimes, finish the standalone switch, measure the remaining
optimizations and run the full GPS/IMU, EKF and array N-body matrix. Repeat
on the integrated revision after the downstream array layer lands.

#### Temporal contracts and standalone calls

**December 30, 2026.** [Compiler revision 74c693437b](https://github.com/mech-lang/mech/commit/74c693437b370f65e0fe041dd49a6c1b6471984c)
adds static checks for Proposal A. The [plan](../draft16-implementation-plan.md)
and [ledger](draft16-platform.csv) add T01–T22 to C-0603 under
[#1032](https://github.com/mech-lang/mech/issues/1032). All 22 remain open.
T01–T06, T09–T10, T12–T14, T18–T19 and T22 have partial evidence.
T07, T08, T11, T15–T17, T20 and T21 lack a qualifying trace.

##### Inference and refusal

At `ba660361bc`, adding just the fixed-call and live-call tests exposed two
parser failures. The scanner change alone still left both tests failing
in the compiler. The [document tests](https://github.com/mech-lang/mech/blob/74c693437b370f65e0fe041dd49a6c1b6471984c/src/engine/tests/canonical_document_state.rs#L5689-L5823)
now exercise both programs through the ordinary checker.

| Expression in fixture 03 | Evidence | Inferred temporal bound |
| --- | --- | --- |
| `rate` | Typed literal 60 | `:constant` |
| `count` | Initial 1, tick writer on line 6 | `:on(tick)` |
| `configure(rate)` | The actual satisfies the fixed input and supplies the result | `:constant` |
| `identity(count)` | Substitute the actual into the result dependency | `:on(tick)` |
| `seconds` | Union with the stable divisor | `:on(tick)` |

The rate, counter and quotient retain scalar `u64`. In fixture 04 the argument
`count` on line 8 occupies UTF-8 bytes `[163, 168)`. The compiler reports
`source-semantics/temporal-contract` with
`n requires :fixed, inferred :on(tick), tick writer at line 6`.
An incremental edit back to `rate` builds an artifact again, including with
an unrelated unit. With both tick and GPS writers, either ordering of the
two-event bound works. Restricting it to tick identifies the GPS writer
on line 3.

The [interface test](https://github.com/mech-lang/mech/blob/74c693437b370f65e0fe041dd49a6c1b6471984c/src/engine/src/draft16/verify.rs#L2325-L2394)
compares the producer with its decoded v19 interface. Both preserve 60,
a constant scale, the tick-only quotient and refusal of the imported
counter at the fixed boundary. The writer is on line 5 of that producer.
A missing callable summary fails encoding. Linking rejects a forged fixed
port. An older v18 port with no evidence stays unrestricted.

The [runtime tests](https://github.com/mech-lang/mech/blob/74c693437b370f65e0fe041dd49a6c1b6471984c/src/runtime/tests/support/temporal.rs)
run fixtures 01–03 on resident CPU from source, artifact and decoded
bytecode with optimizations off and on. At activation and after each
of 60 ticks they check the integer quotient. Fixtures 01–02 first reach
one at tick 60 and fixture 03 at tick 59. The inferred and qualified pair
have equal schema bytes, node and slot counts, operation and kernel
references before and after decoding. Static refusals for 04, 05 and 12
precede execution. The separate placement measurements appear below. A live guard
still needs a cost measurement.

##### Standalone experiment and code changes

The [isolated lookup](https://github.com/mech-lang/mech/commit/bdf6a3de383f0b46b74b61b30030d46384d90bad)
binds a standalone call to its checked root and keeps explicit catalogs
and imports authoritative. [Named calls](https://github.com/mech-lang/mech/commit/ba660361bc007faf46d9205de85c4edd6799c223)
use the same operand inference as the corresponding binary expressions
and preserve source evaluation order. The replay applies the same test
switch as the first complete standalone run. Public expression and
definition entry points keep their current implementations.

| Replay | Cases | Passed | Failed |
| --- | ---: | ---: | ---: |
| First complete run at `b2f41ecb3c` | 1,525 | 1,445 | 80 |
| Previous compiler at `3e8a0c5d12` | 1,533 | 1,464 | 69 |
| Isolated binding at `bdf6a3de38` | 1,534 | 1,478 | 56 |
| Named calls at `ba660361bc` | 1,534 | 1,482 | 52 |
| Temporal checker at `74c693437b` | 1,539 | 1,487 | 52 |

| Earlier decision or caller | Owner at the tested compiler | Change in failure phase or plan |
| --- | --- | --- |
| `Frame::call_with_receiver` chained prelude and standalone lookups, then called `exported_type` again | `Module::catalog_operation`, `Module::declared_operation` and `isolated_declaration` | Isolated `math/neg` reaches the selected operation. A host with no such export still refuses the call. |
| `Frame::binary_step` resolved operand peers locally | `Frame::operand_pair`, also called by `Frame::call_with_receiver` | Named arithmetic can infer a live argument from its peer before choosing the operation. |
| Kind parsing sent the complete spelling to range parsing | The retained Kirby scanner and core kind parser separate the temporal suffix | A live argument now reaches the temporal check. |
| `Module::composed_handlers` classified event strings and `Inliner::activation_trigger` compared against `"tick"` | Module collection resolves `Kinds::event` and verifies the producer on `HandlerContract` | Physical tick still lowers to a Boolean. Checking sees the writer identity first. |
| Value import and export matched only `Export::Value(Kind)` | `ValuePort` in the interface and the checked callable summary | Imported fixed-call refusal survives decoding. A link with mismatched producer evidence fails. |

The 52 failures split between source review (18), source semantics (18),
engine library (5), source completion (4), executable semantics (3),
source structures (3) and string selection (1).

All 28 recovered cases come from the initial 80. No prior case disappeared,
regressed or became ignored. Both production engine profiles preserve
the 188 fixes and 1,372 passes from the separate historical control.

| Commit | Implementation and scripts +/− | Tests and fixtures +/− | Documentation +/− |
| --- | ---: | ---: | ---: |
| `bdf6a3de38` isolated calls | 129/61 | 54/0 | 0/0 |
| `ba660361bc` operand inference | 76/19 | 89/0 | 0/0 |
| `8f5027ae8e` scope and ledger | 21/1 | 68/1 | 41/0 |
| `3e398a1082` retained clauses | 151/3 | 53/0 | 0/0 |
| `74c693437b` contracts and summaries | 1,267/59 | 626/0 | 0/0 |

The net diff from `12201b56e9` to the tested compiler spans 47 files,
2,574 additions and 143 deletions. The three remaining `typed_*` files
total 5,642 lines, up three. The retirement audit still fails.

##### Qualification at `74c693437b`

| Production check | Result |
| --- | --- |
| Compiler-only engine | 44 passed |
| Resident engine | 1,850 passed and one legacy fixture ignored |
| Native engine | 2,240 passed and one legacy fixture ignored, verified separately |
| Runtime and document clients | 1,801 passed and one manual profiler ignored |
| Full core and separate type-system selection | 502 and 77 passed, `no_std` check passed |
| Full canonical syntax and separate compiler syntax selection | 19 and 617 passed |
| Standard library and GPU | 50 and 16 passed with `MECH_REQUIRE_GPU=1` |
| CLI and hosted browser | 219 CLI and host tests passed, one browser defaults test passed and the WebAssembly build check succeeded. |
| Architecture and progress tools | Both contracts, 86 contract tests and 21 progress tests passed |
| [Native backend](https://github.com/mech-lang/mech/issues/1055) | 63 passed, 11 failed and two ignored. All 76 outcomes and all 11 failure locations and diagnostics match the previous run. |

The engine and runtime comparisons found no lost or changed results.
`python3 -B scripts/draft16_progress.py --check --audit-references` checked
577 historical rows at 88 revisions, 369 Rust function names and three
documented CLI controls. It checks references only. Separately, the
production logs contain passing results for every one of the 25 named
tests in the 14 partial temporal rows and two new standalone rows.

A separate public CLI probe built all ten self-contained fixtures in
`src/engine/tests/fixtures/temporal`. Builds of 01–03 and 06–07 succeeded.
The other five (04, 05, 08, 09 and 12) failed at the expected boundary
without emitting bytecode. Across 66 invocations of `mech --no-config run`
using `--runtime-info` with and without `--no-opt`, successful source
and bytecode runs matched. The refusals had no execution record. Fixtures
10–11 need a bound producer and are separate from this count.

For placement, a local Rust harness linked the tested CLI profile's public
libraries. It used `GraphNumericBackend`, `RuntimeBuilder` and the same three
load methods as the runtime tests. It checked five programs × four numeric
backends × two optimization settings × three load routes, **120 runs**.
Fixtures 01–03 agreed through tick 60 with zero floating-point lanes.
The integer work stays in the resident plan.

The separate floating-point pair evaluates `a<m_f64> := 0.5`, `b<ft_f64> := 1` and
`x<cm_f64> := a + b`, then returns `x`. Add `~ :constant` to the first
Kirby and `~ :fixed` to the other two. Both programs returned 80.48 cm
with bits `0x40541eb851eb851f`. Each row below gives work per execution
of either program. These are live executions on the test host.

| Backend | Host lanes | Dispatched lanes | Dispatched kernels | Device readbacks |
| --- | ---: | ---: | ---: | ---: |
| Interpreter | 1 | 0 | 0 | 0 |
| Resident CPU | 0 | 1 | 1 | 0 |
| Cranelift JIT | 0 | 1 | 1 | 0 |
| Apple M3 Metal | 0 | 1 | 1 | 1 |

The remaining temporal work includes live producer and sample identity
per attempt, failure before transfer, retry and suspension, complete
projection and selector coverage, and producer identity across re-exports.
Do not infer freshness from a trigger, equal payloads or a capture sequence.
Repeat the full matrix on the rebuilt type-system layer and after #1031.

#### First complete standalone run

**All 40 original Boolean tests finished on the normal stack.** The
earlier report counted 63 failures in 1,482 completed cases. The Boolean
suite aborted, so that report could not give a total. After the stack
fix, those same 1,482 cases kept their outcomes. One more library test
passed. In the Boolean suite, 23 original cases passed and 17 failed.
Two new document tests passed. This gives a complete baseline of
**1,445 passes and 80 failures** across 1,525 tests.

The experiment routes `compile_expression` and `compile_definition`
through the document checker without adding a document owner. The
quantity test for `distance<m_f64> := 1` checks the original result and
the decoded artifact. Both public APIs keep their existing implementations
in the draft. The following runs used the same nine test targets and the
engine library with the resident feature set. The profile target contained
no tests in that configuration.

| Standalone experiment | Passed | Failed | Original Boolean passes | New document passes |
| --- | ---: | ---: | ---: | ---: |
| First complete run at `b2f41ecb3c` | 1,445 | 80 | 23 of 40 | 2 of 2 |
| Same switch at `3e8a0c5d12` | 1,464 | 69 | 33 of 40 | 10 of 10 |
| Additional isolated name lookup trial | 1,477 | 56 | 40 of 40 | 10 of 10 |

The second run fixed 11 existing failures and added eight passing tests.
The last run fixed 13 more using a separate lookup rule. Neither comparison
lost a test, ignored one or changed a pass to a failure. The tracker credits
the 11 fixes that reproduce with the original switch.

| Suite | First run failures | Same switch | Lookup trial |
| --- | ---: | ---: | ---: |
| `canonical_source_review` | 26 | 26 | 22 |
| `canonical_source_semantics` | 18 | 18 | 18 |
| `canonical_boolean_match` | 17 | 7 | 0 |
| `src/lib` | 6 | 5 | 5 |
| `canonical_source_completion` | 5 | 5 | 4 |
| `canonical_source_structures` | 4 | 4 | 3 |
| `canonical_executable_semantics` | 3 | 3 | 3 |
| `canonical_string_selection` | 1 | 1 | 1 |
| `canonical_source_collections` | 0 | 0 | 0 |

All seven remaining Boolean failures share a call to `math/neg`.
The separate trial allowed a standalone expression or definition
with no imports or configured catalog to resolve a maintained declaration
by its canonical name. Before adopting that rule, verify that an explicit
import still limits the visible names and that an empty host catalog
still grants none. Run
[`standalone_calls_keep_their_spelling_and_cannot_grant_an_export`](https://github.com/mech-lang/mech/blob/3e8a0c5d12a5c7e47b310639bef6672ffa54a52a/src/engine/src/draft16/verify.rs#L2605)
and the [runtime visibility cases](https://github.com/mech-lang/mech/blob/3e8a0c5d12a5c7e47b310639bef6672ffa54a52a/src/runtime/tests/canonical_call_visibility.rs)
against the candidate, including a direct test of the new lookup boundary.

With the complete Cargo logs, run
`python3 -B scripts/draft16_merge_progress.py --standalone stack.log replay.log`.
Use `latest.log` in place of `replay.log` to measure the extra lookup rule.
The script checks the 1,525 baseline names, suites and outcomes. It
rejects filtered, aborted and duplicate results. The unresolved count for
each suite includes missing, ignored and newly failing cases once each.
The production comparison keeps its separate 1,560-test baseline.

#### Production changes behind the comparison

Two document reproductions first overflowed in operand resolution,
expression checking and verification. [Operand resolution](https://github.com/mech-lang/mech/blob/3e8a0c5d12a5c7e47b310639bef6672ffa54a52a/src/engine/src/draft16/operands.rs#L47)
now walks single-child wrappers directly and dispatches nested matches
and comprehensions separately. [Expression checking](https://github.com/mech-lang/mech/blob/3e8a0c5d12a5c7e47b310639bef6672ffa54a52a/src/engine/src/draft16/eval.rs#L1478)
and verification walk a left-associated binary chain in order. A match
with 80 additions produces one graph node and 161 execution steps. Its
output switches from 85 to 0 and back to 85. Both matches and
comprehensions admit 32 levels and report `source-semantics/control-depth-limit`
for the 33rd. No check needed a larger stack.

[Match checking](https://github.com/mech-lang/mech/blob/3e8a0c5d12a5c7e47b310639bef6672ffa54a52a/src/engine/src/draft16/call.rs#L334)
and graph construction now agree on whether the subject is one tuple
or several fields. A name binds a whole tuple. Signed numeric patterns
and index literals retain their schema. A wildcard can discard a
subject without assigning it an arbitrary scalar type. A dynamic
subject still cannot supply a typed binding.

A named host input or arm parameter can supply a live scalar matrix
position. The [canonical selector rule](https://github.com/mech-lang/mech/blob/3e8a0c5d12a5c7e47b310639bef6672ffa54a52a/src/core/src/selector/mod.rs#L40)
truncates a live 1.5 to the first position. Zero, 0.5, nonfinite values
and out-of-bounds selections fail in the active branch and leave the
last published value intact. An early version also accepted fractional
mutable state. The corrected checker keeps the whole-position requirement
for state and computed values. Matrix writes retain their previous rules.

A comprehension builds a literal grid inside its generator. A computed
leading source stays in the caller. Checking a nested yield preserves
its symbolic result instead of reevaluating the same subtree for each
enclosing item. [The tests](https://github.com/mech-lang/mech/blob/3e8a0c5d12a5c7e47b310639bef6672ffa54a52a/src/engine/tests/canonical_boolean_match.rs#L2065)
check both the order of a computed source and rejection of a suspended
operation inside a nested match.

| Commit | Production +/− | Tests +/− | Change |
| --- | ---: | ---: | --- |
| [`b2f41ecb3c`](https://github.com/mech-lang/mech/commit/b2f41ecb3c796254dd9a6a1de154eda6784319a4) | 178/88 | 37/0 | Bound stack use for long arithmetic chains and nested matches. |
| [`3e8a0c5d12`](https://github.com/mech-lang/mech/commit/3e8a0c5d12a5c7e47b310639bef6672ffa54a52a) | 135/44 | 138/7 | Share match inputs, preserve live positions and check nested generators. |

`git diff --numstat cdcc0039c3 3e8a0c5d12` reports 484 additions and
135 deletions across 13 files. The table counts each commit separately.
The seven original `typed_*.rs` files total 4,754 lines at `7e6bf7f6fa`.
The three surviving files grew from 5,629 to 5,639 lines. Their
expression, call, collection and activation decisions still need to move
to shared code under [#1034](https://github.com/mech-lang/mech/issues/1034).
C-0603 remains partial. The ledger credits 282 of 283 groups.

#### Production checks at `3e8a0c5d12`

**188 of 188 original failures recovered.** Both engine profiles also
kept all 1,372 original passes. That comparison measures the original
production regressions. The standalone experiment above measures what
would happen if the public entry points switched to the shared checker.

| Local check at `3e8a0c5d12` | Result |
| --- | --- |
| Minimal semantic compiler | 44 passed |
| Resident engine | 1,833 passed, one legacy fixture ignored |
| Native engine | 2,223 passed, one legacy fixture ignored and verified separately |
| Runtime and document callers | 1,799 passed, one manual profiler ignored |
| Standard library and GPU callers | 50 standard library and 16 GPU tests passed |
| Architecture and progress scripts | Both contracts and 94 unit tests passed |
| [Native backend](https://github.com/mech-lang/mech/issues/1055) | 63 passed, 11 failed and two ignored. All prior failure locations and messages match. |

Each full engine profile adds ten passing document tests. The profiles
overlap. A comparison by suite and test name against `cdcc0039c3` found
no changed or missing results in either profile or the runtime checks.
The [local commands](#local-compiler-checks) reproduce the production
runs. Both saved integration trees accepted the compiler patch in
temporary indexes. The original parent and array conflicts still need
resolution and tests on the combined tree. Hosted CI remains deferred.

#### Previous checkpoint at `d21ca28d39`

**188 of 188 original failures recovered on the production document path.**
At [`d21ca28d39`](https://github.com/mech-lang/mech/commit/d21ca28d3915d0a91dec932b901d4dd1c5a281f7),
both full engine profiles kept all 1,372 original passes. The 100%
figure covers those 188 failures. The ledger still credits 282 of 283
groups. C-0603 remains partial under [#1034](https://github.com/mech-lang/mech/issues/1034).

#### Table joins, live ranges and retained values

A document with an annotated record field feeding a joined column now
returns 6, 7 and 8 across three turns, both before and after decoding.
The six join operators agree with the named operations on row order,
missing values and duplicate keys. A drawn table carrying a filtered
matrix retains its 1×2 shape as the selected values change from 3 and 4
to 13 and 14.

The document checker previously lacked the table operator and drawn
header paths. [`table_parts`](https://github.com/mech-lang/mech/blob/d21ca28d3915d0a91dec932b901d4dd1c5a281f7/src/engine/src/source_semantics/frontend.rs#L2832)
now supplies the same names, annotations and cells to both entry points.
An omitted type takes one field kind from the destination or first cell.
An explicit `<*>` carries each cell's kind separately. The initial attempt
to rebuild inferred columns from the destination lost the producer's
axes during graph construction. [`store_table`](https://github.com/mech-lang/mech/blob/d21ca28d3915d0a91dec932b901d4dd1c5a281f7/src/engine/src/source_semantics/typed_aggregates.rs#L925)
now keeps the producer's dimensions on inferred fields. Changing a
declared name or kind, removing an inferred field or leaving it unresolved
[fails verification at the table](https://github.com/mech-lang/mech/blob/d21ca28d3915d0a91dec932b901d4dd1c5a281f7/src/engine/src/draft16/verify.rs#L3972)
before the graph is published.

In a range such as `a..3`, [`Frame::range`](https://github.com/mech-lang/mech/blob/d21ca28d3915d0a91dec932b901d4dd1c5a281f7/src/engine/src/draft16/aggregate.rs#L2620)
reserves the host slot at the first use of `a`. It checks the concrete
endpoints once and infers the input representation from those peers.
A repeated name shares its slot. Two unknown endpoints without a typed
peer and an explicitly dynamic endpoint both fail during checking.

The separate tuple and matrix recursions in `typed_scalar.rs` and
`typed_aggregates.rs` for `checked_frame_schema` and `checked_payload_schema` now use
[one schema builder](https://github.com/mech-lang/mech/blob/d21ca28d3915d0a91dec932b901d4dd1c5a281f7/src/engine/src/source_semantics/function_argument_shape.rs#L111).
A call can introduce local dimensions. A stored payload with an
unresolved named dimension still fails at its source. Records and
row tables share `SemanticBuilder::named_schema`. The graph builder
uses `declare_checked_state` in place of `Inliner::retained_value`.
Integer boundaries check the initial value and later writes, and
`numeric_boundaries::storage_key` supplies the semantic identity for
inputs, captures, storage and publication. This removes the dependencies
of context and document input handling on the aggregate emitter.

| Commit | Production +/− | Tests +/− | Scope |
| --- | ---: | ---: | --- |
| [`74499f839b`](https://github.com/mech-lang/mech/commit/74499f839b7344725e5dcce8a485ddfbc8039362) | 338/189 | 139/4 | Check joins, field declarations, table evidence and live range endpoints. |
| [`d21ca28d39`](https://github.com/mech-lang/mech/commit/d21ca28d3915d0a91dec932b901d4dd1c5a281f7) | 372/385 | 26/0 | Share schemas, state initialization and semantic identity. |

`git diff --numstat c11fcd8657 d21ca28d39` reports 853 additions and
556 deletions across 19 files. The table counts each commit separately.
The seven pinned `typed_*.rs` files total 4,754 lines at `7e6bf7f6fa`.
The three surviving files total 5,629 lines, down from 5,939 at
`c11fcd8657`. Their remaining expression, call, collection and activation
decisions still require integration.

#### Isolated standalone compiler experiment

The standalone definition `distance<m_f64> := 1` failed with
`source-semantics/missing-typed-child` during graph construction.
Routing standalone expressions and definitions through the document
checker preserved the quantity, but also exposed differences in
diagnostics, call arguments, lexical bindings and stack use. The table
and range changes brought failures from 82 to 63 across the suites that
completed, with 19 previous failures fixed and no new failures in those
suites. The separate Boolean suite overflowed its stack in both trials.
The routing change stays out of this revision. Both standalone entry
points retain their existing implementation.

| Standalone trial suite | Earlier failures | Remaining |
| --- | ---: | ---: |
| `canonical_source_review` | 28 | 26 |
| `canonical_source_semantics` | 19 | 18 |
| `src/lib` | 6 | 6 |
| `canonical_source_completion` | 7 | 5 |
| `canonical_source_structures` | 9 | 4 |
| `canonical_executable_semantics` | 5 | 3 |
| `canonical_string_selection` | 1 | 1 |
| `canonical_source_collections` | 7 | 0 |

The experiment covered 1,479 tests in the completed suites before the
change and 1,482 afterward. The table omits the empty profile suite.
The following checks used the production entry points.

| Local check at `d21ca28d39` | Result |
| --- | --- |
| Minimal semantic compiler | 44 passed |
| Resident engine | 1,823 passed, one legacy fixture ignored |
| Native engine | 2,213 passed, one legacy fixture ignored and verified separately |
| Runtime and document callers | 1,799 passed, one manual profiler ignored |
| Standard library and GPU callers | 50 standard library and 16 GPU tests passed |
| Architecture and progress scripts | Both contracts and 89 unit tests passed |
| [Native backend](https://github.com/mech-lang/mech/issues/1055) | 63 passed, 11 failed and two ignored. The previous failure locations and messages match. |

Each full engine profile adds six passes. These profiles overlap.
Comparing suite and test names against `c11fcd8657` found no changed
or missing outcomes in either engine profile or the runtime run.
The [local commands](#local-compiler-checks) apply to the code revision
above. Both saved integration trees accepted the compiler patch in a
temporary index and matched independent merge-tree comparisons. The
original parent and array conflicts still require integration and
testing on the resulting tree. Hosted CI remains deferred.

#### Previous checkpoint at `3361d15ae8`

**188 of 188 failures recovered on the production document path.** At
[`3361d15ae8`](https://github.com/mech-lang/mech/commit/3361d15ae895d8cbe69cbaeb2a3dfd3b1bc7d3a7),
both engine profiles also retained all 1,372 original passes. The 100%
figure measures recovery of those 188 cases. The ledger credits 282 of
283 groups. C-0603 remains partial under [#1034](https://github.com/mech-lang/mech/issues/1034).

#### Ordered documents, named scopes and mixed sections

An ordered root, a named fence and a mixed document each failed with
`source-semantics/missing-typed-child` at a quantity declaration before
the change. The checker now retains the defining module and the result's
unit through publication and decoding. A hidden producer, re-export and
consumer produce 13, 23 and 33 on successive turns. The consumer's local
`factor` stays separate from the one captured by the producer. A missing
export fails at the consumer before publication.

[Document selection](https://github.com/mech-lang/mech/blob/3361d15ae895d8cbe69cbaeb2a3dfd3b1bc7d3a7/src/engine/src/source_semantics/document_lowering.rs#L410-L477)
keeps the original source nodes, scope and host requests.
[Ordered documents](https://github.com/mech-lang/mech/blob/3361d15ae895d8cbe69cbaeb2a3dfd3b1bc7d3a7/src/engine/src/source_semantics/document_lowering.rs#L2579-L2708)
use the same `collect_checked_module` and `emit_checked_graph` after
binding the requested producers. The coordinator and compute section
keep separate inputs and outputs. Publication distinguishes a binding
called `result` from the final expression. A forwarded context now keeps
its existing path, operation and checked payload. Conflicting writes fail
during checking. A missing host permission fails before a read or a
prepared write on either the original or decoded artifact.

The shipped Kalman coordinator exposed two gaps. Its camera index comes
from `floor`, remainder and addition. A first fix also admitted `xs[1.5]`,
which failed the existing signed ordinal test. The final checker records
whole positions only from resolved rounding operations and compatible
arithmetic. Conversion to an integer happens at the flat read. The rest
of the program still sees the floating value. The scene's `fill<*>`
column holds both numbers and text. Row assembly now carries a checked
input kind per dynamic cell. Removing one fails verification at the
table. The unmodified coordinator compiles with one and 1,000 filters.

The first full rerun also overflowed the compiler stack on 300 nested
parentheses. Operand resolution now walks transparent wrappers in a
loop. The original test compiles the custom-limit document on its
existing stack and rejects the unsupported limit when creating the
portable bundle.

| Local check at `3361d15ae8` | Result |
| --- | --- |
| Minimal semantic compiler | 44 passed |
| Resident engine | 1,817 passed, one legacy fixture ignored |
| Native engine | 2,207 passed, one legacy fixture ignored and then passed separately |
| Runtime and document callers | 1,799 passed, one manual profiler ignored |
| Standard library and GPU callers | 50 standard library and 16 GPU tests passed |
| Architecture and progress scripts | Both contracts and 89 unit tests passed |
| [Native backend](https://github.com/mech-lang/mech/issues/1055) | 63 passed, 11 failed and two ignored. The prior 76 outcomes and 11 failure locations and messages match. |

The engine profiles overlap. Each has 14 more passing tests than at
`bba82d0ce1`. A comparison by suite and test name found no changed or
missing prior outcome in either profile or the runtime run. Hosted CI
remains deferred. Use the [local commands](#local-compiler-checks) at
the code revision above.

| Commit | Production +/− | Tests +/− | Change and surviving owner |
| --- | ---: | ---: | --- |
| `d2de794b20` | 446/691 | 318/0 | Ordered roots use checked imports and producer edges. Removed `linked_source_functions.rs`. |
| `70390a8666` | 174/79 | 43/0 | Named and Mika sections retain their source scope in `compile_selection`. |
| `5361742488` | 230/438 | 56/0 | Both mixed sections use checked input drafts and result identities. Removed `compile_collected_document`. |
| `cdbfc8c9b8` | 302/2,581 | 0/0 | Removed `function_kinds.rs`, the syntax call planner and separate activation emission. Checked calls and ordered effects supply the graph. |
| `5206fed824` | 54/7 | 31/0 | The artifact contract and mutation tests check each route through verification and publication. |
| `8a7885f934` | 36/14 | 19/0 | First positional read change. The overbroad admission was corrected in `81b1bf541b`. |
| `2f8b0e031d` | 85/35 | 42/0 | The table checker records dynamic input kinds. The graph uses the existing table builder. |
| `288e425332` | 147/8 | 28/0 | The module checker reconciles exact write payloads across helper calls. |
| `81b1bf541b` | 58/34 | 7/4 | Restored integer verification and added positive and negative rounding controls. |
| `3361d15ae8` | 26/14 | 0/0 | The operand resolver iterates over single-child syntax wrappers. |

`git diff --numstat bba82d0ce1 3361d15ae8` reports 1,968 additions and
3,771 deletions over 30 files. The table counts each commit separately.
The retirement audit still lists `typed_calls.rs`, `typed_scalar.rs` and
`typed_aggregates.rs`. Integrating their graph emission with the shared
expression, collection and activation code remains open.

The private #1030 and #1031 rehearsals both encountered reformatting in
`document_imports.rs` inside a removed registration routine. Keeping the
deletion yielded identical trees with staged three-way application and
an independent merge-tree comparison. The original parent pair still
has five conflicts. The array branch conflicts in
`hosts/gpu/examples/polybench_qualification.rs`. The #1020 comparison
is clean. These checks do not establish an integrated build.

#### Previous checkpoint at `c962064746`

**All 188 previously failing tests now pass on the production document path.** At
[`c962064746`](https://github.com/mech-lang/mech/commit/c9620647466737375d5a3380295a99a40aa61c8b),
the same checked projection handles ordinary and interactive roots with
the actual catalog, host inputs, selected exports and retained result
boundary. All 1,372 original passes held. The original denominator is
1,560. Additional tests do not increase the recovery percentage.

[The public API](https://github.com/mech-lang/mech/blob/c9620647466737375d5a3380295a99a40aa61c8b/src/engine/src/source_semantics/frontend.rs#L1359-L1384)
has one operation for these roots. Choose options per document.

```rust
let plain = frontend.compile(&doc)?;
let session = frontend.with_catalog(catalog).interactive().compile(&doc)?;
```

[`DocumentCompiler`](https://github.com/mech-lang/mech/blob/c9620647466737375d5a3380295a99a40aa61c8b/src/engine/src/source_semantics/frontend.rs#L1062-L1177)
accepts either schema bodies or full drafts through `inputs`. Use
`reads` and `writes` for resolved requests, `bindings` for external
definitions and selected outputs, `modules` for resolved source roots
and `retain_at` for the result before a console edit. The runtime
resolver and EKF compiler use the shorter calls. Previous signatures
remain as compatibility delegates. [The compatibility test](https://github.com/mech-lang/mech/blob/c9620647466737375d5a3380295a99a40aa61c8b/src/engine/tests/canonical_source_semantics.rs#L10031)
compares compiled programs and source locations. It also verifies that
one call cannot change the next.

#### Production checks for [#1034](https://github.com/mech-lang/mech/issues/1034)

| Local check at `c962064746` | Result |
| --- | --- |
| Minimal semantic compiler | 44 passed |
| Engine with resident artifacts | 1,803 passed, one fixture test ignored |
| Engine with native artifacts | 2,193 passed, one fixture test ignored and then passed with the fixture directory supplied |
| Runtime and document callers | 1,799 passed, one manual profiler ignored |
| Standard library and GPU callers | 50 standard library and 16 GPU tests passed |
| Architecture and progress scripts | Both contract checks passed, 87 unit tests passed |
| [Native backend](https://github.com/mech-lang/mech/issues/1055) | 63 passed, 11 failed, two ignored. All 76 outcomes and the 11 failure locations and messages match the previous run. |

The engine profiles overlap. Both include all 1,670 earlier engine passes.
The runtime comparison matches all 1,800 prior outcomes by suite and test
name, including the ignored profiler. Hosted CI remains deferred.

The first attempt to route all documents through the checker exposed
43 runtime failures. The checker lost an import diagnostic, changed
the shape of a declared input and dropped a saved integer’s range. The final run checks that a failed
turn leaves state unchanged and a later valid update succeeds in source
and decoded programs. It also checks the original source positions and
the exact host request on both direct and callback writes.

Eight existing standard library cases failed at `d74f8cae27`. The
checker lacked the argument type for an empty criterion list, a sort
direction and a comparison with a sequence length. It also lost
collection operations, a singleton pattern and the type or argument
labels of a fold callback. The tests now cover named arguments, an
empty sequence, Unicode graphemes, map versions and set results with
different sizes. [One additional check](https://github.com/mech-lang/mech/blob/c9620647466737375d5a3380295a99a40aa61c8b/src/engine/src/draft16/verify.rs#L3022-L3050)
changes the checked item type and requires rejection before emission.

The deleted `document_lowering` helpers were `compile_document`,
`compile_document_with_catalog`, `compile_interactive_document_with_catalog`,
`compile_document_with_catalog_and_input_schemas`,
`compile_document_with_catalog_and_resources`, `compile_document_with_options`
and `compile_document_with_capture_options`. The frontend's private
`compile_document_resource_projection` and
`compile_document_with_planning_projection` also went away.
`DocumentCompiler::compile` configures `compile_document_projection`
and preserves publication and resource checks. The old standalone
functions lowered syntax directly. A rejected call now stops before
the builder emits a graph. The host still decides which requests to grant.

| Revision | Production +/− | Tests +/− | Change and surviving owner |
| --- | ---: | ---: | --- |
| `435f848a55` | 69/43 | 62/0 | A resolved source root could still select a catalog operation. `source_module_owns` and `admit_catalog_call` now enforce the same precedence for calls and receiver selection. |
| `75d8787ef2` | 42/246 | 0/0 | The `source` profile now enables `semantic-compiler`. Removed redundant conditional compilation at the checking and emission sites. |
| `5b47f09f1a` | 0/0 | 55/63 | Moved test gates to the shared profile so direct users run the same checks. |
| `120aef8942` | 0/0 | 92/0 | Twelve grammar fingerprints were already stale at `8c5777126b`. Compared the earlier artifacts, checked typed witnesses and required encode/decode equality before changing the fingerprints. |
| `0d8617050a` | 3/7 | 23/2 | Three native unit tests failed before the cutover. `Selector::for_each_index` now uses the existing `access_index` diagnostic. Updated two tests to distinguish invalid zero from index seven past six and lazy validation from an actual query. |
| `4940d174cc` | 721/405 | 267/0 | Removed seven root helpers in `document_lowering` and the private resource and planning projections. `compile_document_projection` now checks each standalone request before graph emission. |
| `d74f8cae27` | 278/215 | 70/2 | Replaced the nine direct combinations with `DocumentCompiler::compile` and migrated the production callers above. Compatibility methods only configure the request. |
| `c962064746` | 508/59 | 29/0 | Use catalog argument kinds and the shared match join. Checked calls reuse `enumerate_value`, `ordered_fold` and `emit_addressed_update` during graph emission. |

The per-commit figures classify test gates as tests and exclude the engine
README and the grammar table. `git diff --numstat 8c5777126b c962064746`
reports 2,093 additions and 914 deletions over 83 files including those
two documents. The private #1030 and #1031 rehearsals both encountered
one import reorder in `frontend.rs` around the removed feature guard.
Keeping both unconditional imports from the tested revision gave the
same tree with a staged three-way patch and a separate merge-tree check.
The live parent branches still conflict in five files. The array branch
conflicts in `hosts/gpu/examples/polybench_qualification.rs`.

#### Local compiler checks

To repeat the checks from the code revision, include the tracked
`hosts/gpu/tests/fixtures/native` files. The GPU tests use a local
machine with the required hardware. The original comparison also
requires the saved `75945b6f4c` baseline log.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_BUILD_JOBS=3 MECH_REQUIRE_GPU=1
cargo test --offline --locked -p mech-engine --no-default-features --features semantic-compiler --test canonical_executable_semantics --test canonical_source_profile --test canonical_source_review --test program --no-fail-fast
cargo test --offline --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --tests --no-fail-fast
cargo test --offline --locked -p mech-engine --features full_compiler,serde,native-artifact,mech-core/full --tests --no-fail-fast
MECH_MATRIX_BLOCK_LEGACY_VERIFY="$PWD/src/engine/tests/fixtures/comprehension-legacy-v1" \
  cargo test --offline --locked -p mech-engine --features full_compiler,serde,native-artifact,mech-core/full --test matrix_block_legacy_fixtures -- --ignored
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_mixed_resource_planning --lib --test draft16_graph --test canonical_constant_binding --test source_acceptance --test canonical_config_profile --test canonical_call_visibility --test canonical_declaration_handoff --test canonical_source_index --test canonical_document_outputs --test canonical_document_render --test source_document --test standalone_enum_documents --no-fail-fast --test resident_ekf_contract --test config_profile
cargo +nightly-2026-03-03 test --locked --offline -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy --test underscore_addressing --test string_generators --test canonical_artifact_f64 --test sequence_sort --test canonical_publication --no-fail-fast -- --test-threads=1
cargo +nightly-2026-03-03 test --locked --offline -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy --test canonical_hosted_artifact -- --test-threads=1 --nocapture
python3 -B scripts/check-program-artifact-contract.py
python3 -B scripts/check-type-system.py
python3 -B -m unittest scripts.tests.test_check_program_artifact_contract scripts.tests.test_check_type_system
python3 -B -m unittest scripts.tests.test_draft16_merge_progress
```

#### Earlier isolated trial

At `dddc347ba8` the production and patched checkouts passed the same
1,670 engine tests. The trial redirected four entry points with empty
grants and publication sets. The following measurements describe that
experiment. The current production checks above need no trial patch.

| Trial checkpoint | Passed | Failed | Recovered | New failures | Missing or ignored |
| --- | ---: | ---: | ---: | ---: | ---: |
| `75945b6f4c` baseline | 1,372 | 188 | 0 | 0 | 0 |
| `820e23c90e` receivers and ranges | 1,375 | 188 | 0 | 0 | 0 |
| Host observation change during development | 1,395 | 169 | 19 | 0 | 0 |
| `1b4aa6a46d` state reads and observation diagnostics | 1,401 | 164 | 24 | 0 | 0 |
| `f223fe57cf` standalone operations | 1,412 | 154 | 34 | 0 | 0 |
| `be90566d9b` after the stack conflict fix | 1,412 | 154 | 34 | 0 | 0 |
| `5b7727db18` resolved callers and exact indices | 1,418 | 149 | 39 | 0 | 0 |
| `075515dfe9` nested matrix updates | 1,438 | 131 | 57 | 0 | 0 |
| `cebaaf0a38` fields and parent addresses | 1,442 | 128 | 60 | 0 | 0 |
| Standalone name and import checks during development | 1,453 | 118 | 70 | 0 | 0 |
| `4815b7231d` live catalog dimensions | 1,458 | 114 | 74 | 0 | 0 |
| Declaration diagnostics during development | 1,463 | 109 | 79 | 0 | 0 |
| `09280ad658` expression and assignment diagnostics | 1,471 | 102 | 86 | 0 | 0 |
| `8ecc519893` catalog argument context | 1,475 | 99 | 89 | 0 | 0 |
| `7c48253990` machine calls and suspension | 1,477 | 97 | 91 | 0 | 0 |
| `9049640f1a` optional dimensions and caller checks | 1,477 | 97 | 91 | 0 | 0 |
| `2708bb65bf` matrix block assembly | 1,480 | 96 | 92 | 0 | 0 |
| `ed1d2eb59c` integer membership | 1,484 | 94 | 94 | 0 | 0 |
| `a30a8eeed9` matrix ordering | 1,486 | 93 | 95 | 0 | 0 |
| `a289af67e2` optional interval literals | 1,488 | 92 | 96 | 0 | 0 |
| `6bbcc65094` scalar literal annotations | 1,491 | 91 | 97 | 0 | 0 |
| `f719c84a95` structural payloads | 1,513 | 72 | 116 | 0 | 0 |
| `3046eab035` activation alternatives and samples | 1,520 | 66 | 122 | 0 | 0 |
| `2cc7826622` shared triggers before correcting local scope | 1,521 | 66 | 124 | 2 | 0 |
| `fef64a4d3a` graph binding checks | 1,523 | 64 | 124 | 0 | 0 |
| `af8d0edd83` imported enum diagnostics | 1,523 | 64 | 124 | 0 | 0 |
| `b9957718f7` dynamic enum storage and nested options | 1,531 | 58 | 130 | 0 | 0 |
| `e48d970ad7` checked generator layouts | 1,540 | 50 | 138 | 0 | 0 |
| `ca0bb816dd` lexical scope and owner transfers | 1,545 | 47 | 141 | 0 | 0 |
| `dccbcc5bb5` specialized row widths | 1,546 | 47 | 141 | 0 | 0 |
| Coordinate and range checks during development | 1,552 | 43 | 145 | 0 | 0 |
| Filter context and matrix edits during development | 1,555 | 40 | 151 | 3 | 0 |
| Preserved axes during development | 1,560 | 35 | 153 | 0 | 0 |
| Unfiltered widths before the orbit rerun | 1,562 | 34 | 154 | 0 | 0 |
| `73f3eb4129` combination result axes | 1,561 | 35 | 153 | 0 | 0 |
| `0d19de4eca` snapshot combinations | 1,562 | 34 | 154 | 0 | 0 |
| `f89d3f2934` matrix joins and nested axes | 1,567 | 30 | 158 | 0 | 0 |
| `e06857bbfd` set and text conversion | 1,576 | 23 | 165 | 0 | 0 |
| `d8b74aca00` map entries and tuple rows | 1,579 | 22 | 167 | 1 | 0 |
| `2f569a94f6` column uses, intervals and declarations | 1,582 | 20 | 168 | 0 | 0 |
| `81c7cf84e2` inputs and declaration-only documents | 1,589 | 15 | 173 | 0 | 0 |
| `c8ec074979` exports and resource grants | 1,593 | 13 | 175 | 0 | 0 |
| `0cfb561d35` element calls, sets and tuples | 1,606 | 4 | 184 | 0 | 0 |
| `aa6d6f05e6` recursive bindings and literal assembly | 1,610 | 0 | 188 | 0 | 0 |
| `d67ee550d9` recursive contexts and extra controls | 1,613 | 0 | 188 | 0 | 0 |

`scripts/draft16_merge_progress.py` pins the original 1,560 cases by
suite, name and outcome. All 1,372 original passes survived. Another
53 tests contribute to the 1,613 total without increasing the recovery
count. Compared with `75945b6f4c`, 184 recovered test bodies are
byte-for-byte identical. Four gained checks and kept every original
line. All 20 recovered since `eb19121a32` have unchanged bodies.

#### What 100% establishes

The percentage measures recovery of the original failures. The current
production run also covers resolved ports, explicit publication, saved
results and module selection. The [language ledger](draft16-platform.csv)
still credits 282 of 283 groups. C-0603 remains partial. The retirement
audit still finds `typed_calls.rs`, `typed_aggregates.rs` and
`typed_scalar.rs`. The original seven files at `7e6bf7f6fa` totalled
4,754 lines. Remaining work includes moving the emission decisions into
the shared expression, collection and activation code, testing the
remaining native cases, reviewing the stack and verifying the landed
tree on `integration/v0.4`. See the [release checklist](https://github.com/mech-lang/mech/issues/1032).

#### Document inputs, collections and recursive calls

- A standalone graph can expose a bare input and retain unresolved
  aliases as metadata. Live roots require a resolved context and input
  type. The first change admitted two invalid runtime programs. Both
  original tests failed before `9fb7a7f7c5` and passed after it.
- [Runtime admission](https://github.com/mech-lang/mech/blob/d67ee550d95d5cd7a5e710a97faf27bdd6862e2c/src/runtime/src/runtime/program/compiler.rs#L1092-L1108) separates live requests from explicit grants. Detached
  writes require a matching request, including writes in handlers.
  Invalid definition targets fail at the resource path before evaluating
  the initializer or asking a provider for a schema.
- Unary functions receive one checked element at a time. Matrix axes
  remain with the producer. A set may shrink when two calls produce
  the same key. Whole-collection parameters consume their argument
  once. A tuple pattern on one parameter matches the fields of that
  value. Wildcard fields are specialized independently on each call.
- Match arms restore hidden names on exit. Direct and mutual recursion
  cannot cross a comprehension invocation. Entering a recursive function
  from a comprehension remains legal. A recursive callback initially
  failed a runtime test because its context was counted as a data field.
  `d67ee550d9` separates those positions without granting a provider
  access to the frame.
- Matrix literals use the common assembler. The artifact can retain
  individual scalar constants and fold the matrix into a single constant.
  The invalid-input test checks that a failed turn cannot publish.

#### Broader caller checks

The first comparison outside the 11 trial suites ran 56 cases. Production
passed 53 and the trial passed 52. Both rejected the invalid resource
definition, but only production reported the specific target error.
Both also failed three structure checks on the independent expression
API. The generated graph includes a finite check after each floating
addition. The assertions now count those checks, preserve the two
addition witnesses and single guard, and mutate the actual nested
match. The exact decode limit admits five operations and rejects four.

Both paths now pass all 56 cases and a new check for diagnostic order.
These 57 cases are excluded from the 188 denominator. The additional
test binary for sequence buffers selected no cases in this profile.

At `dddc347ba8`, the combined runs passed the same 1,670 engine tests
on each path. Four focused checks also passed with conversions enabled
and disabled. The Unicode helper now follows the feature setting of
its only caller. The production runtime repeated its result of 1,799
passes with one manual profiler ignored.

The broader checks at `d67ee550d9` covered the standard library and
native backend. All 36 standard library caller checks passed. The
separate native suite again passed 63, failed 11 and ignored two. All
11 diagnostics matched the previous run, including seven compilation
errors, two backend failures and two failing assertions. See
[#1055](https://github.com/mech-lang/mech/issues/1055). No hosted CI was run.

#### Matrix joins, collection stores and table columns

Between `867e5e569b` and `2f569a94f6`, the trial recovered 14 more
original failures. All 12 cases selected before the first change
failed. The complete runs also recovered the nested container and
declaration checks. For each of the 14, the test body is identical
at `75945b6f4c`, `867e5e569b` and `2f569a94f6`. The 20 remaining
diagnostic excerpts match the preceding checkpoint.

At `2f569a94f6`, 164 of the 168 recovered test bodies match
the baseline byte for byte. The four that changed retained all their
original lines. They added checks for assignment diagnostics, repeated
names, invalid state machine calls and nested suspension. This
comparison covers the test functions themselves. Shared helpers may
have changed.

| Revision | Change for [#1034](https://github.com/mech-lang/mech/issues/1034) | Production lines added / removed | Test lines added / removed |
| --- | --- | ---: | ---: |
| `8030276820` | Resolve bracket operations and check computed result widths | 56 / 7 | 24 / 0 |
| `f89d3f2934` | Preserve accepted inner axes in matrix stores | 3 / 1 | 0 / 0 |
| `ddbafd632b` | Distinguish set size from key shape and check typed extents | 58 / 21 | 29 / 0 |
| `e06857bbfd` | Check set initialization and optional number parsing | 251 / 111 | 45 / 0 |
| `f5ab7dbdf9` | Share qualifier lowering and check map entries | 175 / 57 | 31 / 0 |
| `bfecd7b1e6` | Check tuple rows before building the table | 79 / 18 | 18 / 0 |
| `d8b74aca00` | Exercise repeated publication failures from source and bytecode | 0 / 0 | 43 / 0 |
| `8125f6aa16` | Preserve each caller's table field orientation | 68 / 17 | 13 / 6 |
| `85145c9ff5` | Check the literal suffix against the declared interval | 77 / 33 | 27 / 0 |
| `2f569a94f6` | Reject reserved declarations and distinguish cycles from missing names | 71 / 7 | 0 / 0 |
| Cumulative diff | `git diff --numstat 867e5e569b 2f569a94f6` | 827 / 261 | 224 / 0 |

The individual rows compare each change to its parent. The cumulative
row counts inline verifier tests with the other tests. The retirement
audit still exits 1 with three of the seven original files present.
The seven totaled 4,754 lines at `7e6bf7f6fa`. The remaining files are
`typed_aggregates.rs` (1,604), `typed_calls.rs` (2,017) and
`typed_scalar.rs` (2,116). Their combined size increased by 29 lines
to 5,737. No audited symbol matched. The four production entry points
still need migration.

**Bracket syntax and nested matrices.** The computed tuple-row join
failed at `matrix/horzcat` on a host with only resident primitives.
`source_semantics::operator_catalog` now distinguishes bracket joins
from calls to exported names. Selection, verification and emission
use the same rule. If the host exports the operation, its contract
governs even when the requested overload is missing. Otherwise the
syntax can use an installed resident join without making a function
visible. `Frame::aggregate` checks the calculated width against the
result after the join has computed the sum.
`Scalars::store_matrix` preserves the inner axes when a receiver
already accepts them. The first full run recovered the join and
three nested execution cases.

**Set and optional conversions.** `Kind::ExactSet` records a declared
number of distinct keys independently of the dimensions of each
matrix key. It follows the existing variants so the serialized tag
for `Set` stays unchanged. `CheckedCast::initializer` and
`Frame::initializer_value` carry a checked conversion to the existing
store. A matrix with three cells can produce a set of two keys.
The check uses the converted keys. Direct optional text conversion
and row conversion now share `CheckedCast::text_number`. The pattern
checker also accounts for the absent case. The second run recovered
seven more tests, including signed and floating-point conversions.

**Maps and tables.** Matrix, set and map comprehensions share
`Module::iteration` for generator bindings, local definitions and
filters. `CheckedIteration::pair_store` verifies the map entry the
builder receives. `CastPlan::TupleRows` checks the tuple arity,
field conversions and known row count before the call to
`table_from_tuple_rows`.
The public runtime test starts with two distinct keys or two rows.
On the next tick, a duplicate or a filter leaves one. Two successive
attempts must fail and leave the last published output intact.
It runs with plain source, an unrelated unit declaration and a
transitive import.

**Table column orientation.** At `d8b74aca00`, map and table
construction passed but the existing multiline table test failed.
The two existing tests require different shapes. This change
preserves that behavior. Section 5.5 describes a column as a vector
and leaves this distinction between callers unspecified.
For two rows, the published expression `t.y` returns a 2 by 1 column.
Binding `v := t.y` uses the member as a 1 by 2 logical row.
`FieldUse` distinguishes output, member and write sites. The verifier
checks the selected axes, and emission transposes only where needed.
The new verifier test covers both uses and rejects inconsistent
axes. The final run restored the multiline case.

**Literal and declaration checks.** Both literal paths use
`interval_literal_data` to check the explicit integer suffix, base
kind and bounds. Extents resolve integer aliases before use.
`Declarations::bind` owns the reserved-name check. When direct
aliases stop resolving, their retained names distinguish a cycle
from an absent declaration. The original declaration test now
passes with its expected diagnostics.

**Local checks at `2f569a94f6`.** Production passed 1,602 engine
tests, 1,799 runtime tests and 36 caller tests. Only the manual runtime
profiler was ignored. The trial ran the same 1,602 engine tests,
matched by suite and name. Every earlier production test kept its
outcome. The eight new C-0603 rows reference 23 distinct tests. All
21 engine tests on these rows passed on both routes. The core and
public runtime tests passed. The reference audit checked 577 rows
from 88 revisions. It excludes partial groups such as C-0603.

The core library passed 499 tests, syntax passed 615 and the
compiler-only engine run passed 635. These suites overlap. Six
engine profiles, core `no_std`, the engine test build, both
architecture checks and 85 Python tests passed. The matrix harness ran
on the interpreter, resident CPU, native JIT and Metal with
optimizations off and on, using source, compiled artifacts and
decoded bytecode. It checked both rejected publications on every
configuration.
Counters reset between loads. The final matrix case recorded
zero dispatched kernels. Separate Metal controls recorded five
kernels for a filtered dot product with optimizations off and
two with them on. The final live sum used one kernel in both
configurations.

The separate native suite passed 63 tests, failed 11 and ignored two.
All 76 outcomes matched the previous run. Ten failure messages
matched exactly. The optional string pair case now gets through
the split examples. Its next program passes `parse-u64`'s optional
result to `descend`, whose second parameter requires `u64`. The
failure moved from the match at line 6 to that call at line 14.
Seven compiler errors, two backend errors and two assertions
remain under [#1055](https://github.com/mech-lang/mech/issues/1055).

The new code applied cleanly to both saved integration candidates.
Both local #1031 array configurations passed 21 tests with the
existing driver correction. The full PolyBench corpus was excluded.
The live #1000 and #1001 heads still conflict in five files. The
direct #1030 and #1031 comparison still conflicts in
`polybench_qualification.rs`. Hosted CI remains deferred.

Run the focused checks below in production. For the trial meter,
use the baseline and the full run of all 11 engine test binaries
from the isolated checkout.

```sh
cargo test --locked --offline -p mech-core --features full --lib typed_extents_and_distinct_key_counts_are_independent
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib -- resident_assembly_does_not_export_a_function a_declared_set_store_cannot_reuse_the_matrix_cell_count optional_parse_checks_payload_and_absence_independently map_yields_retain_the_checked_pair_conversion tuple_rows_verify_count_width_and_column_orientation an_integer_suffix_must_agree_with_the_declared_interval
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test draft16_graph -- published_collections_check_the_actual_number_of_keys_and_rows
python3 -B scripts/draft16_merge_progress.py cut-sets.log consolidated.log
```


#### Matrix selection, live edits and combination results

Between `969cdf7dbd` and `0d19de4eca` the checked route recovered 13
more original failures. All 14 selected tests failed in the first
focused run. The captured-constant case still fails. The test expects
an `f64` constant for a schema corruption check after folding.

| Revision | Change for [#1034](https://github.com/mech-lang/mech/issues/1034) | Production lines added / removed | Test lines added / removed |
| --- | --- | ---: | ---: |
| `947229adc6` | Shared coordinate bounds and view-relative positions | 96 / 27 | 68 / 0 |
| `d6404e2a29` | Integer evidence at ordinal uses | 120 / 50 | 105 / 0 |
| `814758069f` | Evidence for the current matrix version | 107 / 24 | 0 / 0 |
| `4ed9a4ac29` | Preserve axes and check each promoted store | 36 / 28 | 57 / 5 |
| `73f3eb4129` | Shared filter context and operator diagnostics, verified widths | 229 / 125 | 0 / 0 |
| `0d19de4eca` | Propagate snapshot layout to combinations | 4 / 2 | 19 / 0 |
| Cumulative diff | `git diff --numstat 969cdf7dbd 0d19de4eca` | 563 / 227 | 244 / 0 |

Each revision is compared with its parent. The cumulative row counts
inline tests in the selector, verifier and comprehension modules as
tests. The retirement audit still exits 1. The seven original files
at `7e6bf7f6fa` totaled 4,754 lines. Three remain with 5,708 lines,
up eight from `969cdf7dbd`. The audit found no named symbol hits.
No document entry point or legacy file was retired in this range.

**Coordinate edits.** The old gather check rejected a matrix of
coordinate pairs. `CheckedSelection::gather_cell` now checks the rank
and element kind. `Scalars::matrix_selector` and
`SemanticBuilder::lower_coordinate_selector` both use
`SemanticBuilder::coordinate_indices` on the selected view.
`Frame::coordinate_offset` and the resident `coordinate_indices`
use the same portable column-major calculation in
`mech_core::selector::coordinate_ordinal`. The resident copy of that
arithmetic is gone. `signed_positional_ordinal` and checked floating
coordinates share `signed_float_ordinal`. The new public test repeats
a coordinate, rejects two invalid turns without publishing the earlier
edit or staging effects, and then retries. The row goes from [3, 5]
to [33, 6], stays there on both failures and ends at [63, 7].

**Range uses.** An ordinary generator over `1..3` formerly produced
unsigned values in the trial. It now yields floating-point values.
`Frame::integer_grid` identifies open integer lanes that survive a
filter unchanged. `Frame::position_input` can give a selection an
unsigned view without converting the stored generator. The document
builder's separate `unsigned_range_filter` method is gone. The
document and checked comprehension callers use the same filter rule
with their respective name lookups. An intermediate run lost the
unsigned filter case and the next run recovered it. The runtime
test gathers columns with three, two, one and zero rows.

**Edits and failure timing.** A retained sample could make a later
read look constant. That caused an early zero-divisor error and
allowed the checker to rely on stale values. `Binding::begin_edit`
preserves axes and the initial seed. The edited binding loses its
known contents. A candidate sample can still diagnose a proven
integer overflow. Promoted floating-point results encounter the
integer store check on each selected occurrence. Invalid positions
in a live edit abort the candidate. The verifier caught three cases
where discarding contents had also discarded address evidence.
`4ed9a4ac29` keeps the axes when composing the addresses.

**Widths and layout.** Matrix blocks now enter the join before the
result is converted to the receiver. `CheckedIteration` checks the
unfiltered width against the generator. A known mismatch fails
during checking. The checked call and ordinary operator paths use
`operator_diagnostic`. The runtime preflight found four orbit failures
and a changed overflow diagnostic. Restoring the fixed result of
`n-choose-k` for a represented input and a closed count keeps the
orbit gather at one row of 45 entries. The focused rerun passed all
ten tests, including candidate rejection.

That width fix exposed a separate storage error at `73f3eb4129`.
For four values taken two at a time, the checker correctly predicted
a 2 by 6 result. The resident binder chose a dense output for an
input supplied as a snapshot. The existing snapshot propagation in
`resident/general` now covers matrix combinations. The regression
checks all twelve values after activation and on the next turn, with
and without an unrelated unit declaration. The trial regained the
combination test. The original 13 newly passing test bodies match
both `75945b6f4c` and `969cdf7dbd`. Of 34 remaining diagnostic
excerpts, 33 are unchanged. The tuple-row join now reaches a missing
`matrix/horzcat` operator at the same source location.

**Local checks at `0d19de4eca`.** The production runs passed 1,596
engine tests, 1,798 runtime tests and 36 caller tests. The trial
ran the same 1,596 engine tests, matched by suite and name. The manual
runtime profiler was ignored. Five partial C-0603 rows name 21
tests. All 17 engine tests on these rows passed on both routes.
The three public runtime tests and the core ordinal test passed.
The reference audit checked 577 credited rows from 88 revisions.

The full core library passed 498 tests, syntax passed 615 and the
compiler-only engine run passed 630. These counts overlap.
Six engine profiles, core `no_std`, the engine test build, two
architecture checks and 85 Python tests passed. The matrix checks
ran on the interpreter, resident CPU, native JIT and Metal with
optimizations off and on. Each used source and decoded bytecode.
These comparisons cover values and failures. The counters reset on
each load and show zero dispatched kernels for the last matrix harness
case. In the separate Metal controls, the filtered dot product used five
kernels with optimizations off and two with them on. The final live
sum used one kernel in both configurations.

The native run passed 63 tests, failed 11 and ignored two. All 11
failure messages and locations matched the preceding checkpoint.
Seven compiler errors, two backend errors and two assertion failures
remain under [#1055](https://github.com/mech-lang/mech/issues/1055).
Both local #1031 array rehearsals passed 21 tests with the earlier
driver correction. The full PolyBench corpus was excluded. The code
applied cleanly to both saved integration candidates. The original
#1000 and #1001 heads still conflict in five files. The direct #1030
and #1031 comparison conflicts in `polybench_qualification.rs`.
Hosted CI remains deferred.

Use the first three commands for production controls. The trial
meter requires the baseline and complete logs of all 11 binaries
from the disposable checkout.

```sh
cargo test --locked --offline -p mech-core --features full --lib coordinate_ordinal_checks_the_flattened_portable_limit
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib -- coordinates_use_their_own_axis filters_preserve_integral_lanes checked_matrix_edits_retain_the_seed
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test draft16_graph -- coordinate_updates_recheck_the_view filtered_integer_gathers_keep_live_column_lengths fixed_combination_axes_preserve_snapshot_inputs
python3 -B scripts/draft16_merge_progress.py cut-sets.log consolidated.log
```

#### Dynamic payloads and collection bindings

Between `af6553e794` and `dccbcc5bb5`, 17 original failures recovered.
The focused run began with 16 failures. All 16 passed, along with a
new nested integer check. The complete trial also recovered
`comprehension_forward_bindings_keep_an_existing_outer_value_visible`.
The earlier capture of 7 survives two iterations and sums to 14.

| Revision | Change for [#1034](https://github.com/mech-lang/mech/issues/1034) | Production lines added / removed | Test lines added / removed |
| --- | --- | ---: | ---: |
| `b9957718f7` | Dynamic payloads and constant storage | 225 / 201 | 144 / 0 |
| `2abea337d7` | Correct delimiters in a new core test | 0 / 0 | 2 / 2 |
| `e48d970ad7` | Lexical generator projections | 309 / 129 | 58 / 7 |
| `ca0bb816dd` | Enclosing bindings and ownership | 105 / 58 | 39 / 0 |
| `dccbcc5bb5` | Project the actual component width | 173 / 76 | 44 / 0 |
| Cumulative diff | `git diff --numstat af6553e794 dccbcc5bb5` | 794 / 446 | 285 / 7 |

Rows compare each commit with its parent. The cumulative diff counts
inline tests in the verifier and comprehension modules as tests.
The seven original `typed_*.rs` files at `7e6bf7f6fa` total 4,754 lines.
Three remain at this checkpoint, totaling 5,700 lines, up five from
`af6553e794`. The retirement audit exits 1 with no named symbol hits.

**Constructors.** The checked route previously rejected a wildcard
payload before graph construction. `Kind::Dynamic` now describes a
value with an addressable schema. `Kind::Any` still permits inference.
`CheckedTag` retains the constructor occurrence, payload and result.
The `Expr::Tag` branch moved from `Scalars::aggregate` to
`Scalars::producer`, which calls `pack_tag` before applying any
outer optional lift. Verification rejects missing or exchanged
evidence. Narrowing a dynamic payload still leaves the variant open.

`SemanticBuilder::constant_dynamic_option`, `PendingConstant::dynamic_payload`
and `SourceSchemas::dynamic_payload_id` were removed together with the
separate finalization pass. Numeric and exact literals use
`wrap_present` and the existing embedded constant path. The decoded
nested option holds `7u16`. The separate core test initially passed
undelimited text to `Kinds::resolve` and failed before the assertions.
The next commit fixed those two inputs. The engine trial excludes
the core library tests.

**Patterns.** The old `operands::binding_pattern` walker rejected bare
variants and treated repeated names as fresh variables.
`GeneratorLayout::resolve` calls `collection_pattern_in` once in the
declaration environment. The checked layout records the source,
element, schemas, ordered slots and equality references.
`GeneratorPattern::project` moved to `GeneratorLayout::project`.
The checker, verifier, closed loop evaluation and machine tuple
bindings share the projection. The graph emitter maps the recorded
slots to nodes. It no longer builds an annotation map or calls
`collection_pattern_in` again in `resolved_generator`. Dynamic
narrowing and missing children can skip a row. Replacing an equality
filter with a wildcard layout fails at the generator before emission.

**Scope.** The old loop installed each name into its caller's bindings
and removed it unconditionally on exit. Nested shadowing could fail
at checking as a duplicate definition. `LoopScope` installs names
after evaluating each initializer or source. It restores the previous
cell with any committed transfer. The two nested captures return 6
and 3. Transferring an enclosing owner twice still fails. A second
definition at the same lexical level still fails.

**Imported row widths.** The trial passed all of its original successes
at `ca0bb816dd`. The public runtime nevertheless failed
`resident_weighted_search_preserves_imported_row_widths` while building
the graph. An inferred field took its abstract kind's dimensions
instead of the specialized source dimensions. The preflight stopped
after recording the error. `GeneratorLayout` now keeps a storage schema
only for explicit annotations. `CollectionPattern::try_map_with`
projects each inferred child from the real source edge.
`PatternComponent::body` replaces field, array and payload lookups
in `validate_pattern` and supplies the child schema to the source
builder. This also resolves an artifact-only build error in the
intermediate edit where only the source compiler read the indices.
One checked pattern projected widths 2 and 4. Imported A* search
found cost 10 with and without a unit declaration. The additional
width test raised the pass total by one. The recovered set stayed
at 141. All 47 remaining diagnostic excerpts matched the previous
checkpoint at `af6553e794`.

**Local checks at `dccbcc5bb5`.** The 17 recovered test bodies
matched both `75945b6f4c` and `af6553e794`. Production passed 1,593
engine tests, 1,795 runtime tests and 36 caller tests. The one
ignored runtime test is a manual profiler. Four new partial rows
for C-0603 name 35 tests. All 31 engine tests on these rows passed
in both configurations. Three runtime tests and one core test
also passed. The reference audit checked 577 credited rows.

The full core library passed 497 tests. Syntax passed 615, and
the compiler-only engine run passed 627. Test counts overlap
across configurations. The engine test build, six engine feature
profiles, core `no_std`, two architecture checks and 85 Python tests
passed. The executor harness returned the dynamic payload sequence
0, 1, 2, 3 under interpreter, resident CPU, native JIT and Metal
configurations with optimizations off and on. This comparison
checks results. Only the separate dispatch controls measure kernels.

The native run passed 63 tests, failed 11 and ignored two. All
11 failure messages and locations matched the previous checkpoint.
Seven are compiler errors, two are backend errors and two are
assertion failures. [#1055](https://github.com/mech-lang/mech/issues/1055)
remains open. Both local #1031 array rehearsals passed all 21 tests
with the prior driver repair. The full PolyBench corpus was excluded.
Hosted CI was deferred. The integration branch has not advanced.

Run the focused projection and imported-search checks in the
production checkout. The trial meter takes the original baseline
and a complete run of the same 11 binaries in an isolated checkout.

```sh
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib -- inferred_generator_fields_keep lexical_collection_pattern_schemas nominal_enum_patterns_reject checked_tuple_generators_bind generator_comparisons_require shadowing_
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,compute --test canonical_call_visibility -- resident_weighted_search_preserves_imported_row_widths standard_graph_search_uses_unique_neighbors_and_reachable_distances
python3 -B scripts/draft16_merge_progress.py cut-sets.log consolidated.log
```

#### Structural patterns, activation samples and shared triggers

Between `b0b16e1f7e` and `af8d0edd83`, 27 more of the original
failures passed. Five new engine tests and two runtime tests extend
the controls. The four new C-0603 rows name 22 tests. Seventeen ran
in both engine configurations and five ran in the public runtime.
The new runtime tests exercised source, artifact and decoded bytecode with
optimizations off and on.

| Revision | Change | Production lines added / removed | Test lines added / removed |
| --- | --- | ---: | ---: |
| `f719c84a95` | Structural pattern bindings and coverage | 482 / 340 | 180 / 3 |
| `3046eab035` | Sampled comparisons and activation arms | 349 / 130 | 14 / 0 |
| `2cc7826622` | Per-declaration handler contracts | 262 / 227 | 92 / 11 |
| `fef64a4d3a` | Graph storage constraints at the binding | 37 / 29 | 0 / 0 |
| `af8d0edd83` | Constructor and pattern declarations | 15 / 34 | 0 / 0 |

Counts compare each revision with its parent and assign inline
verifier tests to the test column. Run
`git diff --numstat b0b16e1f7e af8d0edd83` for cumulative changes. The three
remaining `typed_*.rs` files total 5,695 lines, up 12. The retirement
audit still exits 1.

**Patterns.** The checked route used to reject a structural pattern
as an operand or treat the entire payload as a binding. A retained
arm now keeps its pattern syntax. The checker uses the lexical
pattern builder in the declaration environment and stores the
subject, source, ordered bindings and comparisons at that arm.
`CollectionPattern::try_map` visits the layout for storage and
emission. Coverage keeps correlations between fields and residual
extents after rest patterns. Two distinct Boolean cases cover a
Boolean payload. Duplicating one case or guarding the only other
case leaves a gap. Removing a checked pattern or substituting its
neighbor fails verification at the affected arm, even with a final
wildcard. These changes recovered 19 cases.

**Activation arms.** The authored alternatives now reach the
activation together. A comparison reads its sampled inputs on the
event. Local bindings use consecutive slots even when two sampled
comparisons surround a repeated binding. The bytecode checks reject
an ordinary pattern that claims an activation sample and a partial
payload match that claims exhaustive coverage. This recovered six
more cases.

**Shared triggers.** Document collection validates trigger names
and nested declarations. Handlers keep their own lexical bodies,
provider requirements and state owners in source order. The event
write bound sums the individual bounds. Exchanging grants between
two handlers fails at the first write that loses its authorization.
Two handlers can reuse a local name and update distinct registers
in either order. The outputs are 0, 23, 46 and 69. Assigning the same
register from two handlers remains an error.

The shared trigger and preflight tests recovered two cases.
At `2cc7826622`, rejecting mutable locals during collection also
broke two existing module tests, for owner rollback and integer
inference. At `fef64a4d3a`, the graph builders share the check
when they receive the binding. An independent module can use
transient mutable locals. A graph activation cannot introduce a
new mutable register. Both module tests and the graph refusals
pass together.

**Imported variants.** The full runtime comparison also caught a
diagnostic change outside the trial. The lexical builder correctly
refused `:event/idle(x)`, but reported a generic comprehension error.
At `af8d0edd83` it uses `resolve_tag` for the qualifier, ordinal and
payload requirement. The second variant lookup is gone. The empty
variant now reports `unexpected-enum-payload`, the misspelled
qualifier fails and `:event/data(x)` with a guard returns 3 before
and after decoding. The trial has the same 64 remaining failures.

**Local checks.** Production passed 1,587 engine tests, 1,794
runtime tests and 36 caller tests. One manual runtime profiler was
ignored. The native test for collecting rows of enums with payloads
now passes. Of 76 native tests, 63 passed, 11 failed and two were
ignored. All 11 failures match the previous diagnostic and location.
Seven are compiler errors, two are backend errors and two are
assertion failures. [#1055](https://github.com/mech-lang/mech/issues/1055)
remains open.


#### Interval operations and literal annotations

Five more original cases pass between `dbe514c1ba` and `6bbcc65094`.
The final repeat used the original baseline and all 11 binaries.
The new tests add six engine cases and one runtime case. The four
new C-0603 rows name 15 controls. All 14 engine controls ran in
production and in the trial. The runtime control exercised source,
artifact and decoded bytecode with optimizations off and on.

| Revision | Shared behavior | Production lines added / removed | Test lines added / removed |
| --- | --- | ---: | ---: |
| `ed1d2eb59c` | Reified integer interval membership | 218 / 45 | 154 / 0 |
| `a30a8eeed9` | Matrix ordering and scalar broadcasts | 77 / 5 | 85 / 50 |
| `a289af67e2` | Optional numeric payload and signed minimum | 78 / 24 | 43 / 3 |
| `6bbcc65094` | Boolean and string literal annotations | 170 / 104 | 116 / 7 |

Counts use each commit's parent and include inline verifier tests
in the test column. Use `git diff --numstat dbe514c1ba 6bbcc65094`
for the cumulative file changes. The retirement audit still exits
1. The three files total 5,683 lines, up 25. The new common owners
remove duplicate decisions, but the remaining adapters and separate
production routing still need work.

**Membership.** The checked call used to send the reified interval
in `9999 ∈ ⟨u64:0..=9999⟩` to the set catalog. The shared operator
decision now keeps the interval and polarity at the call. A literal
without a representation can take the base width when it fits.
An explicit width, a floating value or another interval keeps its
own kind. The verifier checks inputs, result, polarity and domain.
Emission uses the same comparisons and Boolean operations as an
ordinary expression. The native standalone membership test passes.
The separate set dispatch test still checks the selected export.

**Ordering.** For interval matrices, a view of the scalar's base
integer would discard evidence required by the comparison kernel.
The checked operation now retains both edges when their exact
domains agree, including row, column and scalar broadcasts. The
two highest `u128` values compare correctly in both operand orders.
Scalar comparisons still allow lossless promotion.

**Optional intervals.** The checker and graph builder now share
the literal conversion, including negation before conversion of a
signed minimum. A value-only test passed even when the optional
payload lost its interval. The new check compares the original
expression's schema with both artifacts, including the open end
in `2<u8:1..10?>`. Presence preserves a matching refinement.

**Boolean and string aliases.** The document environment resolves
the annotation once. Both paths consume its storage and optional
wrapper. Verification rejects missing or changed literal evidence
at the original occurrence. The public test checks the value,
schema and diagnostic location for valid and incompatible aliases.
The checked projections also run with `d<m> := 1`. A standalone
ordinary document with that unrelated unit still reports an
unsupported annotation. Runtime membership through a transitive
typed import passes. Aliases in collection extents remain open.

**Executor checks.** At `c476debcfd` the runtime and GPU harnesses
share the same membership inputs and assertions. This test-only
change adds 33 lines and removes 19. The test compares both operators
through four turns, with source, artifact and decoded bytecode,
optimizations off and on, and plain, unit and imported environments.
The interpreter, resident CPU, native JIT and Apple M3 Metal
configurations agree. Integer membership uses the resident comparison
machinery. The floating-point counters record no kernels for its
last decoded example.

In `dependent_intervals_all_executors`, a valid index allowed a
single floating-point multiplication. For each route and optimization
setting, the interpreter used one host lane. Resident CPU, native JIT
and Metal each dispatched one lane. Metal recorded one readback.
Two invalid index retries stopped before dispatch and kept 60 as the
published output. Switching to a valid index produced 20. The retained
interval and successful integer domain controls passed too.

The additional runs passed 615 syntax tests, 496 core library
tests and 621 compiler-only engine tests with no tests ignored
across these runs. Counts overlap with the other configurations.
The two additional host checks for live floating-point edges, units
and shapes also passed.

**Local checks.** Production passed 1,582 engine tests and 1,792
runtime tests with one manual profiler ignored. The 36 standard
library caller tests, 22 focused core tests, six engine profiles,
core `no_std`, both architecture checks and 85 Python tests passed.
The native suite passed 62, [failed 12](https://github.com/mech-lang/mech/issues/1055)
and ignored two. The standalone membership case went from failing
to passing. The other 12 failures have identical locations and
messages to the previous checkpoint. Eight stop at compilation,
two at native lowering and two at assertions.

Both saved private rehearsals gave identical trees by three-way
application and independent merge. The 21 array example tests passed
in both configurations with the same results as at `dbe514c1ba`.
The earlier fixture correction remains local to the rehearsal.
A direct comparison with #1031 at `84baae8fb8` still conflicts in
`hosts/gpu/examples/polybench_qualification.rs`. The original
#1000 and #1001 heads still conflict at five paths. Comparison with
MachSuite at `4920bf4e27` is clean. The full PolyBench corpus,
hosted CI and the live integration branch remain unqualified here.

#### Matrix block assembly

At `2708bb65bf`, one more original case passes. A comprehension
that yields two rows of three numbers used to construct a row of
two matrices. The checked plan now keeps the shape and count of
the yielded blocks. `SemanticBuilder::assemble_collection` replaces
the separate checked matrix assembly. Both paths now use it to join
blocks horizontally. Explicitly nested matrices stay nested. A set
keeps its keys. A dense row or column read with a scalar index
bound by a generator uses the existing work bound for dense
operations. A dynamic yield count does not prove
a fixed output width.

The ledger adds three controls to C-0603. The verifier rejects
removed block evidence and changed counts, heights or element
kinds. A row join yields a 1 by 6 matrix. A column join and two
transposes each yield a 2 by 3 matrix. Both turns preserve the
full contents, including the transition from 7 to 8 at the last
position. These checks run on original and decoded artifacts with
optimizations off and on. The recovered test checks a 2 by 2 matrix
product as the number of yielded blocks drops from two to one to
zero. An early test accidentally omitted transpose from its catalog.
The final test uses the standalone declarations without changing
catalog visibility.

The change adds 236 production lines, deletes 93 and adds 100 test
lines, including 39 inline. Retirement still exits 1 with no named
symbol hits. The three remaining files total 5,658 lines, including
1,608 in `typed_aggregates.rs`.

```text
git diff --numstat 1f4fe0c15a 2708bb65bf
56  1  src/engine/src/draft16/aggregate.rs
33  0  src/engine/src/draft16/instruction.rs
50  3  src/engine/src/draft16/verify.rs
38  21 src/engine/src/resident/general/comprehension.rs
80  65 src/engine/src/source_semantics/comprehension.rs
18  3  src/engine/src/source_semantics/typed_aggregates.rs
61  0  src/engine/tests/canonical_document_state.rs
```

Local production passed 1,576 engine tests, 1,791 runtime tests
with one manual profiler ignored, 36 caller tests and 22 focused
core tests. Six engine profiles, core `no_std`, both architecture
checks and 85 Python tests passed. The native suite again passed
61, failed 13 and ignored two. All 31 controls added since
`e069378295` were checked by name.

At this earlier checkpoint, one disagreement also affected native compilation. Both
`fixed_integer_interval_membership_checks_constant_and_kind_identity`
and `fixed_integer_interval_membership_checks_live_endpoints` pass
in production. In the trial, `9999 ∈ ⟨u64:0..=9999⟩` and the live
version with a declared alias reach `set/element-of`. Its second
argument is an integer interval. The same error stops the native
`thin::standalone_emits_refined_integer_membership` control.

In the local #1031 rehearsal, each of two feature configurations
passed 18 of 21 example tests before these changes. Matrix assembly
recovered both the fixed-width row case and the packed single
precision case. The last failure came from literal backslash escapes
in a multiline program in the local rehearsal. With line breaks
restored there, all 21 tests pass in both configurations. The
unchanged assertions require the default arithmetic failure and
success under explicit IEEE intermediate arithmetic. The fixture
correction is confined to the rehearsal. The direct comparison with
#1031 at `84baae8fb8` still conflicts in
`hosts/gpu/examples/polybench_qualification.rs`. The full PolyBench
corpus and hosted CI were outside these local checks.

#### Diagnostics, arguments and optional results

From `e069378295` to `9049640f1a`, 17 more original cases pass. The
ledger adds 28 controls across seven rows to C-0603. The group
remains partial.

* **Collection and linking** (`f61c539fa6`, five recoveries).
  `SourceSemanticError` carries the code, message and source anchor
  through collection, linking, graph compilation and the runtime.
  A duplicate name points to the second occurrence at revision 29
  on both compilation and loading. A failed load publishes no program.
* **Expressions and updates** (`09280ad658`, seven recoveries).
  The checker preserves the closest failing expression while adding
  surrounding context. An undeclared assignment points at its target.
  Invalid subscripts, values and uses of `ans` retain distinct ranges.
  A missing or nonoptional destination for `_` fails verification.
  An intermediate run lost a diagnostic code at the text boundary.
  The public module diagnostic now includes the code and cause.
  A second run caught a verifier test that substituted an empty
  literal without its own destination. The test now supplies a valid
  option and still rejects the invalid iteration carrier.
* **Call arguments** (`8ecc519893`, three recoveries). Both routes
  map written arguments to formal parameters before supplying a
  numeric context. The declarations of the same arity must agree.
  Exact integer extrema survive without passing through `f64`.
  Explicitly typed values keep their types and generic or ambiguous
  arguments follow the ordinary default.
* **Machine calls** (`7c48253990`, two recoveries).
  `DeclaredFsm::admit_call` checks the calling context, machine and
  suspension before argument lowering. A bad named argument retains
  its written position after reordering. The routes agree on the
  complete source anchor. Nested synchronous publications still
  reach the inner machine.
* **Caller checks** (`9049640f1a`). The first wider run exposed
  a caller expecting a string and three runtime failures. Standard
  library tests now check exact codes for member and table failures.
  Table rows keep the underlying diagnostic and column. A binary
  diagnostic retains the expression range and points to the operator
  at byte 22 or 25 as whitespace changes. A missing optional payload
  cannot supply a size. Its sibling can supply width two. Only size
  substitutions may change the receiving kind. The original runtime
  assertions pass unchanged.

| Revision | Production added / deleted | Tests added / deleted |
| --- | ---: | ---: |
| `f61c539fa6` | 301 / 165 | 55 / 14 |
| `09280ad658` | 481 / 314 | 54 / 7 |
| `8ecc519893` | 64 / 38 | 49 / 0 |
| `7c48253990` | 149 / 59 | 36 / 0 |
| `9049640f1a` | 63 / 21 | 47 / 7 |
| Sum of commits | 1,058 / 597 | 241 / 28 |

The count includes inline tests in the tests column. The five
commits add a net 461 production lines. The end-to-end diff counts
each changed line once.

```text
git diff --numstat e069378295 9049640f1a
23  0  src/core/src/type_system/kind/specialize.rs
20  0  src/core/src/type_system/kind/tests.rs
75  34  src/engine/src/draft16/aggregate.rs
5  2  src/engine/src/draft16/backend.rs
76  47  src/engine/src/draft16/call.rs
22  9  src/engine/src/draft16/catalog.rs
110  0  src/engine/src/draft16/diagnostic.rs
147  110  src/engine/src/draft16/eval.rs
71  19  src/engine/src/draft16/instruction.rs
19  2  src/engine/src/draft16/machine.rs
27  17  src/engine/src/draft16/mod.rs
91  77  src/engine/src/draft16/module.rs
54  43  src/engine/src/draft16/operands.rs
8  8  src/engine/src/draft16/table.rs
5  3  src/engine/src/draft16/turn.rs
58  14  src/engine/src/draft16/verify.rs
1  5  src/engine/src/source_semantics/document_assignment.rs
67  53  src/engine/src/source_semantics/document_fsms.rs
104  72  src/engine/src/source_semantics/document_lowering.rs
10  7  src/engine/src/source_semantics/document_types.rs
49  30  src/engine/src/source_semantics/frontend.rs
26  20  src/engine/src/source_semantics/typed_calls.rs
12  2  src/engine/src/source_semantics/typed_scalar.rs
50  1  src/engine/tests/canonical_call_literal_context.rs
9  0  src/engine/tests/canonical_document_state.rs
12  0  src/engine/tests/canonical_source_review.rs
38  2  src/engine/tests/canonical_source_semantics.rs
8  4  src/engine/tests/draft16/oracle.rs
4  3  src/engine/tests/draft16/replacement.rs
15  3  src/runtime/src/runtime/program/compiler.rs
4  4  src/runtime/src/runtime/program/compiler_execution.rs
2  2  src/runtime/src/runtime/program/mod.rs
25  0  src/runtime/src/runtime/program/tests/graph_loading.rs
27  7  src/stdlib/tests/sequence_sort.rs
```

The retirement audit still exits 1. Its symbol list has no matches.
Three files remain with 5,643 lines in total, up 16 since `e069378295`.
They are `typed_aggregates.rs` (1,593), `typed_calls.rs` (2,021) and
`typed_scalar.rs` (2,029). Independent document routing and parts of
call resolution, expression emission and control flow remain open.

At `9049640f1a` the local production runs passed 1,574 engine tests,
1,791 runtime tests with one manual profiler ignored, 36 caller tests
and all 22 selected core kind tests. Six engine profiles, core
`no_std`, both architecture checks and 85 Python tests passed.
The reference audit checks 577 credited rows. The partial group
controls were verified separately against the test logs.

The native suite passed 61, failed 13 and ignored two. Comparing
all 76 names with the previous run, only
`thin::standalone_emits_standard_text_transformations` changed.
It now passes after the `number/format-radix` call received the
declared unsigned argument kind.
[#1055](https://github.com/mech-lang/mech/issues/1055) remains open.
Hosted CI is deferred. These runs do not qualify the integration tree.

#### Nested updates, fields and live dimensions

At `4815b7231d` the trial recovered 35 additional original tests since
`b256c806a5`. All 35 are in `canonical_document_state`. The four new
regression tests have no effect on the 188-test denominator. The ledger
adds 13 named controls to C-0603 and leaves the group partial.

* **Nested matrix updates** (`075515dfe9`, 18 recoveries).
  `Form::Update` used to reject a second subscript during checking.
  `Frame::indexed_place` now composes addresses in the preceding view.
  `verify_place` checks the mutable root, each view, the operation and
  the receiving site before emission. Six altered plans fail this check.
  Both `document_selected_update` and `matrix_update` use
  `MatrixAssignment` to emit the existing ordered resident operation.
  The separate `document_nested_matrix_update` and its call are gone.
  A projected read is only needed for coordinates or relative bounds.
  A repeated row produces 14 then 18, including after decoding with
  optimization off and on. The full trial also covers logical masks,
  sparse updates, promotion, broadcast, rational powers, signed zero,
  overflow rollback and a successful retry.
* **Fields and parent addresses** (`cebaaf0a38`, three recoveries).
  The old table update intercepted a field beside an index while
  checking records. A matrix of records also lacked a payload schema
  at emission. `Frame::update_cell` and its separate update path are
  gone. `table_place` locates a table cell and the common assignment
  path checks and stores the replacement. `resolve_cell` retains
  parent addresses and rebuilds them in reverse order.
  `record_schema`, `select_fields` and `replace_fields` share field
  order and layout between callers. A swap yields 21 then 12 across
  turns in the original and decoded artifacts.
* **Standalone calls** (`f9d6eb7061`, ten recoveries). Qualified public
  math and matrix calls previously failed during name resolution.
  `CatalogScope` supplies standalone declarations alongside the matrix
  prelude and reduction exports. `call_with_receiver` uses the retained
  binding at selection. An early version exposed syntax-only strict
  equality and a name hidden by an alias, breaking three tests.
  Public declarations and module import selections now limit lookup.
  The verifier checks the original spelling. A standalone reference
  cannot authorize a configured distribution. The final run passed all
  three negative controls, plus the new spelling and visibility test.
* **Live dimensions** (`4815b7231d`, four recoveries).
  `platform_kind` previously rejected computed widths and
  `select_catalog_call` demanded a constant input length and count for
  every matrix combination. Normalized expressions remain on the
  resolved ports. A fixed count and input refine both axes. Otherwise
  the resident operation obtains the dimensions from the actual inputs.
  Choosing two of four yields a 2 by 6 matrix. Impossible constant
  selections still fail during checking. The first new test paired a
  stored floating count with unsigned lanes. The corrected test uses
  an unsigned count and retains the existing mixed-kind rejection.

| Revision | Production added / deleted | Tests added / deleted |
| --- | ---: | ---: |
| `075515dfe9` | 718 / 386 | 121 / 0 |
| `cebaaf0a38` | 428 / 271 | 67 / 40 |
| `f9d6eb7061` | 88 / 16 | 39 / 0 |
| `4815b7231d` | 31 / 22 | 28 / 0 |
| Sum of commits | 1,265 / 695 | 255 / 40 |

The totals count inline tests as tests and include changes to the
same lines in successive commits. The net production increase is 570
lines. The end-to-end diff below counts each changed line once.

```text
git diff --numstat b256c806a5 4815b7231d
305  41  src/engine/src/draft16/aggregate.rs
18  12  src/engine/src/draft16/call.rs
38  26  src/engine/src/draft16/catalog.rs
42  100  src/engine/src/draft16/eval.rs
55  8  src/engine/src/draft16/instruction.rs
15  3  src/engine/src/draft16/operands.rs
86  110  src/engine/src/draft16/table.rs
316  54  src/engine/src/draft16/verify.rs
166  95  src/engine/src/source_semantics/document_assignment.rs
49  0  src/engine/src/source_semantics/document_imports.rs
55  39  src/engine/src/source_semantics/frontend.rs
214  166  src/engine/src/source_semantics/typed_aggregates.rs
80  0  src/engine/tests/canonical_document_state.rs
```

The retirement audit still exits 1. The seven original files at
`7e6bf7f6fa` totaled 4,754 lines.
The remaining `typed_aggregates.rs` (1,593), `typed_calls.rs` (2,015)
and `typed_scalar.rs` (2,019) total 5,627 lines, up 48 from
`b256c806a5`. The audited symbol list has zero hits. Independent
document routing, declaration and call decisions, payload patterns,
control and handler lowering remain open in
[#1034](https://github.com/mech-lang/mech/issues/1034).

At `4815b7231d` the production engine passed all 1,572 tests. The
runtime passed 1,790 with one manual profiler ignored. All 36 standard
library and GPU caller tests passed. Six engine profiles and core
`no_std` built. Both architecture scripts passed along with 82
architecture tests and three tracker tests. The reference audit
verified 577 rows across 88 revisions. The 13 new controls in the
partial group were checked separately against their source revisions
and the production engine log.

The sparse checkout omits the native input fixture. The native
rerun used an isolated copy with `hosts/gpu/tests/fixtures/native`
from the tested commit. All 76 outcomes matched the previous run,
with 60 passing, 14 failing and two ignored. The failures remain
open in [#1055](https://github.com/mech-lang/mech/issues/1055).

Run the [production commands](#reproduction) and the two consumer
commands under [resolved source API and exact indices](#resolved-source-api-and-exact-indices).
The full trial uses the engine command with the four roots redirected
in a disposable copy. Run
`python3 scripts/draft16_merge_progress.py "$EXPERIMENT/cut-sets.log" "$EXPERIMENT/consolidated.log"`
on the complete logs.

The private index and an independent tree merge produced identical
trees for the 13 changed source and test paths against the saved
#1030 and #1031 rehearsals (`0a13f80fca28` and `92d3a8340b08`).
The direct merge with #1031 at `84baae8fb8` still conflicts in
`hosts/gpu/examples/polybench_qualification.rs`. The old #1000/#1001
pair retains five conflicts. The #1020 MachSuite merge tree was clean.
These are local rehearsals. Hosted checks, review and landing on
`integration/v0.4` remain open.

#### Decisions now shared

- In `7736ce5ccb`, both `CheckedCast` constructors use
  `conversion_input` to format a refined integer. `integer_storage`
  replaces the inline interval removal in arithmetic and supplies the
  same stored representation for formatting. A local cast previously
  failed during checking. The low latency native test now executes.
- In `d3709d759a`, `Expr::Project` no longer has a separate call path.
  `FunctionEnvironment::select_source_member` selects the receiver
  before `Expr::Call` binds explicit arguments. The scalar emitter
  no longer reconstructs the receiver. Table field IDs and sort
  directions stay distinct. `c4620acaba` restores the unavailable
  receiver diagnostic when an obsolete qualified spelling fails.
- In `b4349af615`, `Frame::table` and ordinary table assembly use
  `table_column_extent`. `CheckedTable::Columns` retains vector
  lengths. The verifier rejects forged lengths before emission.
- In `e3bd7b6b0d`, `position_input` carries the selected axis to
  `CheckedRange`. The checked path uses `matrix_selector_range`
  for signed endpoints on reads and writes. Previously a relative
  endpoint could fail during checking. In `820e23c90e`, the native
  column selection uses the existing gather for a single word row
  only when its schema preserves the selected width and source kind.
- In `1b4aa6a46d`, an exact host observation supplies the missing
  payload of a declared read. `bind_observations` shares
  `host_input_edge` with ordinary ports. Live provider reads keep
  their finite checks. The host binds its one input explicitly.
  `emit_resolved_catalog_call` uses `read_document_binding` for
  retained arguments. The EKF source previously stopped at a missing
  schema, then emitted 36 nodes without the four state reads. Both
  optimization settings now preserve 40 nodes, two writers and 15
  floating result checks.
- In `f223fe57cf`, the selection and emission paths share
  `exported_type` and `exported_contract`. `Scalars::invoke` uses
  `CatalogBinding::available` in place of its unconditional host
  lookup. A standalone projection can emit verified language
  operators such as transpose. An installed catalog, even an empty
  one, remains authoritative. Symbolic equality grants no named export.
- In `be90566d9b`, the word gather check sits with the other matrix
  shape predicates. It stays separate from #1031's floating row and
  column checks. This resolved two overlapping edits in
  `native_collection_templates.rs` during the rehearsal. Mixed word
  and floating outputs are rejected.

#### Verification and remaining work

At `f223fe57cf` the production engine passed all 1,566 tests. The
runtime passed 1,790 with one manual profiler ignored. Six engine
profiles and core `no_std` built. Both architecture scripts, 81
architecture tests and three tracker tests passed. The ledger audit
verified 577 completed rows. The eight partial entries added here
have 17 named controls with passing logs.

The native artifact suite at `f223fe57cf` passed 60, failed 14 and
ignored two manual cases. Three of the previous 17 failures now pass
and there are no new failures. Two programs that stopped at receiver
selection now reach object layout. The count and sort example needs
nine value slots against an expectation of two. Dynamic ranges use
11 against ten. Both output line counts agree. The other 12 cases
retain their first diagnostics. [#1055](https://github.com/mech-lang/mech/issues/1055)
remains open. These results are separate from the direct compiler trial.

At `be90566d9b`, the isolated index and independent tree merge
produced identical results for the rehearsed #1030 and #1031 layers,
respectively `1f5b43bc1fea` and `db4b31c68968`, before this report.
The expanded word gather test passed on Draft 16. The combined
#1031 tree passed all eight native collection template tests, including
word gathers and floating selection.
The MachSuite merge tree was clean. A direct merge of the historical
#1031 head still conflicts in `polybench_qualification.rs`. The two
older parent heads still have five conflicts. Hosted CI, reviews
and landing remain outstanding.

The retirement audit at `be90566d9b` found `compile_checked_calls`, its call to
`compile_checked_graph` and the latter's definition. The remaining
three `typed_*.rs` files then contained 5,621 lines. The seven original
files contained 4,754 at `7e6bf7f6fa`. Direct entry selection,
declaration handling, argument checking and parts of aggregate and
pattern lowering still need a single owner. Keep the ordinary entry
points until the remaining behavior has been verified.

Use the [same commands and profiles](#reproduction) with separate
Cargo target directories for the production and experimental builds.
Run the engine command once in each checkout. The trial changes only
the four direct callers to use the same verified module and graph
builder as the checked projection, including the standalone catalog
case. The local review packet under `target/draft16-review-<revision>`
contains its patches, complete logs and machine-readable comparison
in `experiment/`. The commands below run from the repository root,
with `EXPERIMENT` set to that directory.

```sh
python3 scripts/draft16_merge_progress.py "$EXPERIMENT/cut-sets.log" "$EXPERIMENT/cut-confirm.log"
python3 -B -m unittest scripts.tests.test_draft16_merge_progress
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_review --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --test canonical_call_literal_context --no-fail-fast --test resident_ekf_program_activation --test resident_ekf_program_execution --test canonical_document_state --test canonical_string_selection
cargo +nightly-2026-03-03 test --locked --offline -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy --test sequence_sort --test underscore_addressing --no-fail-fast -- --test-threads=1
cargo test --locked --offline -p mech-engine --features pure_text,native-artifact,full_compiler,serde,resident-artifact,mech-core/full --lib -- word_column_gathers
```

The net implementation delta is +861/−298 production lines,
+500/−55 test lines and +79/−0 measurement script lines. Counts
separate inline tests. Each commit is compared with its parent.

| Revision | Production | Tests | Script |
| --- | ---: | ---: | ---: |
| `7736ce5ccb` | +49/−11 | +20/−0 | 0 |
| `d3709d759a` | +225/−148 | +99/−54 | 0 |
| `b4349af615` | +211/−55 | +59/−0 | 0 |
| `c4620acaba` | +10/−1 | 0 | 0 |
| `e3bd7b6b0d` | +182/−33 | +29/−1 | 0 |
| `820e23c90e` | +33/−4 | +35/−0 | 0 |
| `ee83a4e495` | 0 | +41/−0 | +79/−0 |
| `1b4aa6a46d` | +70/−10 | +160/−0 | 0 |
| `f223fe57cf` | +76/−37 | +47/−0 | 0 |
| `be90566d9b` | +35/−29 | +10/−0 | 0 |

`git diff --numstat 75945b6f4c be90566d9b` produced the following.

```text
1  1  hosts/gpu/src/native_artifact/program/thin/emit_flow.rs
1  1  hosts/gpu/src/native_artifact/program/thin/flow_library.rs
2  2  hosts/gpu/src/native_artifact/program/thin/lower.rs
79  0  scripts/draft16_merge_progress.py
41  0  scripts/tests/test_draft16_merge_progress.py
1  0  src/core/src/type_system/kind/format.rs
3  0  src/core/src/type_system/kind/mod.rs
149  40  src/engine/src/draft16/aggregate.rs
11  24  src/engine/src/draft16/call.rs
25  12  src/engine/src/draft16/catalog.rs
17  3  src/engine/src/draft16/eval.rs
0  1  src/engine/src/draft16/guards.rs
38  7  src/engine/src/draft16/instruction.rs
7  3  src/engine/src/draft16/mod.rs
33  1  src/engine/src/draft16/module.rs
44  35  src/engine/src/draft16/operands.rs
40  4  src/engine/src/draft16/table.rs
85  16  src/engine/src/draft16/verify.rs
80  0  src/engine/src/resident/general/native_collection_templates.rs
26  17  src/engine/src/source_semantics/document_imports.rs
10  1  src/engine/src/source_semantics/document_lowering.rs
140  62  src/engine/src/source_semantics/frontend.rs
16  7  src/engine/src/source_semantics/integer_boundaries.rs
16  11  src/engine/src/source_semantics/selector_ranges.rs
85  7  src/engine/src/source_semantics/typed_aggregates.rs
33  12  src/engine/src/source_semantics/typed_calls.rs
14  12  src/engine/src/source_semantics/typed_scalar.rs
68  21  src/engine/src/source_semantics/underscore_addressing.rs
249  0  src/engine/tests/canonical_source_semantics.rs
126  53  src/stdlib/tests/sequence_sort.rs
```

#### Resolved source API and exact indices

At `6ab6928b46`, `CanonicalSourceFrontend::compile_resolved_sources`
takes the roots, requested count, linked program, catalog and optimization
settings directly. Seven callers of `compile_checked_calls`, four of
`compile_checked_graph` and eight of `compile_checked_roots` now use
that API. The three public methods and their forwarding calls are gone.
A single-root caller supplies `[(0, entry, document.clone())]` and
requests one result. Multi-root callers keep the same order and count.
This breaks the old Rust API. Verification still rejects a substituted
document or a changed export before graph emission.

The ten catalog-bearing calls to `compile_document_projection_with_grants`
now pass `Some(catalog)`. The implicit `Into<Option<_>>` conversion
is gone. A standalone caller can request the intrinsic scope with `None`.
The architecture check initially expected a bare catalog. At `aa2430c749`
it requires the explicit runtime catalog and a mutation test proves it
rejects `None` at this call.

At `5b7727db18` the checked frontend uses the existing `decode_number`
for positive index literals. The old numeric literal path lost the index
kind before graph construction. The checked occurrence now carries a
nonzero `u64`. The range plan records each endpoint and increment kind.
`Frame::range_values` uses the same canonical counting and visitation
rules for index and numeric rows. The graph uses `emit_resolved_range`.
The verifier rejects mixed or altered input kinds, a false relative
selector and changed output axes. Zero, overflow and fractional indices
fail at compilation.

`CheckedOperation::DirectComparison` replaces `Equality` for unpromoted
operands. The checker and verifier share `direct_comparison`. The first
dense ordering test reached `compare/gt` but activation returned
`UnsupportedLayout`. The ordering factories skipped the existing dense
index kernel. `bind_semantic_comparison` now selects the layout for
every relation. The six individual scalar float binders and the two
vector equality binders are gone. `bind_f64_comparison` retains scalar
certification and broadcast validation. The tests compare adjacent
integers above 2⁵³, exercise the largest index, and check original and
decoded artifacts with optimization off and on.

The isolated trial regained five document state controls since
`be90566d9b`. They cover index ranges with live endpoints, transpose
after a comprehension, broadcast index comparisons, dense assignments
and strict equality across dense and runtime-shaped matrices.
The production engine passed 1,567 tests. The runtime
passed 1,790 with one manual profiler ignored. The standard library and
GPU tests passed all 36 controls.
Six engine profiles and core `no_std` built. Both architecture checks,
82 architecture tests and three meter tests passed. The reference
audit confirmed the 577 completed rows. The two new partial entries
have eight controls with passing logs. The native artifact suite had
60 passes, the same 14 failures and two ignored cases. The names and
outcomes of all 76 tests match the previous run. See
[#1055](https://github.com/mech-lang/mech/issues/1055).

The retirement audit at `5b7727db18` has no symbol hits. It still
reports `typed_aggregates.rs` (1,545 lines), `typed_calls.rs` (2,015)
and `typed_scalar.rs` (2,019). This is 5,579 lines, down 42 from
`be90566d9b`. The separate document route, declaration and call
decisions, nested updates and pattern handling remain open in
[#1034](https://github.com/mech-lang/mech/issues/1034).
The independent tree merge and private index produced identical
trees for the 34 changed paths on the rehearsed #1030 and #1031
layers (`a1dc8680b165` and `8e55dbbf2fed`). The MachSuite merge
tree was clean. The historical parent conflicts remain unchanged.
Hosted CI and review remain pending.

Run the engine commands above and the [runtime, profile and architecture
checks](#reproduction). These additional commands use the new trial log
and exercise the migrated native and standard library consumers.

```sh
python3 scripts/draft16_merge_progress.py "$EXPERIMENT/cut-sets.log" "$EXPERIMENT/cut-index-dense.log"
cargo +nightly-2026-03-03 test --locked --offline -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy --test sequence_sort --test string_generators --test canonical_artifact_f64 --no-fail-fast -- --test-threads=1
cargo +nightly-2026-03-03 test --locked --offline -p mech-core -p mech-engine -p mech-runtime -p mech-stdlib -p mech-syntax -p mech-gpu --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-benchmark-policy --test canonical_hosted_artifact -- --test-threads=1 --nocapture
```

| Revision | Production | Tests | Architecture check |
| --- | ---: | ---: | ---: |
| `6ab6928b46` | +2/−40 | +92/−34 | 0 |
| `aa2430c749` | 0 | +5/−0 | +1/−1 |
| `5b7727db18` | +319/−308 | +83/−6 | 0 |
| Total since `bbaa202a53` | +321/−348 | +180/−40 | +1/−1 |

The counts include inline tests in the test column.
`git diff --numstat bbaa202a53 5b7727db18` produced the following.

```text
7  1  hosts/gpu/tests/canonical_artifact_f64.rs
1  1  scripts/check-program-artifact-contract.py
5  0  scripts/tests/test_check_program_artifact_contract.py
76  44  src/engine/src/draft16/aggregate.rs
1  3  src/engine/src/draft16/backend.rs
4  1  src/engine/src/draft16/call.rs
31  16  src/engine/src/draft16/eval.rs
2  1  src/engine/src/draft16/instruction.rs
8  1  src/engine/src/draft16/mod.rs
1  0  src/engine/src/draft16/module.rs
7  0  src/engine/src/draft16/operands.rs
56  26  src/engine/src/draft16/verify.rs
133  207  src/engine/src/resident/numeric/mod.rs
2  2  src/engine/src/source_semantics/checked_numeric.rs
2  1  src/engine/src/source_semantics/comprehension.rs
10  0  src/engine/src/source_semantics/frontend.rs
1  1  src/engine/src/source_semantics/numeric_boundaries.rs
1  8  src/engine/src/source_semantics/typed_aggregates.rs
1  39  src/engine/src/source_semantics/typed_calls.rs
5  2  src/engine/src/source_semantics/typed_scalar.rs
18  4  src/engine/tests/canonical_call_literal_context.rs
1  1  src/engine/tests/canonical_source_completion.rs
6  3  src/engine/tests/canonical_source_review.rs
79  9  src/engine/tests/canonical_source_semantics.rs
1  1  src/engine/tests/canonical_string_selection.rs
14  2  src/engine/tests/draft16/contracts.rs
8  6  src/engine/tests/draft16/turns.rs
1  1  src/runtime/src/runtime/program/compiler.rs
7  1  src/runtime/tests/draft16_graph.rs
7  1  src/runtime/tests/support/catalog_parity.rs
3  3  src/runtime/tests/support/decision_recovery.rs
1  1  src/runtime/tests/support/draft16_parity.rs
1  1  src/stdlib/tests/sequence_sort.rs
1  1  src/stdlib/tests/string_generators.rs
```

### CI before the provider changes

The [pull request run](https://github.com/mech-lang/mech/actions/runs/52577337185)
checked out `64d4d5d080`, the merge of `decb2d3ffe` into `2c084ec712`.
The available logs show six failing jobs in addition to the static
summary. The Windows checkout reported overlong fixture paths and
the hosted checkout exceeded its two-minute limit
([#1054](https://github.com/mech-lang/mech/issues/1054)). The
Cranelift-only policy flagged references to another compiler in the
benchmark records and the thin-process template
([#1052](https://github.com/mech-lang/mech/issues/1052)) and
the architecture job stopped at formatting
([#1057](https://github.com/mech-lang/mech/issues/1057)).
The public CLI job selected 101 tests for a three-test list. The
same-binary run had 63 passes, ten failures and two ignored tests
([#1055](https://github.com/mech-lang/mech/issues/1055)).
At this observation 34 jobs had passed, mutation shard 2 was cancelled,
one job was skipped and the native plan was still running.
These observations describe the earlier merge candidate.

## Provider assignments and shared observations

At [60661a65ef](https://github.com/mech-lang/mech/commit/60661a65ef4439c79391afe0d8dbd0be656590b9)
an assignment changes the value seen by later reads during the turn. A
send captures its payload and leaves the current observation alone. Both
cost one logical write. This covers S-0686, S-0775, S-0781 and C-0411 in
[#1038](https://github.com/mech-lang/mech/issues/1038), plus C-0585 in
[#1042](https://github.com/mech-lang/mech/issues/1042).

```mech
@panel := sensor://controls/panel{:read(level<m>), :write(level<m>), :write(event<m>)}
@reader := @panel{:read(level<m>)}
@panel/event <- @reader/level
@panel/level = @panel/level + 4<m>
@panel/event <- @reader/level
@panel/level = @reader/level + 1<m>
@reader/level
```

With the test provider starting at 3 m, there is one host read. After
acceptance the provider receives **send 3, assign 7, send 7, assign 8**
in order. The output and final provider value are 8 m. Retaining a
binding from before the assignment preserves its earlier sample.

| Boundary | Observed before the repair | Observed with the repair |
| --- | --- | --- |
| Protocol | At `25e586e193` the send-only control preserved 3 m. The decoded summaries already counted two writes. The mixed program failed during lowering with `unsupported-checked-call` for an unsupported or untyped provider operation. | Calls, conditional arms and top-level writes distinguish assignment from send. Two assignments retain one required permission and two ordered sites. Changing a checked intent fails before emission. Changing the operation in encoded sections fails artifact validation. |
| Visibility | Enabling assignment alone published 3 m after assigning 7 m. Fixing the direct read still gave 6 for the sum of the old and new observations through a read-only alias. | The sum is 10 with the original view or the alias, with and without a typed neighbor. A meter read and centimeter assignment on the same path cannot reinterpret a payload. |
| Sharing | The four-action test initially reached 8 m but sampled twice. Comparing persisted snapshots by address alone then changed the diagnostic for a forged host packet. | All views require admission before sampling. Sharing across names applies to compatible readings in this turn. Held values retain view identity. The forged packet is refused and the original evidence replays. |
| Failure | The assignment could not be emitted at the starting revision. | An input commits 5 m. Two odd integer stores each fail after staging both actions. The output, stored quantity and two deliveries remain unchanged. A revoked assignment grant also blocks the turn. After authorization returns, the next turn publishes 7 m and delivers one more assignment and one more send. |
| Inference | The initial check covered sequential counts only. | The two recursive exports retain the typed read, assignment, send, possible failure and unknown count after interface decoding. Dormant branches require an assignment protocol and a live grant. The tests deny each separately with zero observations or deliveries. |

### Compiler and runtime changes

The checker attaches the protocol, context and path to the statement's
`CheckedValue`. `Scalars::stage_write` and `SemanticBuilder::checked_write`
replace the send-only helpers. The ordinary and specialized callers use
`SemanticBuilder::emit_resource_effect`. The redundant
`emit_bound_resource_write` wrapper and caller-selected operation strings
are gone. Ordinary planning passes the same retained context records into
emission, including for each root of an ordered document. Both paths
use `current_observation` to select the last applicable assignment in
graph order. The coordinator still checks all requirements before capture,
at acceptance and on deferred delivery.

The artifact format is unchanged. The new conditional assignment uses
`resource/assign-if` with a separate Boolean input. A consumer that only
supports conditional sends cannot execute that site. Decoding checks the
operation against the requirement and arity. The activated plan keeps
the original payloads, predicates and ordinals. No provider operation
executes on the numeric device.

`git diff --numstat 25e586e193 60661a65ef` gives **+596 / −232** in
production and **+659 / −1** in tests, including the 27-line verifier
test in the engine source. Three surviving `typed_*.rs` files gained 120
lines and lost 54. They total 4,080 lines compared with 4,754 across
seven files at `7e6bf7f6fa`. The retirement audit found 14 references to
review. Document routing, separate call environments, some aggregate
conversion decisions and the send-only host adapter still need work.
The new evidence covers deferred provider assignment. [Removing an item from a queue](#consuming-provider-inputs-in-a-resident-turn)
was still open at this checkpoint (C-0586).

### Reproducing the provider checks

```sh
cargo test --locked -p mech-runtime --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --lib --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=3
MECH_REQUIRE_GPU=1 cargo test --locked -p mech-gpu -p mech-stdlib --no-default-features \
  --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu \
  --test draft16_conformance -- callback_contracts_survive_all_loaders --nocapture --test-threads=1
```

The focused callback test passed on the interpreter, resident CPU,
native JIT and Apple M3 Metal. Each configuration loaded source, a compiled
artifact and decoded bytecode in fresh runtimes with optimizations off and
on. The four-action program asserted two binary64 additions per run,
two host lanes on the interpreter and two dispatched lanes on each other
executor. The surrounding provider, guard and publication logic ran on
the resident host. The other backend test binaries were filtered out.

The locked offline run passed 903 runtime unit tests, 188 graph tests
and 69 source acceptance tests. One manual phase profiler was ignored.
The core suite passed 484 tests. Compiler-only passed 418 unit, 93
canonical semantics and 29 memory tests. Full engine passed 1,023 unit,
177 canonical semantics, 22 structures, 37 artifact contract and five
EKF closure tests. Core no-std and engine artifact-only, source and
compiler profile checks passed.

The additional `canonical_document_state` suite reported 101 passes
and 20 failures at this checkpoint. The same command at `25e586e193`
gave the same failing names and first diagnostics. The PR base
`2c084ec712` stopped before tests on the unused `MatrixEqual` and
`line_shape` declarations. A separate diagnostic build capped
`mech-engine` lints at warnings on both comparison revisions. It gave
18 failures on the base and the same 20 on the previous head. Five names
overlapped, four with matching first diagnostics. The known geometry
mismatch now names the two shapes. These diagnostic builds do not count
as passing checks.

```sh
cargo test --locked -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full \
  --test canonical_document_state -- --test-threads=3
```

## Counted calls and recursive observations

On 29 December the starting branch was `951316cc3b`. The parent remained
`2c084ec712`. The tests below create a fresh runtime from source, a compiled
artifact and encoded then decoded bytecode. Each route runs with graph
optimizations disabled and enabled. Static errors stop at compilation.
Interface checks use only the exported declarations.

| Case | First observation | Production evidence |
| --- | --- | --- |
| Repeated writes, guard prefixes and widening | At `951316cc3b` both sends collapsed to a single `:write(line)` in the diagnostic. Widening blamed the initial implementation. | `c03b16356c` reports the two source positions, inner call before outer call and the failed guard before the fallback. The widened slot is named and its cost remains unknown. |
| Recursion | Mutual recursion already exported zero or unknown correctly. Execution refused to store a context in a recursive frame. | `88e189a88a` carries data and observed values through the existing frame. A quiet call returns `done` without a write grant. Refusing a louder replacement leaves the old target installed. A recursive reader adds 1 m per level and returns 225, 450 and 325 cm, directly and through a callback. Deleting a read or substituting the context fails verification at the call. |
| Counted application | At `88e189a88a` the ordinary `10.0 \|0> next` worked. Adding an unused meter declaration caused `unsupported scalar expression or recursive call`. A bracketed count failed at `ApplicationStage`. | `e8858fe0af` gives 10 for zero steps, 13 for three and 12 for a bracketed count of two in each document. A three-step whole-row shift returns [13, 26] m. Counts [1, 3, 2] return [1100, 2300, 3200] cm. |
| Scaled loop result | While connecting the two paths, both a scalar and a row failed at activation with `rescale-f64` and `UnsupportedLayout`. The producer owned a snapshot, the receiving slot used dense storage. | The checked scale factory validates the logical ports and uses the existing lane walker for snapshot matrices. A scalar 13 m stores as 1300 cm. The dense fast path and rounding routine are unchanged. |
| Live and selected calls | A mutable callback initially hit `unsupported-iteration-body` because iteration forbids capturing mutable state directly. | The current selector is read once before entering the block. Counts derived from `n * 2u64` publish 10, 12 and 14 m with an exported zero-write bound. A fractional count and an overflow in the second lane each abort twice. After the overflow, replacing the callback publishes [2, 32] from the original [1, 2]. |
| Closed choice | Additional control for C-0551 | A match between `echo` and `log` decodes with a bound of one and the full path requirement. The first call returns `silent` and the second sends `hello`. A quiet slot and a comprehension both reject the choice. |

### Compiler ownership

| Commit | Production +/− | Tests +/− | Owner and removal |
| --- | ---: | ---: | --- |
| `c03b16356c` | 176/43 | 151/4 | `Flow` records the ordered path contributing the bound. Dropped reconstruction from the deduplicated grant list. |
| `88e189a88a` | 219/101 | 145/0 | `CheckedCall` identifies the actual observation arguments. `invoke_body` handles direct and selected calls. Removed the selector’s separate inliner and provider lookup inside the callee. |
| `e8858fe0af` | 378/133 | 242/0 | `application_count` reads the parser's count and `SemanticBuilder::counted_application` owns the carrier, captures and block. Removed string decoding in `Frame::iterate` and the call that dropped the checked occurrence. `invoke` now accepts ordinary arguments or the iteration carrier. |

The compiler keeps the specialized unary call and its count, seed and
conversions until graph emission. The verifier rejects missing count evidence
and incomplete argument lists. The existing iteration instruction, artifact
format, coordinator and budget limits remain in force. No wire migration is
required. The compiler still has separate document routing, scalar and
aggregate expression traversal, and signature resolution for ordinary
document functions. The retirement audit still identifies
`needs_type_environment` and `lower_linked_types`. The seven original
`typed_*.rs` paths changed by +2091/−2831 lines since `7e6bf7f6fa`.
Three files remain.

**Still open in [#1042](https://github.com/mech-lang/mech/issues/1042).**
A pure counted application proves zero writes at an unknown trip count.
The canonical resident iteration body requires purity. It cannot establish
the acceptance case for three calls to a one-write provider. Counting three
separate statements would test sequencing. The ledger leaves C-0583.2 and
the parent group open. Recursive provider mutations also need an execution
frame supporting ordered effects. A recursive group with reachable writes
already fails a finite admission check.



### Live integer quantity stores

For C-0364, the previous four forms already distinguished 6 m divided
by two from a nonintegral result. Two more tests check *when* the
operation runs. Both use the public resident loader.

| Commit | Program and observation | Evidence |
| --- | --- | --- |
| `0310619305` (+61 test lines) | `d[pick(@out)] /= operand(0u32)` | The selector stages one line and returns index 2. Dividing 6 m by zero or four and multiplying 2,000,000,000 m by three each fail twice. The row and its projection stay unchanged, one line is staged, and nothing is delivered. Replacing the operand with two commits 3 or 4,000,000,000 and delivers `index` then `after` once each. |
| `c609404f53` (+67 test lines) | The measurement clock updates `seen`. Only the request clock runs `d /= 2`. | A complete initial packet changes 10 m to 5 m. A sample of 1.25 m commits independently. Two failed requests preserve both values. The next sample commits 2.5 m with `d` still at 5 m. |

A cold start with only the first field failed at input installation.
That fixture requires a packet to establish both observations before
either can be held. The test now explicitly seeds both clocks. The
initial refusal supplied no evidence about the division. No production
change was necessary for these two cases.

### Reproduction and limits

```sh
cargo check --locked --offline -p mech-core --no-default-features --features no_std
cargo test --locked --offline -p mech-core --features full --lib
cargo test --locked --offline -p mech-engine --no-default-features --features full_compiler --lib --test memory_runtime --test canonical_source_semantics
cargo test --locked --offline -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure
for fs in resident-artifact source full_compiler; do cargo check --locked --offline -p mech-engine --no-default-features --features "$fs";done
cargo test --locked --offline -p mech-runtime --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --lib --test source_acceptance --test draft16_graph --no-fail-fast -- --test-threads=3
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_iteration --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 --skip gpu_source_and_bytecode
CARGO_BUILD_JOBS=2 MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_iteration --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 callback_contracts_survive_all_loaders
python3 -B scripts/draft16_progress.py --audit-references --check
python3 -B -m unittest scripts.tests.test_draft16_progress
```

For a cold Cargo cache, fetch the locked dependencies first. These runs
used an Apple M3. With the `e8858fe0af` changes, core passed 484 tests, the compiler-only
engine passed 539 and the full engine passed 1,226. The core no-std
check and all three individual engine feature checks passed. The later
two commits extend the test inputs only.

At `c609404f53` the runtime passed 903 library, 177 graph and 69 source
acceptance tests. The manual admission profiler was ignored. All ten
progress-script tests passed. The reference audit found 398 credited rows
from 47 revisions, 163 Rust test function names and two documented CLI
controls. This checks links to evidence. It does not rerun those revisions.

The filtered `callback_contracts_survive_all_loaders` run passed on
`c609404f53`, including both new store tests. All four configurations ran
on source, artifact and decoded input with optimizations disabled and
enabled. The division control reported six observations per executor.
The interpreter used one host lane each time. Resident CPU and native
JIT each dispatched one lane without a readback. Apple M3 Metal dispatched
one lane and read it back once. These are the counts for that operation.
The resident coordinator handles iteration, provider access, rollback
and dispatch of committed sends. The checked scale conversion runs on
the CPU. The callback run provides no standalone AOT qualification.

The broader backend run with the `0310619305` tests passed 6 canonical binary64
tests, 12 iteration tests, 162 Draft 16 tests and 3 native lowering
tests. It skipped the linked iteration executable, four 4,096-frame
traces, the release trace replay and the timing probe. It filtered the
expensive `gpu_source_and_bytecode` physics run. That test passed on
the earlier `31f855becc` code on hardware. It has no new result here.
The later callback-only command selects one shared test. Its coverage
overlaps the broader run.

The ledger moves from 221 to **225 of 283** required groups (79.5%).
C-0364, C-0551, C-0584 and C-0591 gained credit. S-0664 and C-0583
now have partial evidence. The 21 partial and 37 unverified groups
remain open. Each group carries the same weight regardless of how many
programs or loading routes it takes to verify.

## Callback replacement and scoped size witnesses

At `31f855becc`, eight more groups have evidence. Two changes illustrate
the effect for a caller.

* A running program with a one-write callback can switch to a compatible
  registered logger. Trying a two-write implementation leaves that logger
  installed. On the next turn it delivers exactly one line.
* A callback that takes a row of width `n` can get that width from a type
  alias or a later parameter. Reading the second element of `[4 6 8]` gives
  6. Supplying `[4 6]` to the three-column callback fails at the call.

The [ledger](draft16-platform.csv) records C-0514, C-0527, C-0531, C-0542,
C-0552, C-0553, C-0589 and S-0650. C-0516 and C-0533 supply setup for
two of these groups. They contribute no extra points. The nine remaining
groups for [#1042](https://github.com/mech-lang/mech/issues/1042) include
callback joins, complete ordered summaries and recovery for destructive reads.

### Reproduction and compiler changes

| Probe | Starting observation | Verified outcome |
| --- | --- | --- |
| Replace a linked function with a host implementation | At `a526641d58`, selecting `foreign/log` reported `SemanticUnsupported: no compatible linked replacement foreign/log for slot`. The resident factory had no checked registration. | A decoded contract, slot, ordered sends and trusted factory register together. A bare factory remains ineligible. Source and host alternatives share the selector. |
| Store a callback's string result | The first host result assignment failed during graph construction with `unsupported cell selection`. | A retained string and cells of string tables and matrices use the same receiver as declarations. Tests check the initial value and both updates. |
| Compile the relay client with hidden bodies | The original relay declarations passed the interface check. The new test removes the forwarded summary, path and payload separately. | All three incomplete interfaces fail at decode. With full evidence, the send belongs to input 2. Direct and forwarded calls each return `hello` and deliver one line. Read-only and numeric-only views fail at the call. |
| Resolve `n` in short and long forms of a callback alias | At `ba4b716b54`, both failed during checking with `missing or wrong-role size 'n'`. | Enclosing input evidence survives specialization. A nested binder stays local. A missing decoded width still fails. The consuming forms transfer an encoder at position 8, and a read through the previous owner fails. |
| Resolve a constant in a function | Additional positive and negative controls | Named, inline, nested and imported calls use the constant in the defining scope and return 6 m. Implicit captures of mutable values, samples, contexts and owners fail before activation. |

| Revision | Production +/− | Tests and fixtures +/− | Decision owner and retired path |
| --- | ---: | ---: | --- |
| `015b5369c4` | 13/51 | 25/0 | `Scalars::value` receives the checked destination. Removed separate cell and whole-store kind lists. |
| `8e46f7ed24` | 408/63 | 454/2 | `Callable` validates source and registered alternatives. Replaced source-only lookup at selection. Both use the resident operation builder and the same graph send emission. |
| `ba4b716b54` | 0/0 | 169/30 | The private control and production tests share a client fixture. Removed a duplicate declaration block. |
| `31f855becc` | 190/94 | 280/3 | `Kinds::callable` resolves retained declarations and both function-kind spellings. Removed the engine's input loop and premature callback validation. Alias decoding and signature checking share size scope validation. |

The combined change from `a526641d58` is +611/−208 production lines and
+925/−32 test and fixture lines. The `typed_*.rs` files changed by
+1,888/−2,820 since `7e6bf7f6fa`. The runtime still discovers a linked type
environment. The general document path still resolves its own function
contracts. Checked calls still have specialized selector and context
emission. Those are open compiler consolidation tasks.

### Host contract and wire compatibility

The [host tests](../../../src/runtime/tests/support/host_callbacks.rs)
register deterministic resident kernels for concrete copyable booleans,
strings, unrefined numeric kinds and fixed matrices of those values.
A kernel receives the value arguments. The graph owns the provider handles
and stages declared deferred sends in order. The host is responsible for
ensuring the kernel has no side effects and obeys its return contract.
Registration does not grant authority. A fixed send list cannot make an
open function satisfy a finite public limit.

The artifact and interface layouts are unchanged. A new host operation
identity covers the slot, declared origin, typed signature, summary and
ordered payload sources. The kernel implementation itself stays in the host
catalog. A decoded graph needs matching registration before provider access.
Prior source-only selector identities remain unchanged. Unknown recovery,
missing counts, changed bindings, conflicting transfer modes and incompatible
payloads fail before invocation. General host reads, variable send counts,
provider assignments and ownership transfers through selected callbacks
remain open.

The tests check all nine combinations of silent, one-write and two-write
implementations in zero, one and open slots. For a selected host callback
that doubles `1e308` meters, two turns failed with the original value intact.
Neither staged nor delivered the argument message. Halving the input, then
doubling it, succeeded and delivered two messages in all.

### Verification at 31f855becc

The [callback test](../../../hosts/gpu/tests/draft16_conformance.rs)
loads source, compiled artifacts and decoded bytecode in fresh runtimes,
with optimizations off and on. Doubling a live duration from one to two
seconds changes 12 m/s to 6 m/s. Every loader recorded one division.

| Executor | Host arithmetic lanes | Dispatched lanes | Device readbacks |
| --- | ---: | ---: | ---: |
| Interpreter | 1 | 0 | 0 |
| Resident CPU | 0 | 1 | 0 |
| Native JIT | 0 | 1 | 0 |
| Apple M3 Metal | 0 | 1 | 1 |

These counters cover the eligible division. The registered Rust callback,
contract validation and message delivery run on the host. The checks give
no standalone AOT or device-resident callback evidence.

Core passed 484 tests. The compiler-only engine run passed 415 library,
93 source and 29 memory tests. The full engine run passed 1,020 library,
177 source, 22 structure and five EKF closure tests. The runtime passed
903 library, 163 graph and 69 source acceptance tests. One manual profiler
was ignored. Core `no_std` and individual engine configurations for
`resident-artifact`, `source` and `full_compiler` passed separate checks.

```sh
cargo test --locked -p mech-runtime --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --lib --test source_acceptance --test draft16_graph -- --test-threads=3
MECH_REQUIRE_GPU=1 cargo test --locked -p mech-gpu -p mech-stdlib --no-default-features \
  --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu \
  --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance \
  -- callback_contracts_survive_all_loaders --nocapture --test-threads=1
python3 scripts/draft16_progress.py --since a526641d58 --audit-references --check
```

## Numeric diagnostics and checked compute turns

At `ed7df7a737`, 7 of 32 native particle tests passed. The default projection
could lose a host-supplied input, and checked arithmetic could change the
shape of a particle output. The [browser particle run](https://github.com/mech-lang/mech/actions/runs/52454894863/job/162274061704)
reported `[1,2,16384]` where the renderer needed `[2,16384]`. The
[EKF run](https://github.com/mech-lang/mech/actions/runs/52454894863/job/162274061748)
failed to compile a WGSL literal. Chrome rejected the decimal spelling of
the largest finite binary32 value.

The same locked test build on `2c084ec712` stopped before execution.
`MatrixEqual` and `line_shape` were unused under the engine's warning
policy. A separate diagnostic run capped engine lints at warnings on that
checkout. All 32 base tests ran successfully with that override. The
branch results below use the repository's normal lint settings.

| Commit | Added | Removed | Shared implementation | Remaining scope |
| --- | ---: | ---: | --- | --- |
| `31874d72e5` | 36 | 15 | Both WGSL emitters use the selected binary32 bits, including signed zero and finite extremes | Shader acceptance alone cannot establish device arithmetic |
| `3e6316659d` | 64 | 11 | Direct host inputs and aliases use the same projection for initial values. Live reads keep their own edges | A requested input still needs a value and a live use |
| `8409404da5` | 151 | 35 | Port validation checks all lanes before layout changes, broadcast or sampling, including binary64 to binary32 narrowing | Transport data can still contain invalid samples before admission |
| `d4eacac1c3` | 738 | 545 | Elementwise lowering keeps finite checks and the original axes. One-shot native execution reuses resident dispatch and fault handling | The GPU plan refuses more than 255 checked operations. The session reads an eight-byte integrity record per attempted turn |
| `a1fd4eaab1` | 44 | 0 | Tests for S-0336 and C-0283 passed before changes to numeric diagnostics | These establish specific interval and scale rules |
| `c7746533d1` | 180 | 47 | Both source routes use the core refusal and the operand occurrence for C-0473. Constant checking no longer drops the structured error when a visit does not own the operation record | Ordinary documents and linked modules still have separate operand traversal |

### What a verified group establishes

* **S-0336.** Two inputs in `1..=10` holding 8 and 3 publish 11. The
  decoded semantic identity matches `2..=20` and differs from a singleton
  at 11. A receiver restricted to `1..=10` fails during compilation.
  A wider receiver cannot rescue `255u8 + 1u8`.
* **C-0283.** A half meter has exact scale 1/2. A unit of twice a square
  meter has scale 2. Its square root would require an irrational length
  scale. Both `(1/2)` and `0.5` fail the unit expression's integer power
  rule during compilation. The same tests cover the foot scale under
  exponentiation and division, whole-number stores, zero, negative and
  cyclic declarations.
* **C-0473.** The original error for `wide + y` only reported the lack
  of a lossless promotion. It now explains why some `u64` values lose
  precision in `f64` and names `wide` as the operand to convert explicitly.
  The tests change the name, order, representations and scalar or row
  shape, with and without an unrelated unit declaration.

The positive numeric cases run with fresh resident CPU sessions for
source, compiled artifacts and decoded bytes, with optimizations disabled
and enabled. The negative cases require a specific compiler diagnostic
before an artifact exists. These three groups do not qualify every backend.

### Checked compute execution

`canonical_host_input_can_be_live_without_an_alias` initially failed with
`source-semantics/unknown-published-binding`. With a supplied 40 and a live
input of 50, `port + 2f32` now produces 52 from both compiled and decoded
artifacts. The chained default is 42. Missing and unused ports fail.
Two port tests initially admitted nonfinite values. They now reject bad
samples including an unselected lane and a finite value too large for the
receiving representation.

`checked_elementwise_dispatch_rejects_hidden_overflow_and_recovers` uses
compiled and decoded artifacts on CPU and native WebGPU. A successful
turn publishes state `[2,2]` and inverses `[0.5,0.125]`. Squaring the
maximum binary32 input fails before a reciprocal can hide the overflow.
A zero on another lane also triggers a later division check. Both
executors report the earlier operation and preserve all published
outputs. A two-turn request with the divisor derived from `2^-63` then
commits one turn, rejects the next and recovers with state `[4,4]` and
inverses `[4,1]` on a valid retry.

At `d4eacac1c3`, 19 compute tests and 106 GPU host tests passed (63 library,
10 publication, 33 particle). The native adapter reported Apple M3 Metal.
The browser used the software adapter. The lifecycle, dynamic and static
compute, served document and 16,384-particle checks passed. Three particle
completions read 24 integrity bytes and zero output bytes. Browser EKF
comparisons passed on one and 1,000 CPU filters and 1,000 WebGPU filters,
each with and without the continuity edit. These browser checks are
separate from synchronous hardware replay of the 4,096-frame trace.

The artifact format is unchanged. The physical plan reuses the two-word
fault binding. In the native profile, adapter selection and planning are
in `setup`, while device creation is now included in `pipeline_and_upload`.
Compare total times across this change.

### Reproducing these checks

At `c7746533d1`, all four focused numeric tests below passed. Core passed
483 tests and its `no_std` check. The compiler-only engine profile passed
415 library, 93 canonical semantics and 29 memory tests. The full
artifact profile passed 1,020 library, 177 canonical semantics, 22
structures and five EKF closure tests. During the diagnostic change the
runtime profile passed 903 library, 155 graph and 69 acceptance tests.
One manual phase profiler was ignored. The ten progress-counter tests
also passed. These counts describe individual suites. The ledger counts
each requirement just once.

Use the locked compiler and runtime commands in [Reproduction](#reproduction).
The source-only build caught a field that the reduced compiler never read.
It now retains operand syntax only when semantic diagnostics are enabled.

```sh
cargo check --locked -p mech-engine --no-default-features --features source
cargo test --locked -p mech-compute --lib
cargo test --locked -p mech-runtime --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --test draft16_graph -- operand_intervals_and_receiving_intervals_remain_distinct \
  unit_declarations_are_lexical_before_scale_resolution exact_and_rounded_quantity_receivers \
  precision_diagnostic_identifies_the_operand_that_would_round
MECH_REQUIRE_GPU=1 cargo test --locked -p mech-gpu --no-default-features \
  --features native --lib --test particle_source --test canonical_publication \
  --no-fail-fast -- --test-threads=1
python3 scripts/build-wasm.py --profile browser-compute-canary --locked
cargo build --locked --bin mech --features compute_backends_native
export MECH_BIN="${CARGO_TARGET_DIR:-target}/debug/mech"
node scripts/test-browser-compute-lifecycle.mjs
python3 scripts/smoke-canonical-compute-browser.py --software-adapter
python3 scripts/smoke-canonical-compute-browser.py --static-bundle --software-adapter \
  --mech-bin "$MECH_BIN" --wasm-pkg src/wasm/pkg
python3 scripts/smoke-canonical-document-bundle-browser.py --served-compute
python3 scripts/smoke-gpu-particles-browser.py --backend gpu --particle-count 16384 --software-adapter
```

For the six EKF runs use `bash scripts/smoke-served-resident-ekf-browser.sh`
with `MECH_EKF_COMPUTE_BACKEND=cpu-scalar` at `MECH_EKF_FILTER_COUNT=1`
and `1000`, and `MECH_EKF_COMPUTE_BACKEND=wgpu` at `1000`. For each
combination use the default edit and `MECH_EKF_CONTINUITY_EDIT=false`.
Disable `MECH_EKF_TERMINAL_SUBMIT_PROBE` on the unedited WebGPU run.
Set `MECH_EKF_RESULT_FILE` in one directory to `ekf-cpu-single.json`,
`ekf-cpu.json` or `ekf-wgpu.json`, inserting `-no-edit` before `.json`
on the unedited runs. Run `python3 scripts/check-ekf-browser-results.py`
with that directory as its argument.

## Restart after a lost reply

The two groups verified on 29 December are S-0875 (the recovery sequence)
and C-0562 (delivery uncertainty). A program sends `first` and `last`
around an isolated reservation and a checked division. If the receiver
applied `first` but the host died before receiving its reply, a fresh
runtime must recover the committed encoder, hold `last` and avoid blindly
sending `first` again. These requirements together earn one point for
C-0562, including the cases without provider deduplication.

### Starting observation and changes

At `fc2d238b8f` a child process exited after applying the first send.
Loading the same bytecode with `Retained` in a fresh runtime exposed the
initializer, 1 m (binary64 `0x3ff0000000000000`). The accepted state was
1.5 m (`0x3ff8000000000000`). The artifact describes the executable graph.
The running instance had held the only copy of its delivery history.
`Retained` still has that in-process lifetime. For restart a host can
now choose `SynchronousDurable`.

| Revision | Responsibility | Production lines | Test lines |
| --- | --- | ---: | ---: |
| `ee1dba7ba7` | Share the external publication check between candidate capture and publication. Stage callback selection in the inactive lane and undo on failure. | +244 / −9 | 0 |
| `d864974901` | Persist decisions in the existing external coordinator. Live preparation and restoration share provider intent, effect materialization, payload accounting and resolution. | +1,147 / −105 | +1 / −1 |
| `97e9c9983f` | Enable the GPU host test feature and exercise real process exits, bootstrap and clock restoration. | +1 / 0 | +652 / −44 |
| `83b84991c9` | Serialize independently mutable grants with acceptance. Exercise the competing writer, a busy policy and a denied delivery after reopening. | +111 / −23 | +204 / −8 |
| `e93c71c4d4` | Enable recovery for the runtime CI owner. | CI +1 / −1 | 0 |

The net comparison `git diff --numstat fc2d238b8f 83b84991c9` has
+1,503 / −137 production and +849 / −45 test lines. Test totals include
`ledger/tests.rs`. The per-commit counts include lines edited again in
a later commit. The runtime loader no longer takes a mutable instance
through `selection_instance`. The coordinator owns selection, and
`PreparedCallbackSelection` restores the old lane on a failed save.
The local operation match in `request_write_intent` now delegates to
`provider::write_intent`. The inlined effect construction in
`materialize_effects_in` now shares `materialize_effect` with restoration.
Both paths use `MaterializedEffect::outbox_intent`. Normal recovery and
cleanup after process loss both use `resolve_participant`.

There is no change to the graph, source rules or bytecode format. The
journal stores state for one exact program revision. It cannot supply
missing type checks or replace the program. The retirement audit at
`83b84991c9` still returns 1 with three files and 14 matches. The ordinary
and checked document paths, including the outstanding call, aggregate
and scalar decisions, remain under review.

### Recovery and authority

Enable `mech-runtime/resident-recovery` on a Unix host. Provide a trusted
private path whose parent already exists and an explicit maximum image
size. Call `create_resident_journal(path, limit)` on a fresh runtime, then
use an ordinary external graph loader with `SynchronousDurable`. To recover,
configure the providers and grants, call `resume_resident_journal(path,
limit)` and load the same revision. The test uses a bytecode-only runtime
for both reopens. Opening a second writer, loading a different revision,
an inadequate size limit, a missing decision or a damaged image fails
closed. A stale temporary file never substitutes for the decision.

1. Before provider preparation, the coordinator syncs the prior state
   and the cancellation identities. An interrupted attempt can leave
   an identity for which preparation never began. A durable participant
   must handle this cancellation idempotently and refuse a commit without
   preparation.
2. Before acceptance, the runtime validates current grants and the
   prepared turn. Atomic replacement of the synced decision file
   records the successor, participant commits, receipts and ordered
   intents. The directory is synced before external work. If that sync
   fails the coordinator stops until reopened. A participant failure
   leaves the decision pending.
3. Before calling a delivery provider the runtime records possible
   delivery. An unresolved front blocks later sends and new turns.
   A retry needs fresh authority. Confirmed delivery releases the next
   action. Confirmed non-delivery permits a policy-eligible retry. An
   unknown result permits retry only with deduplication under the original
   action ID and payload key.
4. A cleanup-only host can call `finish_resident_journal_decisions` with
   the same artifact and journal after revocation. It can complete only
   recorded decisions. It cannot choose the action, change the outcome,
   publish a replacement or send a message.

A grant that changes on another thread must provide the same
`resident_publication_lock` for every alias. Its writer takes the exclusive
side to update policy. Admission coalesces shared locks. The coordinator
holds the read side from final validation through publication and releases
it before abort, provider commit and delivery. Built-in policies changed
through the exclusive runtime API need no additional lock. An independent
authority supplied directly to the coordinator has the corresponding
`publication_locks` contract. The guarantee depends on host cooperation.

The file has a version marker and an integrity checksum to catch accidental
corruption. The host must protect confidentiality, prevent replacement
or rollback of the journal, and supply filesystem locking, atomic rename
and sync. Each save writes a bounded full image. This design has no
latency guarantee. The tests interrupt processes on the local filesystem.
Power loss, distributed failover and a malicious storage owner are outside
this evidence. The journal rejects suspended continuations. Independent
clients redeeming a shared right and evidence after suspension remain
open in [#1040](https://github.com/mech-lang/mech/issues/1040).

### Observations

| Interruption or control | Result |
| --- | --- |
| Before creating a reservation, after preparation, or during cancellation | Position 7, 10 m and progress 1 m survive. Cancellation may be repeated, including without the revoked caller. No sends. A new turn commits one successor. |
| During provider commit | Position 8, 5 m and progress 1.5 m survive. The original decision completes before either send. |
| Just before applying the first send or just after application | The pending ID, key and uncertainty survive. Revocation prevents even a status query. Without evidence or deduplication both sends wait. After resolution the provider has applied first and last once in order. |
| Second restart | Restored selection and receipt sequence. No repeated turn or extra delivery. A subsequent tick executes one new addition. |
| Clock and scene | Two observations and one 67.5° frame before restart. No new observation or send on reopen. The next turn yields 73.5° and advances both sequences. |
| Interrupted first activation | An early implementation returned an uninitialized session after cancellation. Recovery now finishes cancellation before a new initial turn. A committed initial turn with a lost reply resumes without running again. |
| Failed replacement | An early implementation blocked the next turn after a failed file write. With the pending path unavailable, the final implementation preserves both the old file and the old target. The next tick stores 5 m. |
| Grant race | At `97e9c9983f` a competing writer could change a grant between checks, rejecting the turn during publication. The same attempt is now blocked inside the decision. Revocation succeeds at participant commit and stops both deliveries. A denied attempt reopens with zero attempts and no uncertainty. |
| Busy policy before the decision | The reservation is canceled, the prior owner survives and retry succeeds. |
| Session-only participant or image over budget | The first fails admission. A 20,000-byte payload with a 16 KiB journal exceeds the limit before publication. The participant cancels once and the old owner reopens. |

The failure-injecting provider records its own side effect separately.
The child exits with code 76 inside the provider, so Rust cleanup cannot
run. The parent reconstructs provider evidence from that record. Only
the production journal restores the graph state, counters and outbox.
Every process test starts from source, a compiled artifact or decoded
bytecode with optimization off and on. The backend suite exercised 144 child exits across four executors, two
settings, three routes and six interruption points.

The four-executor command passed 24 tests on Apple M3. For each executor
and **each** optimization setting the shared turn cases logged 60 floating
additions and the restart cases logged 18 more after recovery. There were
78 host lanes for the interpreter, 78 dispatches each for resident CPU
and JIT, and 78 Metal dispatches with 78 readbacks. These counts cover
the instrumented additions. Exact stores, grants, file operations and
provider callbacks stayed on the host. The clock and the journal admission
controls run on resident CPU. No standalone or browser execution is
claimed for these cases.


### Reproducing the restart checks

The engine runs passed 1,224 tests in the full build and 537 in the
compiler-only build. The runtime passed 1,184 with journal support and
1,176 without it. The runtime CI owner command passed 1,132 of the same
tests, omitting the 52 constant-binding tests. Each runtime run skipped
one manual profiler. Four reduced runtime profiles built successfully.
The backend filter selected 24 cases and excluded 128. These runs overlap.
The ledger reference audit passed and all ten progress tests passed.
Both external contract tests passed, including the two compile-fail
checks on publication authority. The runtime and planner policy checks
passed along with their 222 tests.

The [hosted run at the start of this change](https://github.com/mech-lang/mech/actions/runs/52449516196)
recorded 31 successes, 12 failures including dependent checks and two
skips. The [particle renderer](https://github.com/mech-lang/mech/actions/runs/52449516196/job/162257182887)
received an extra axis and the [served EKF](https://github.com/mech-lang/mech/actions/runs/52449516196/job/162257182955)
reported a value outside binary32 range at startup. The browser runs need
separate reproduction and comparison with the base under [#1044](https://github.com/mech-lang/mech/issues/1044).

Run on Unix with the locked dependencies already available. The hardware
run used Apple M3 Metal. The CI owner script selects its own feature set.

```sh
export CARGO_TARGET_DIR="$PWD/target/graph-tests" CARGO_BUILD_JOBS=4 CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo test --locked --offline -p mech-runtime --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-default-features --features resident-recovery,full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests
cargo test --locked --offline -p mech-runtime --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-gpu/resident-recovery,mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 decision_recovery
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --no-fail-fast
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --no-default-features --features full_compiler --lib --test memory_runtime --test canonical_source_semantics --no-fail-fast
cargo check --locked --offline -p mech-runtime --no-default-features --features resident-recovery --target-dir target/graph-tests
for feat in resident-external canonical-native-resources resident-routing; do echo "Checking $feat"; cargo check --locked --offline --target-dir target/graph-tests -p mech-runtime --no-default-features --features "$feat" || exit 1;done
python3 -B scripts/run-owner-tests.py --owners mech-runtime
CARGO_BUILD_JOBS=2 cargo test --locked --offline --target-dir target/graph-tests -p mech-runtime --test resident_external_contract --test resident_external_sealed_api --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,resident_external_test_support --no-fail-fast
python3 -B scripts/draft16_progress.py --audit-references --check && python3 -B -m unittest scripts.tests.test_draft16_progress
python3 -B scripts/check-memory-runtime.py
python3 -B scripts/check-memory-planner.py
python3 -B -m unittest scripts.tests.test_check_memory_runtime scripts.tests.test_check_memory_planner
```

## Recovering a turn with a participant and two sends

Five more §11.9.1 groups have production evidence at `dbd875723d`. The
[combined tests](../../../src/runtime/tests/support/decision_recovery.rs)
use the live coordinator and a provider that loses replies or interrupts a
decision. The program transfers a private encoder to `push`, forwards a
message through an imported `log`, stages a reservation, halves a live
whole-meter distance and forwards a second message. A live binary64
addition makes each attempted tick visible to the numeric executor.

| Probe | Before | Observed after the change |
| --- | --- | --- |
| C-0555 and C-0559 · odd count | At `a102cf0bee`, the odd-store control already aborted and preserved state. There was no measure of released captures. | The first step takes encoder position 7 to 8 and distance 10 m to 5 m. Each of two failures at 5/2 releases both captured payloads and leaves position 8, distance 5 m and progress 1.5 m unchanged. The provider trace stays unchanged. An even retry commits position 9, distance 3 m and progress 2 m. |
| C-0560 · revoke in prepare | At `a102cf0bee`, the step succeeded. | The final grant check aborts and drops three staged buffers. The reservation is cancelled once, even when the cancellation reply and then a recovery attempt fail. The previous encoder remains available. |
| C-0561 · revoke in commit | At `a102cf0bee`, both sends could proceed. An interrupted commit left the coordinator poisoned. | The successor remains committed. The undelivered action records authorization denial with zero attempts. Recovery finishes only pending participant decisions. Dispatch waits for a fresh grant. The next push advances from 8 to 9. |
| C-0562 · lose the first acknowledgment | At `467881547f`, the once-only path delivered both messages. Retrying under the at-least-once policy applied first, first, last. | Unknown delivery holds the queue and prevents another turn. Confirmation releases the second action. Confirmed non-delivery permits a fresh authorized retry when the delivery policy permits retries. A deduplicating provider sees the same ID and key twice and applies the message once. The [later restart tests](#restart-after-a-lost-reply) also recover the original IDs. |
| C-0563 · missing protocol | Previously there was no way to require idempotent resolution of a preparation. | A host claiming isolated prepare/commit semantics without a resolution handle fails during binding, before a read, stage or delivery. Provider contract queries are effect-free. |
| Initial publication | At `4b92007a5b`, losing a reply during initial publication discarded the outbox. An interrupted initial commit showed zero accepted turns. | Startup still reports the failure. The runtime retains the coordinator for recovery and counts the published turn once. Pending cleanup blocks unloading until recovery and evidence drain. |

The startup fixture imports the same relay as the tick program. A first
attempt using only CLI imports failed earlier because the test host had no
CLI module manifest. That refusal supplied no delivery evidence.

### Which work ran where

All 15 scenarios ran on each executor with graph optimizations disabled
and enabled. Each used a fresh runtime for source, a compiled artifact and
decoded bytecode. The last two runtimes had no source resolver. This makes
360 scenario runs. One scenario rejects binding and three exercise
initialization failures. The other 11 include a live floating addition,
including on attempts later discarded. The table totals those additions
over the three load routes **per optimization setting**. Both settings
gave the same counts.

| Executor | Additions | Host lanes | Kernel dispatches | Device readbacks |
| --- | ---: | ---: | ---: | ---: |
| Interpreter | 51 | 51 | 0 | 0 |
| Resident CPU | 51 | 0 | 51 | 0 |
| Native JIT | 51 | 0 | 51 | 0 |
| Apple M3 Metal | 51 | 0 | 51 | 51 |

The resident graph handles ownership, checked integral stores, provider
access, publication and retry on the host. The count verifies dispatch
of the binary64 addition. It gives no standalone AOT or latency result.

### Changes to existing components

| Commit | Production +/− | Tests +/− | Change |
| --- | ---: | ---: | --- |
| `e4cdd71799` | 123/52 | 390/3 | Keep the admitted grant handles. Replace the live flag with live authority and revalidate before publication and dispatch. |
| `467881547f` | 185/32 | 260/19 | Reuse prepared effect IDs and keys for failed decisions. Remove the assumption that all failed cleanups are permanently unrecoverable. |
| `4b92007a5b` | 187/25 | 201/7 | Replace unconditional discard or retry on an ambiguous error with evidence from the provider. Preserve the pending identity and status on the existing FIFO. |
| `40dde4671c` | 99/73 | 120/8 | Share startup outcome accounting across initial, provider and continuation turns. Use the same recovery condition at load and unload. |
| `b47c5b879f` | 95/84 | 2/0 | Keep activated site indexes in the workspace. Remove duplicated site metadata, the separate site search and cleanup based only on executed guards. The engine file totals include the budget unit test. |
| `dbd875723d` | 0/0 | 76/14 | Share the coordinator scenarios between runtime and backend tests. |

No parser, type rule, artifact field or bytecode version changed. The
three remaining `typed_*.rs` files and semantic routing are still open.
The public Rust coordinator constructor now requires a cloneable, static
authority. Revocable clones must observe the same live policy. Isolated
providers must supply `resident_participant`. A provider that cannot
confirm delivery may leave `resident_delivery_status` at its conservative
default. The host can inspect `pending_resident_delivery`, finish recorded
decisions with `recover_resident_participants` and use
`retry_resident_outbox` to attempt authorized delivery. An error during
load can leave an active coordinator when a decision or delivery remains
outstanding. The failure phases now distinguish authorization and
uncertainty.

**Scope at this checkpoint.** The running coordinator retained these
decisions in memory. The [later restart tests](#restart-after-a-lost-reply)
also exercise a durable journal and policy changes from another thread.

### Reproduce the recovery checks

Use the pinned toolchain from the repository root. Run the profiles
separately. The shared test selector is `decision_recovery`.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_BUILD_JOBS=4
cargo test --offline --locked --target-dir target/graph-tests -p mech-runtime --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks -- decision_recovery --nocapture --test-threads=1
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 decision_recovery
cargo test --locked --offline -p mech-runtime --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --no-fail-fast
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --no-default-features --features full_compiler --lib --test memory_runtime --test canonical_source_semantics --no-fail-fast
for feat in resident-external canonical-native-resources resident-routing; do echo "Checking $feat"; cargo check --locked --offline --target-dir target/graph-tests -p mech-runtime --no-default-features --features "$feat" || exit 1;done
CARGO_BUILD_JOBS=2 cargo test --locked --offline --target-dir target/graph-tests -p mech-runtime --test resident_external_contract --test resident_external_sealed_api --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks,resident_external_test_support --no-fail-fast
```

The full engine profile passed 1,224 tests. The compiler-only profile
passed 537. All three reduced runtime configurations compiled. The
runtime run passed 1,174 tests with one manual admission profiler ignored.
The 15 shared backend tests passed with Metal required. The resident
contract test and the sealed API test both passed in the isolated run,
including both compile-fail checks.

Two earlier runs had failures. In a concurrent build the sealed API test
reported that the two negative fixtures compiled. The isolated run above
rejected them. The first full runtime run at `dbd875723d` failed
`server_workspace_session_poll_without_events_is_empty` because the
poll contained an event. That test passed alone and in the full rerun
with no edits. The causes of these differences are undetermined. This
checkpoint did not rerun the browser, standalone code generation, CLI or
full physics and GPS/IMU backend sweeps.


## Distribution and module layout

The [hosted job at ebddc57cd3](https://github.com/mech-lang/mech/actions/runs/52441369773/job/162225305120)
got past the distribution feature checks and ran out of time. On the same
revision the local static job reached the layout check and found **13**
Rust modules with a file and a directory using the same stem. The
reproduction included all 3,638 tracked Rust files and the inputs to the
static checks. It omitted large generated GPU fixtures. No job budget,
feature requirement or policy exception changed.

| Commit | Changes | Effect |
|---|---|---|
| `33e71fd196` | +1/−1 in 4 files | Move compact code generation modules and keep pair tests beside their parent. |
| `09c6419fd8` | +4/−9 in 8 files | Move native and resident modules. Keep memory checks and their mutation tests on the moved sources. |
| `311a3f9cd6` | +11/−15 in 12 files | Move semantic modules and the Metal kernel. Cargo still exposes the GPS/IMU driver under its existing name. |
| `d41b9ec45a` | +50/−6 in 2 files | Inspect the preceding Rust path member locally and discard completed import groups as the scan advances. |

The static distribution script, packaging and host catalog checks passed
at both `311a3f9cd6` and `d41b9ec45a`. Repeatedly scanning a file from its
start for each import took 104.189 seconds in the retired-namespace check
at the first revision. The same check took 3.835 seconds at the second.
These are single local observations under varying load. The scanner
agreed with the previous path expression in 138,450 generated comparisons.
All 21 quarantine tests passed before and after, including a new case that
checks exact line numbers after nested imports. Four layout tests passed.
The hosted time limit still needs a fresh result.

### Execution checks

* Before the moves, the full Draft 16 hardware suite passed 122 cases.
  Six opt-in cases were ignored, covering four full EKF traces, synchronous
  latency and hardware replay. The two native f64 targets passed six and
  three cases.
* After the moves, 483 core, 1,262 engine, 163 memory runtime mutation
  and 118 GPS/IMU tests passed. The packet test ran source and decoded
  artifacts with optimizations off and on. The native program host and
  sequence CLI compiled together.
* The focused unit and shape test passed on `d41b9ec45a`. For both
  optimization settings the final live sum used one host lane on the
  interpreter, one dispatched lane each on resident CPU and native JIT,
  and one dispatched lane with one readback on Apple M3 Metal.
  This test selected one case and filtered out 127.

No language rule, graph, bytecode or compiler routing decision changed.
The score remains **203/283**. Repeating a check on another revision or
executor cannot close another group.

### Local review candidates

The four local candidates start at `b195551e26`. Each passed the layout
check and `git diff --check` against its previous local candidate. The
changes below are cumulative against that preceding rehearsal. No other
PR branch was updated.

| PR | Previous local tip | New local tip | Files | Lines |
|---|---|---|---:|---:|
| #1001 | `4360a9540d` | `274afa1bc6` | 4 | +50/−6 |
| #1029 | `7a0d187d7b` | `0655beea5c` | 12 | +54/−15 |
| #1030 | `097529c318` | `e094bb600b` | 24 | +65/−30 |
| #1031 | `1898e6f926` | `f1b69093b1` | 35 | +67/−40 |

The array layer needed nine additional module moves. The unsafe boundary
audit produced the same first failure and identical output at both array
tips. It stops at `hosts/gpu/build.rs`. Rebuild and runtime qualification
of the cumulative candidates remain open. The execution counts above
refer to the PR branch.

The [same-binary job](https://github.com/mech-lang/mech/actions/runs/52441369773/job/162225305444)
reported 63 passes, ten failures and two ignored cases. All ten names and
leading diagnostics or value pairs matched the [base comparison](https://github.com/mech-lang/mech/issues/1055).
The [CLI job](https://github.com/mech-lang/mech/actions/runs/52441369773/job/162225305510)
and [base job](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607940)
listed the same 101 public tests in order. Selection failed against a
three-name contract before execution. Both causes remain open.

```sh
python3 -B -m unittest scripts.tests.test_rust_module_layout scripts.tests.test_check_compiler_planning_quarantine
python3 -B scripts/check-distribution-packaging.py
python3 -B scripts/check-native-host-catalog.py
bash scripts/check-static-distribution-profiles.sh static
python3 -B scripts/check-memory-planner.py
python3 -B scripts/check-memory-runtime.py
python3 -B -m unittest scripts.tests.test_check_memory_runtime
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --no-fail-fast
cargo check --offline --locked --target-dir target/graph-tests -p mech-gpu --no-default-features --features canonical-native-program-host,sequence-cli --lib
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- unit_and_shape_boundaries_all_executors --nocapture --test-threads=1
sh scripts/check-unsafe-boundaries.sh
```

## Immediate receivers and set migration

The [progress report](../draft16-implementation-plan.md#work-list-for-pr-1030)
moved from 201 to 203 of 283 groups (71.7%). These two groups cover
different kinds of evidence. S-0104 depends on the exact value a program
publishes. C-0710 requires a diagnostic for obsolete operation identities
as well as successful execution of newly built artifacts. Both refer to
specific revisions. A green test at one revision cannot establish the
status of every other case on a later revision.

### Which unit decides the rounding

```mech
a<m> := 0.5
~b<ft> := 1
~> tick { b = 2<ft> }
direct<cm> := (a + b)
intermediate := a + b
converted<cm> := intermediate
```

The parentheses preserve the receiver. The named intermediate starts its
own calculation in meters. The results differ by one step, so the test compares binary64 bits on both sides of the tick.

| Centimeter output | 1 ft | 2 ft |
| --- | --- | --- |
| Direct | `0x40541eb851eb851f` | `0x405bbd70a3d70a3e` |
| Via meters | `0x40541eb851eb851e` | `0x405bbd70a3d70a3d` |

The independent calculation rounds the foot operand after scaling by
762/25 for the first row and 381/1250 for the second. In the second row
it rounds the sum in meters before multiplying by 100. At `3d96e90ad3`
the direct case also passed for selected function results, optional
payloads, tuples, records, matrices and table cells. A further operation or
a function argument stops the guidance. A plain update gives the assigned
sum a receiver. In `v += (a + b)` the addition inside the parentheses
is an operand, so only the outer addition uses the destination.

The initial test used a scalar wildcard in a two-input function and was
correctly rejected for failing to match all inputs. The corrected tuple
patterns passed. This group extends coverage of existing behavior.

### Loading a migrated program

The set tests exercise explicit `set/proper-subset`, the infix `⊊` and
`set/not-equals`. With both optimization settings, replacing the operation
identity in a valid bytecode envelope with either old ID causes
`StaleOperationIdentity` at decode and public load. The diagnostic identifies
the replacement. The same runtime accepts rebuilt bytes and publishes
true. The source catalog and native installers agree on the canonical names.
The tests also check the diagnostic byte offset for a forbidden separator,
`counts_keys` as a projection, `1_000` as 1000, the wildcard, `m_f64` and
an unchanged provider path ending in `_value`. No wire fields changed.
Rebuild stale artifacts from migrated sources.

### Distribution checks

The standard check on `f1a1733405` reproduced the forbidden `u64` features
in both `mech-set` and `mech-core`. The first edge came from the set size
operation in #1029 at `0d3ea8d105`. Removing it exposed a separate dependency
in the fixed-word port implementation and old catalog fingerprints.

| Commit | Added | Removed | Change | Remaining limit |
| --- | ---: | ---: | --- | --- |
| `48bb440a3b` | 211 | 133 | Set operations share one specialization helper. Explicit size selection and native signatures request their result representation. Word ports work independently of general unsigned arithmetic. | Generated native applications and other distribution targets need their own checks. |
| `3d0f1ccaab` | 112 | 0 | Verify native installation, stale IDs, decode and rebuild. | This exercises two migrated operations. |
| `3d96e90ad3` | 68 | 2 | Exercise receiver and identifier rules on the shared graph harness. | Separate document and checked-module paths remain. |

The five text and radix operations now have a shared comparison fixture.
The standard and full checks retain the earlier catalog digests and check
the added signatures before comparing the current totals. The standard
distribution still excludes general `u64` arithmetic.

| Distribution | Runtime factories before → after | Source specializers before → after |
| --- | ---: | ---: |
| Standard | 1,723 → 1,736 | 93 → 102 |
| Full | 15,723 → 15,740 | 143 → 152 |

Both distribution checks passed locally. The standard library ran 15
managed-function tests and three standard profile tests. The full profile
binary passed its three tests. The set crate passed one isolated native
plan test, one isolated native link test and ten combined tests. Its
`size`, `source,size,u64` and `standard_compiler` configurations compiled
with zero tests selected.

The local rehearsal kept #1001 at `4360a9540d` and moved the prerequisite
fixes to #1029. The first native build exposed six warnings treated as
errors. After scoping the helpers to their callers, `7a0d187d7b` passed the
standard distribution check and the 18 standard library tests. The
cumulative Draft 16 candidate `097529c318` preserved the exact patch from
`c5c826a04a` to `3d96e90ad3` against the previous local candidate. Replaying
the 15 array commits produced `1898e6f926`. Its patch over the new parent
matched the earlier 148-file array patch byte for byte. The updated layers
passed the planner and runtime memory checks. The source branches retained their history. The fresh execution results below are for #1030 on its public
parent. The local candidates still need final execution and review.

### Reproducing the receiver and distribution checks

The `pull_request` [run for the previous head](https://github.com/mech-lang/mech/actions/runs/52436598867)
checked out test merge `229319d5f1` with parents `2c084ec712` and
`f1a1733405`. Its [distribution failure](https://github.com/mech-lang/mech/actions/runs/52436598867/job/162209196259)
predates the repairs above. Comparing rustfmt's proposed edits in all 20
touched Rust files with that source head showed no new formatting changes.
Eight files under `machines/set` still have pre-existing edits. The standard
library profile test file now passes formatting.

At `3d96e90ad3`, full core passed 483 tests, the isolated semantic compiler
passed 389, and the core `no_std` and resident-only engine checks compiled.
The runtime graph passed 136 tests, including the orbit and EKF controls.
The focused hardware test ran the new expressions from source, compiled
artifacts and decoded bytes with optimizations off and on. The final live
sum reported one host lane for the interpreter and one kernel with one
lane for each of resident CPU, native JIT and Apple M3 Metal. Metal
reported one readback. These counters describe the designated sum.
They do not attribute host work for scaling and packaging to the device.
All six canonical f64 artifact tests and three native f64 lowering tests
also passed. Full-trace EKF runs, latency qualification and standalone
physics builds are separate from these checks.

```sh
python3 -B scripts/draft16_progress.py --case S-0104 --case C-0710
python3 -B scripts/check-distribution-contracts.py --profile standard
python3 -B scripts/check-distribution-contracts.py --profile full
cargo test --locked --offline -p mech-stdlib --test profile_contracts --test managed_functions --no-default-features --features standard_compiler
for feature in native-plan,runtime,set,size,u64 native-link,runtime,set,size,u64 size source,size,u64 standard_compiler full_compiler,native-link,native-plan
do
  cargo test --locked --offline --manifest-path machines/set/Cargo.toml --no-default-features --lib --features "$feature"
done
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
cargo check --offline --locked -p mech-engine --no-default-features --features resident-artifact --target-dir target/graph-tests
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --no-default-features --features semantic-compiler --lib
cargo test --locked --offline -p mech-runtime --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests -- --test-threads=3
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- unit_and_shape_boundaries_all_executors --nocapture --test-threads=1
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_f64 --test native_artifact_f64_lowering --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1
```

## Scoped unit names and live widths

**201 of 283 groups verified (71.0%).** Seven more groups have evidence
at `091552941e`. One example demonstrates why a group can require several
assertions. For C-0190, a programmer can add meters to feet, store the
sum as centimeters in binary32, then pass the stored value to a function
that widens it. The two operations must round in the right order.

```mech
widen(x<cm_f32>) => <cm_f64> := x.
~a<m_f64> := 0.5
~b<ft_f64> := 1
~> tick {
  a = -2.1336<m>
  b = 7<ft>
}
d<cm_f32> := a + b
result := widen(d)
result
```

| Inputs | Stored centimeter bits | Bits after widening |
| --- | --- | --- |
| 0.5 m and 1 ft | `0x42a0f5c3` | `0x40541eb860000000` |
| Stored −2.1336 m and 7 ft | `0x29000000` | `0x3d20000000000000` |

The first exact sum is 80.48 cm. Rounding both operands early
would give `0x42a0f5c2`. The second sum leaves 2⁻⁴⁵ cm when the stored
binary64 operands are converted to centimeters and added. Adding them in
meters first would give zero. Both operand orders passed. Separate output
checks compared the decoded semantic keys with declared centimeter controls.

### What changed for the seven groups

| Groups | Observation |
| --- | --- |
| S-0411, C-0214, C-0216 | A local declaration of `m/s` can hide the prelude spelling while `m / s` still computes velocity. Before the repair, formatting that quotient with the name reserved reported “no unambiguous spelling for this kind in the current scope”. Checking and formatting now use one scoped lookup. With the name bound to feet per second, 1 in the named unit converted to 0.3048 m/s and 1 in the quotient to 1 m/s. One-sided whitespace failed. Squared velocity and acceleration retained distinct keys. |
| C-0190 | The live sums above agreed through the public loader, direct artifact and decoded bytecode. |
| C-0191 | Shape and unit annotations parsed before name resolution, including unknown qualified names. |
| C-0201 | A body-free interface preserved an optional 1×8 row of complex rationals. Local and imported `scale` doubled a filtered row to `[2 4 6]`, then `[2 6]` after only the mask changed. The kind mismatch and inversion of a live double width without a direct witness failed during checking. |
| C-0221 | The 20 reference scales agreed with independent base-unit expressions, including 1397/3125 for miles per hour in meters per second. |

C-0195, C-0207 and C-0223 are setup rows. The eight new subcases also
carry no extra weight. Only the formatting failure above was reproduced
as a new defect in these seven groups. The other observations extend the
coverage of existing behaviors. The runtime supplies `m/s` in the prelude,
so the no-alias controls use a masked name in core and `stride/period`
on the public loader.

### Shared lookup and compiler dependencies

| Revision | Added | Removed | Responsibility |
| --- | ---: | ---: | --- |
| `091552941e` | 339 | 42 | Of these, 38 added and 38 removed lines in production core centralize name precedence and template arity. The formatter no longer selects a spelling using a second lookup policy. The remaining changes are tests. |
| `c5c826a04a` | 45 | 59 | Core's semantic compiler owns kind parsing, template construction, size parsing and formatting validation. Removing the second feature gate keeps these together. The existing compiler alias still works. Tests separate snapshot decoding from installing concrete cell backings. |

There is no bytecode or interface format change. The core
semantic compiler already included the compilation context. That context
needs the bound call and memory plan types even when no bytecode generator
is present. An isolated `semantic-compiler` check produced the same 11
missing-type diagnostics on `b195551e26`, `2c084ec712` and `572a4febff`.
Adding `functions` explicitly passed on the first two and exposed a
dead-code error for `Formal::Kind` and `Formal::Size` on the third. The
dependency is now declared at the consumer. Both configurations compile.

The first minimal library test build also found fixture dependencies on
disabled storage features. After separating those dependencies, the
bytecode fixture built an empty pool and tried to return an uninitialized
register. It now exercises all 15 wire tags in every tested profile.
The empty register batch test still runs without floating storage.

### Checks for names and sizes

The [shared runtime cases](../../../src/runtime/tests/support/promotion_parity.rs)
and [width controls](../../../src/runtime/tests/support/review_composition.rs)
run with optimizations off and on. The focused executor test ran source,
compiled and decoded programs on the interpreter, resident CPU, native JIT
and Apple M3 Metal. The last live sum observed one host lane in the
interpreter and one kernel processing one lane on each other executor.
Metal recorded one readback. Conversion and publication remain host work.
The result applies to that operation only.

At `091552941e`, the compiler-only engine selection passed 537 tests,
the resident-enabled engine selection passed 1,262 and the runtime
selection passed 1,186 with one ignored profiler on rerun. The first
runtime run had one failure in
`server_workspace_session_poll_without_events_is_empty`. It passed 12
isolated repeats, a serial library run and the full parallel rerun.
The focused syntax run passed 609 before the core change. The full core
library passed 483. These selections overlap with package checks.

At `c5c826a04a` the isolated core library passed 389 tests, 440 with
`f64`, 446 with `f64,matrixd` and 483 with `full`. The package owner's
all-features selection passed 582. Both the `no_std` core and
resident-only engine checks passed. The syntax owner selection passed 593 with seven
filtered by its `--skip large_` argument. The GPU owner selection passed
seven memory tests. The compiler planning isolation and type/memory
boundary checks passed.

```sh
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features semantic-compiler
cargo test --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features semantic-compiler --lib
cargo test --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features semantic-compiler,f64 --lib
cargo test --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features semantic-compiler,f64,matrixd --lib
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
cargo check --offline --locked -p mech-engine --no-default-features --features resident-artifact --target-dir target/graph-tests
cargo test --offline --locked -p mech-engine --lib --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --target-dir target/graph-tests --no-fail-fast
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --test canonical_source_completion --no-fail-fast
cargo test --locked --offline -p mech-runtime --lib --test canonical_constant_binding --test canonical_call_visibility --test canonical_declaration_handoff --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- unit_and_shape_boundaries_all_executors --nocapture --test-threads=1
cargo test --locked --offline -p mech-runtime --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests
cargo test --locked --offline -p mech-core --lib --test type_memory_contract --test binop_factory_inventory --test storage_capability --test operation_memory_requirement --test type_memory_boundary --test memory_runtime --test memory_safety --all-features
cargo test --locked --offline -p mech-syntax --lib --test document_streaming_complexity --test document_streaming_boundaries --test document_streaming_storage --test document_streaming_lifecycle --test document_streaming_recovery --test document_streaming_resources --test document_streaming_publication --no-default-features --features full -- --skip large_
cargo test --locked --offline -p mech-gpu --test memory_plan --test memory_runtime
```

### Memory checks across the review stack

The planning and runtime checks failed on `572a4febff` with ten and two
findings respectively. The same checks on the PR parent had nine and two
findings. The earliest frozen-owner mismatch was present on #1001 and
absent on `b195551e26`. The revised checks follow both frozen snapshot
constructors, scheduled calls and their current budget and allocation
paths. Mutations still need to fail when a writer loses its transaction
stage, budget limits are bypassed or either placement disappears.

Commits `c7168678bf`, `0a48176875`, `b7b62c1f5e` and `a9c9b9ccb0`
changed the audits and tests by 309 added and 69 removed lines. They
changed no runtime behavior. The scanner, planner and runtime suites
passed 9, 59 and 163 tests. The work list and reference tools passed
10 tests. The reviewer still needs to inspect the three remaining
`typed_*` files and 14 source matches. The formatter consolidation
leaves independent expression, call and control decisions open.

```sh
python3 -B scripts/check-memory-planner.py
python3 -B scripts/check-memory-runtime.py
python3 -B scripts/check-type-memory-boundary.py
python3 -B -m unittest scripts.tests.test_rust_source scripts.tests.test_check_memory_planner scripts.tests.test_check_memory_runtime scripts.tests.test_draft16_progress
```

The following are local cumulative candidates. No upstream stack branch
was rewritten. The compiler delta and the following array delta each
matched the expected binary patch byte for byte. The comparison used
`git diff --binary --full-index --no-renames` against the previous
compiler rehearsal and its array child. The full cumulative whitespace
check found 311 diagnostics in 59 pre-existing PolyBench fixture files.
Both of the last two individual layers passed the whitespace check.

| PR | Local commit | Tree | Observation |
| --- | --- | --- | --- |
| #1001 | `4360a9540d` | `73caeee00dafdf81b3170d1986acd9a0219fd0c3` | Both memory checks passed. Existing generated qualification logs still have whitespace diagnostics. |
| #1029 | `a99a0f8d76` | `7dbbc5a476947769f3cadf7d749698d60cc3fd17` | Both memory checks passed. |
| #1030 | `97f2a920b3` | `db3e37582909f4935443a46814d4d98ecc0127c7` | Rebuilt the engine and runtime here. All 134 graph tests passed. |
| #1031 | `e383ffd49f` | `e9bfce57b5cc8799a6455029a2f5a40f12d75587` | All 134 graph tests passed on a fresh build of the engine and runtime, including the array physics controls. |

The first array invocation reused the previous test executable. Its result
is excluded. The counted run recompiled both `mech-engine` and
`mech-runtime` in the array worktree. Use a distinct Cargo target directory
for each layer or verify a fresh build before attributing any results.

The [standard distribution check](https://github.com/mech-lang/mech/issues/1053)
remains open. The dependency path is `standard_operations` → `setdata_default`
→ `size` → `mech-set/u64` → `mech-core/u64`. The standard check passed on
`b195551e26`. It rejected the same two packages on `2c084ec712`,
`572a4febff` and `c5c826a04a`. The direct edge from `size` first
appears in the native parent at `0d3ea8d105`. Generation of a standalone
size factory still needs its unsigned output representation. Track the
catalog and generated package separately in #1053.

```sh
python3 -B scripts/check-distribution-contracts.py
cargo tree --locked --offline -p mech -e features,no-dev --target all -i mech-set
```

The [previous hosted run](https://github.com/mech-lang/mech/actions/runs/52429946046)
on `572a4febff` ended with 19 successes, ten failures and one cancellation.
Its same-binary job had 63 passes, ten failures and two ignored cases.
The memory checks above cover only part of that run. The open items
include implementation of partial moves and external recovery, compiler
consolidation, final backend qualification and review of all four layers.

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
| Compiler-only engine | 396 library, 88 memory and 29 source tests passed |
| Resident engine | 1,000 library, 172 semantic, 22 structure and five EKF tests passed |
| Runtime | 896 library passed, one manual profiler ignored. 52 constant-binding, 69 source-acceptance and 36 graph tests passed through `ca205ca3ca` |
| Standard library | 15 managed-function and three profile tests passed. [Hosted owner passed](https://github.com/mech-lang/mech/actions/runs/52220174313/job/161484140380) |
| CLI and host | 158 library, 14 Draft 16 and 31 CLI host tests passed. Includes compact standalone scalar and fixed-table executables from both input forms after deleting inputs |
| Locked projects | Full-source fixture passed all 14 catalog cases. Both registry-generated project tests passed |
| Browser canary | Browser-project WASM check, locked canary build and smoke test passed using a software WebGPU adapter. The two checked frames agreed with CPU |
| Backend boundary controls | `checked_call_boundaries` passed for all four configurations in both optimization modes through the revised §11.1 cases |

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

### Hardware and rebuilds

A release run with `gps-imu` and hardware required passed all 15 binary
tests, including the forwarded packet selector. In the separate release
integration target, 17 tests passed, six were ignored and the host-view
fixture failed. It had depended on a CLI manifest absent from its runtime
builder. The repaired fixture uses explicit provider identities. The
targeted debug rerun passed. The release integration target was not rerun
in full after that repair.

A debug hardware run started during the transfer-marker diagnostic change.
Its linked core library lacked the new diagnostic. The compiler reported
`unknown kind 'string!'` instead. Rebuilding and rerunning
`checked_call_boundaries`, `revised_compiler_baseline` and
`source_context_obligations_precede_host_access` passed all three. After
the operator lookup correction, the checked calls and the two live floating
boundary tests passed again. The latter compare values on all configurations.
They do not assert that a given primitive dispatched. The table division
above has an independent dispatch counter.

At `0c99994624` the debug hardware run passed six canonical artifact,
three native lowering and 22 integration tests. The six opt-in measurements
and long-trace cases were ignored. This rerun filtered out
`gpu_source_and_bytecode`. That test passed in the earlier debug run on
the M3, including array N-body and the short EKF sequence. The optimized
array program used 90 dispatches in three turns compared with 3,420
without batching. That comparison keeps the program fixed.

After the result-order change in `ca205ca3ca`, the targeted hardware
invocation passed all six selected tests with 24 others filtered out.
These included `checked_call_boundaries` and
`live_float_edges_all_executors` with both optimization settings. The
backend table-division counters above come from this rerun. The compiler-only
and resident engine suites, the runtime suites and the CLI suites in
the table also passed after that change.

### CLI root and dependency checks

Using the `ca205ca3ca` debug CLI, `mech check` accepted ten of the twelve
files under `examples/draft16` as separate roots. `relay.mec` exports
declarations and has no concrete result. The root compiler refuses it
alone. Supplying it as a dependency to `client.mec` checked one dependency.
With `--run`, the client sent `hello`, `audit` and `x` in order and returned
the string `x`. The bare CLI refused `gps-imu.mec` with
`RuntimeResourceProviderNotFound` for the sensor scheme. The host
tests above install that provider. A check-only success does not establish
an execution result.

The CLI comparison at `46db3292cb` varied only the presence of `distance<m> := 1`.
Both forms returned 6 for a named function, a callable alias and an inline
lambda. Both returned `[2 4 6]` for the generic row scale and 2 for
`math/sqrt(4.0)`. Both rejected the captured send and the out-of-range
sum during compilation. Their diagnostics still differ. Both printed
`[0 0]` for `counter.mec`. Both refused the direct opaque result above.

The same binary ran the scan, rate and mixed-scale row probes with and
without `--no-opt`. It produced `u16 2`, `r64 5/1` and
`matrix [1.25 2.5]` respectively. The time-versus-length row failed
at the receiver with `arithmetic requires matching dimensions`. The
§10.3 impedance probe failed at graph emission in both modes with
`source-semantics/unsupported-checked-call` and
`unsupported scalar representation`. The CLI's initial observation
of 10 for the writer and division control says nothing about failed
turns. See the runtime rollback controls and the subsequent combined case
[C-0559](https://github.com/mech-lang/mech/issues/1040).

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

A repeat comparison at `f1a1733405` checked the
[same-binary failures](https://github.com/mech-lang/mech/actions/runs/52436598867/job/162209196436)
individually. All ten messages or value pairs above matched the base again.
The job had 63 passes, ten failures and two ignored cases. The
[public CLI selection](https://github.com/mech-lang/mech/actions/runs/52436598867/job/162209196434)
listed the same 101 names in the same order as the
[base selection](https://github.com/mech-lang/mech/actions/runs/51489184203/job/159120607940).
The three-name manifest still fails before qualification. This comparison
does not execute the 101 programs or close #1055.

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

On the [authority commit](https://github.com/mech-lang/mech/actions/runs/52226443966)
the hosted native checkout again reached its two-minute limit. The public
CLI job failed the selected-name check. The architecture job reported
formatting differences, including a newly added test. Commit `96d3f84600`
formats those changed lines. The distribution and Windows gates and
mutation shards remained red.

The [same-binary job at f229f4a0a1](https://github.com/mech-lang/mech/actions/runs/52226443966/job/161504128563)
had 63 passes, ten failures and two ignored. All ten names and individual
leading diagnostics or mismatched pairs still agreed with the table.
The [browser compute build](https://github.com/mech-lang/mech/actions/runs/52226443966/job/161504128269)
and the engine, runtime and syntax owner jobs passed on that commit.
This is earlier CI evidence. Check the current revision separately.

The [native planning fixture](https://github.com/mech-lang/mech/actions/runs/52226443966/job/161504128505)
also failed in a feature combination that includes the coordinator without
its routing API. At `ca205ca3ca` the locked standard runner check failed
locally with `method selection_instance is never used`. The only caller
is in the `resident-routing` build. Gating the method the same way in
`dde2fd5d59` cleared the diagnostic with warnings still denied.
The locked, offline `standard` runner then passed both `cargo check` and
a complete local build. This is a feature-specific build check. The hosted
planning and standalone execution jobs are separate.

For the Rust files changed from the PR base, a per-file rustfmt comparison
using the pinned toolchain and edition 2024 found no replacement hunk
overlapping a newly added line at `dde2fd5d59`. This does not imply a clean
global format check. The [previous CI run](https://github.com/mech-lang/mech/actions/runs/52230219821)
still reported formatting, native policy, distribution, mutation, Windows
and hosted native application failures. The engine and browser compute
jobs passed there.

With routing enabled again at `dde2fd5d59`, the focused runtime invocation
passed its one capacity and four graph tests. They cover record reuse
across exclusive alternatives, a callback in a selector, retained failure
state, linked writer order and the corrected initial program result.

The [8a1f60d92c run](https://github.com/mech-lang/mech/actions/runs/52248302567)
and [starting run](https://github.com/mech-lang/mech/actions/runs/52232303624)
both reported 1,436 native contract matches and 3,341 formatting differences.
The sorted file lists, including repetition counts, matched. The distribution
gate again reported `u64` on `mech-core` and `mech-set`. The 26 Windows file
creation errors, mutation failures on shards 1, 2, 3 and 5 and two-minute
hosted checkout timeout also matched by message or test name. These
comparisons cover those diagnostics only. Check the current run separately.

## Review and issue links

The [work list](../draft16-implementation-plan.md#work-list-for-pr-1030)
measures evidence by group. For C-0140, the live remainder test at
`f52d616692` confirms the inferred `0..=359` output key before and after
encoding. The 359 and 500 receivers need no additional range guard.
A receiver limited to 99 aborts on both attempts to store 100 and keeps 90.
Repeat the two checks on resident CPU with both optimization settings.

```sh
cargo test --locked -p mech-runtime --test draft16_graph --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --target-dir target/graph-tests -- proven_integer_receivers revised_compiler_baseline
```

The ledger keeps all
307 source locators, including context, examples and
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
* [#1041](https://github.com/mech-lang/mech/issues/1041) · [Verified recovery](#restart-after-a-lost-reply) holds dependent actions across restart.
* [#1042](https://github.com/mech-lang/mech/issues/1042) · Generalize callback substitution, bounded summaries and host replacement
* [#1043](https://github.com/mech-lang/mech/issues/1043) · Qualify numeric rounding, refinement and failure boundaries across record and collection uses
* [#1044](https://github.com/mech-lang/mech/issues/1044) · Qualify public Platform source, bytecode and compiled numeric lowering against the conformance ledger
* [#1045](https://github.com/mech-lang/mech/issues/1045) · Worked case passed · Share checked arithmetic across live scalar and matrix lanes
* [#1046](https://github.com/mech-lang/mech/issues/1046) · Worked case passed · Lower checked iteration, callables and returns inside Platform comprehensions
* [#1047](https://github.com/mech-lang/mech/issues/1047) · Worked case passed · Compose retained records, field projection and generic maps in the graph
* [#1048](https://github.com/mech-lang/mech/issues/1048) · Worked case passed · Execute the opaque affine scan across a separately compiled boundary
* [#1062](https://github.com/mech-lang/mech/issues/1062) · Worked case passed · Preserve opaque nominal values at the program output boundary
* [#1049](https://github.com/mech-lang/mech/issues/1049) · Worked case passed · Carry complex rational quantities through live operations and checked approximation
* [#1050](https://github.com/mech-lang/mech/issues/1050) · Closed after counted provider coverage. Exercise the typed clock and scene exchange with a counted provider
* [#1071](https://github.com/mech-lang/mech/issues/1071) · Keep match block numbering local to the control tree and size checks local to the selected arm.
* [#1070](https://github.com/mech-lang/mech/issues/1070) · Worked case passed · Use proven integer result bounds consistently in ordinary and linked graphs
* [#1069](https://github.com/mech-lang/mech/issues/1069) · Keep optional matrix tags and require an observable size at return
* [#1065](https://github.com/mech-lang/mech/issues/1065) · Exact stores from represented floating magnitudes, including scaled integers and rational results
* [#1066](https://github.com/mech-lang/mech/issues/1066) · Reject out-of-domain rational results after cancellation
* [#1067](https://github.com/mech-lang/mech/issues/1067) · Report independent argument failures at the correct positions
* [#1068](https://github.com/mech-lang/mech/issues/1068) · Carry tuple positions, conversions and semantic identity through packing
* [#1064](https://github.com/mech-lang/mech/issues/1064) · Closed after forward, cyclic, imported and shadowed unit definitions were checked on the production compiler
* [#1063](https://github.com/mech-lang/mech/issues/1063) · Closed after loader and CLI parity. Publish the checked program result ahead of interactive tick bindings
* [#1051](https://github.com/mech-lang/mech/issues/1051) · Closed after local and hosted checks. Classify all maintained text and radix functions in standard compiler tests
* [#1052](https://github.com/mech-lang/mech/issues/1052) · Restore native code generation and mutation policy checks
* [#1053](https://github.com/mech-lang/mech/issues/1053) · Closed after the [hosted distribution run](https://github.com/mech-lang/mech/actions/runs/52444783361/job/162236577043) passed.
* [#1054](https://github.com/mech-lang/mech/issues/1054) · Restore full CI checkouts across Windows and hosted native jobs
* [#1055](https://github.com/mech-lang/mech/issues/1055) · Reconcile standalone same-binary failures and native CLI selection
* [#1056](https://github.com/mech-lang/mech/issues/1056) · Reproduce registry resolution for the native build owner
* [#1057](https://github.com/mech-lang/mech/issues/1057) · Restore the static architecture formatting gate

### Later work

* [#1058](https://github.com/mech-lang/mech/issues/1058) · Make semantic kind keys readable to users
* [#1059](https://github.com/mech-lang/mech/issues/1059) · Qualify standalone physics and sensor artifacts
* [#1060](https://github.com/mech-lang/mech/issues/1060) · Measure device residency and synchronous full-trace EKF separately
* [#1061](https://github.com/mech-lang/mech/issues/1061) · Keep optional resource and scheduling experiments separate from acceptance

Leave the draft open. The [combined §11.9.1 tests](#restart-after-a-lost-reply)
now include process loss. Suspension, cross-client redemption, further
compiler integration and qualification remain open.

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
cargo test --locked --offline -p mech-runtime --lib --test canonical_constant_binding --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests
cargo test --locked --offline -p mech-stdlib --test profile_contracts --test managed_functions --no-default-features --features standard_compiler
CARGO_BUILD_JOBS=2 cargo +nightly-2026-03-03 test --locked -p mech-build --all-features --test registry_generated_project
cargo +nightly-2026-03-03 run --locked --offline --manifest-path tests/fixtures/full-source-runtime/Cargo.toml
cargo check --locked --offline --manifest-path tests/fixtures/native-build-owner-runner/Cargo.toml --no-default-features --features standard
CARGO_BUILD_JOBS=2 cargo +nightly-2026-03-03 build --locked --offline --manifest-path tests/fixtures/native-build-owner-runner/Cargo.toml --no-default-features --features standard
cargo test --locked --offline -p mech-runtime --lib --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests -- exclusive_targets_share_capacity linked_writers_keep_bounds live_callbacks_use_retained tick_program_result_precedes_interactive_bindings callback_in_selector
cargo check --locked --offline -p mech-wasm --target wasm32-unknown-unknown --no-default-features --features browser_project
MECH_REQUIRE_GPU=1 cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target --release -- --test-threads=1 --nocapture
MECH_REQUIRE_GPU=1 cargo test --target-dir target --release --locked --offline -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --test draft16_conformance --no-fail-fast -- --test-threads=1 --nocapture
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 checked_call_boundaries source_context_obligations_precede_host_access revised_compiler_baseline linked_writers_keep_bounds_grants_and_order_after_decoding
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 live_float_edges checked_call_boundaries
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 --skip gpu_source_and_bytecode
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture --test-threads=1 live_float_edges checked_call_boundaries constructor_imports_do_not_grant_inspection tick_program_result_precedes_interactive_bindings call_representations_survive_selection_and_forwarding
target/graph-tests/debug/mech check examples/draft16/relay.mec examples/draft16/client.mec
target/graph-tests/debug/mech check --run examples/draft16/relay.mec examples/draft16/client.mec
python3 scripts/check_draft16_physics.py .
python3 -B scripts/build-wasm.py --profile browser-compute-canary --locked
python3 -B scripts/smoke-canonical-compute-browser.py --software-adapter
python3 -B scripts/check-native-codegen-contract.py
python3 -B scripts/check-distribution-contracts.py
python3 -B -m unittest scripts.tests.test_check_memory_planner.MemoryPlannerCheckerTests.test_38_rmw_call_transaction_stage_cannot_be_dropped scripts.tests.test_check_memory_runtime.MemoryRuntimeCheckerTests.test_83_dynamic_module_cannot_restore_private_output_scratch scripts.tests.test_check_memory_planner.MemoryPlannerCheckerTests.test_18_function_parameters_are_not_a_second_resident_estimate
```
