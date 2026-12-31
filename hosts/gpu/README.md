# Mech compute backends

`mech-gpu` provides the current elementwise product lowerer and the physical
CPU and wgpu implementations of Mech's v0.4 compute subsystem. The compiler
owns source parsing and region partitioning. `mech-compute` owns the typed
neutral program and backend contracts. `mech-runtime` owns transaction
ordering and host activation.

One Mech document may contain one executable region marked `@compute`, `@cpu`,
or `@gpu`. `ProgramCompiler` returns partitioned coordinator and compute
`ProgramArtifact`s plus detached typed initializers. The product integration
then calls `mech_gpu::lower_elementwise_compute_program` to construct the
neutral `ComputeProgram` accepted by a configured `compute` host. The host
resolves a compatible backend and keeps state resident behind `ComputeSession`:

```text
Mixed Mech source
  -> ProgramCompiler mixed semantic compilation
  -> coordinator ProgramArtifact + compute ProgramArtifact + typed initializers
  -> product-owned elementwise lowering
  -> mech-compute ComputeProgram
  -> ComputeBackendRegistry
  -> ComputeSession
  -> transactional publication and telemetry
```

The stable mixed-application backends are `cpu-scalar` and `wgpu`. Stable
product selectors are `auto`, `cpu`, `gpu`, `cpu-scalar`, and `wgpu`. The
browser and native products use the same registry and session interfaces with
platform-specific adapters. An exact backend request never falls back. `@cpu`
and `@gpu` are hard class requirements; `@compute` accepts any compatible
backend.

The backend library also contains `cpu-simd`, `cpu-jit`, and fixed-shape wgpu
implementations for tests and benchmarks. The shipping mixed-application
compiler currently emits the elementwise kernel form, not the fixed-shape form
those prototypes require, so they are not stable v0.4 application backends.

Fixed-shape `cpu-simd` sessions use component-major batch storage and interpret
each operation across a cache-sized tile of independent instances. The array
executor predecodes operands, reuses temporary columns, and fuses short
sum-of-products loops without changing the source equations. Input updates are
atomic, and a failed integrity check rejects the entire candidate batch.
`FixedShapeKernel::prepare_array_cpu` exposes this executor directly;
`prepare_array_cpu_with_tile` permits an explicit tile-size limit. The older
`prepare_simd_cpu` API is retained as a four-instance-at-a-time control.


The current product scope is one configured compute host, one executable
region, fixed-shape `f32` values, persistent state, declaration defaults, live
input updates, requested output readback, and integrity rejection before
publication. Multiple regions, dynamic shapes, cross-region values, multiple
devices, and cost-based placement are deliberately rejected or deferred.

Mixed applications are source products in v0.4. Compute-region metadata and
artifacts round-trip through bytecode v1, but one root `.mecb` cannot yet carry
and activate the coordinator artifact, compute artifact, typed interface,
detached initializers, and backend metadata as a compound application package.
Ordinary resident applications continue to support source and `.mecb` input.

## Layout and publication

Compute-interface tensors are canonical row-major values. Mech's fixed matrix
kernels use column-major storage, so fixed-shape backends convert at session
ingress and output readback rather than in the steady-state turn. Scalar values
remain distinct from `1 x 1` tensors, and every update is checked for kind,
element type, rank, dimensions, layout, and element count.

Fixed-shape integrity predicates are compiled from ordinary Mech operations.
A failed candidate is not published, the previous state remains live, and the
session retains only a fault count and latest named fault. The compute host
reports backend ID, completed turns, dispatch time, fault count, and last fault
through normal runtime ingress.

The browser wgpu bridge gives each dispatched command a monotonic identity.
Every command consumed by JavaScript is either acknowledged after
`GPUQueue.onSubmittedWorkDone` or rejected when upload, encoding, submission,
or completion fails. `completed turns` advances only for acknowledgements; a
rejection is returned to the next resident dispatch as an execution error. Adapter admission and
`requestDevice` use the same required storage-buffer and workgroup limits.

## Runtime configuration

The product host uses provider and scheme `compute`:

```text
compute://<instance>/kernel/input/<name>
compute://<instance>/kernel/turn
compute://<instance>/kernel/backend
compute://<instance>/kernel/turns
compute://<instance>/kernel/dispatch-ms
compute://<instance>/kernel/fault-count
compute://<instance>/kernel/last-fault
```

`mech run` and `mech serve` always use the ordinary resident runtime.
`--backend auto|cpu|gpu|cpu-scalar|wgpu` overrides configured stable product
selection; it does not select an alternate application executor. Experimental
backend IDs may exist in feature-enabled registries, but normal mixed source
does not lower to their required kernel form.

## Validation

```text
cargo test -p mech-compute --all-features --locked
cargo test -p mech-gpu --features native,jit --locked
cargo test -p mech-wasm --features browser_project,browser_compute --locked
cargo check -p mech --features compute_backends_native --locked
```

The end-to-end particle application is under `examples/gpu-particles`.
Historical prototype notes and performance data live under
`docs/research/compute` and the separate
[benchmark repository](https://github.com/mech-lang/benchmarks/tree/main/benchmarks/archive/compute);
benchmarks are not correctness gates.

The general f64, map, collection and resource-inference regressions now live in
this crate and use local fixtures:

```sh
cargo test -p mech-gpu --locked --features native-build \
  --test native_fused_regressions --test native_map_regressions \
  --test native_sequence_admission --test native_feature_admission
```

The root CLI's native source build uses `cargo build -p mech --release --locked
--features cranelift_build`. Function-application and matrix conformance checks
are documented in
[`examples/function-application-prototype`](../../examples/function-application-prototype/README.md).
Recorded workload timings, compiler snapshots and optimization ledgers remain
in the benchmark repository.

The `mech-native-*` test tools retain legacy independent source lowering; they
are not the canonical AOT route. The public `mech build --backend cranelift`
adapter now uses maintained canonical source compilation or explicitly
source-unpaired `.mecb` decoding, then the same checked Object generator and
capability-secured resource-hosted shell. It does not fall back to the legacy
frontend or resident evaluator when lowering rejects a program. The default
`--backend resident`, `mech run`, and `mech serve` remain resident products.
The complete canonical k-nucleotide application is qualified below; broader
native coverage remains unfinished. The legacy tools are not a supported second
semantic authority. See the recorded
[`follow_up_roadmap`](https://github.com/mech-lang/benchmarks/blob/91f8a97a7f1af30b451a7864d68f767002505f0d/archive/compiler/mech-pre-911-bbd66acb9/source/docs/validation/checked-aot-workload-progress-v1.json)
for migration context; current implemented and pending scope is detailed below.

### Scalar native execution is a primary capability

Canonical native programs also admit F64 matrix transpose, matrix products,
elementwise arithmetic, scalar/row/column broadcasting, square root and real
power through
the maintained resident factories. Private factory witnesses select checked
library calls, retaining the existing shape contracts, finite admission and
atomic output publication. Scalar arithmetic keeps direct native instructions.
Packed F64 products borrow their canonical input banks and share the dense
resident product stream, preserving reduction order without a generic value
allocation or dispatch for each term. Other element kinds retain their existing
resident implementations.

F64 matrices can also cross tuple/record and closed FSM payload boundaries.
Nested comprehensions construct general rectangular horizontal blocks, including
empty axes. The managed boundary admits its permutation scratch before arranging
the final canonical row-major payload. Statically sized matrix generators with
irrefutable bindings retain exact comprehension cardinality; filters and
refutable patterns remain runtime-sized. Construction still checks actual
geometry before publication.

Bool, I64 and F64 matrices reuse private tuple and closed-enum frame lanes,
retaining their immutable packed owners across recursive calls and FSM steps.
Typed linear and coordinate reads return exact scalar words through the same
checked boundary as unsigned reads. Signed values retain all 64 bits, and
Boolean matrices use Boolean storage. Non-compound selected assignments share
packed snapshot construction; single-cell planning can prepay the identical
scan cost when it fits, with the original ordered denial path otherwise.
These paths keep finite admission, canonical publication and alias isolation.

The focused `canonical_artifact_matrix` test covers original/decoded artifacts,
Object emission, independent matrix shapes, broadcasting, coordinate access
and replacement, real power, restored factory images,
state transitions, triangular substitution, reduction order, empty dimensions,
shape and budget failures, recovery and factory-witness rejection.

`canonical_artifact_polybench` checks all 29,482 C live-outs for all thirty PolyBench/C
4.2.1 MINI ports, for both original and decoded artifacts, with finite policies
and Object emission. Its pinned reference data needs no C compiler or network
at test time. See `tests/fixtures/polybench/README.txt` for provenance and scope.

Efficient Bool, U64, I64 and F64 execution is part of the maintained native
backend's contract. This includes short invocations, where transport/setup
latency and allocations matter, as well as arithmetic throughput. Scalar kinds
and operator signatures have one authority in engine `native_scalar`; binder
witnesses remain private, and checked native instructions retain their error,
floating-point and resource semantics.

The existing efficient scalar entry must remain available until a scalar
specialization of canonical Program matches its correctness, latency and
allocation behavior. Its retirement requires optimized original/decoded
measurements and executable regression coverage. An interface's experimental
history is not grounds for accepting slower scalar execution. The intended
shared implementation keeps scalar transport specialized while reusing
canonical lowering, validation, instruction emission and resource accounting.

Resource-hosted checked-native execution shares one admission/commit pipeline. After
the runtime admits every original requirement and provider contract,
`prepare_hosted` executes the generated closed activation prefix and returns an
owning session before any provider read. The runtime then captures observations;
`resume_hosted_into` consumes that same session and transaction to run the fresh
turn with the original arena, finite limits and cumulative work account. Both
phases enter the same checked JIT or pinned Object CFG. The checkpoint is not
another evaluator, resident instance or permission source: the runtime alone
owns capture, effect staging and commit, and raw pure evaluation refuses
resource-bearing artifacts. Unsupported programs remain rejected. This entry
contract is not a claim that whole-benchmark qualification is complete.

### Canonical k-nucleotide performance

The [current measurements and pins](https://github.com/mech-lang/benchmarks/blob/91f8a97a7f1af30b451a7864d68f767002505f0d/archive/compiler/mech-pre-911-bbd66acb9/source/docs/validation/canonical-knucleotide-final-host-link-v1.json)
use the full Mech source, the same M1, inputs, finite policy and output oracles.
Twelve alternating pairs include startup, one secured round and report publication.

| Build | 10M bases | 125M bases | 125M peak RSS | Executable |
| --- | ---: | ---: | ---: | ---: |
| Published secured Mech, remeasured | 0.05715 s | 0.52576 s | 147.32 MB | 6.630 MB |
| Current secured Mech | 0.05616 s | 0.52518 s | 146.90 MB | 5.833 MB |

Final-binary-only fat LTO reduces the Rust host by 12.0%, with no observed
slowdown. Dependency profiles, speed optimization level and unwind behavior
remain unchanged. Paired median ratios are 0.99093/0.99902; the candidate wins
11/12 and 8/12 pairs. RSS is the median of three separate processes; MB is decimal.
The 0.0582-second 10M target and 200 MB RSS reference remain met.

Cranelift is the only native code generator for Mech programs. Rust compiles the host and libraries.
The existing capability/provider/transaction authority, finite accounts and
work policy remain unchanged. Fresh original/decoded builds at `dcf8091393`
produce identical executables and pass permission denials, launcher tests,
all nine tamper checks, exact restored-binary checks and full-input correctness.
A separate audit verifies 64 outputs and complete security reports. Local
validation and retained unchanged-package results are detailed in the linked record.

Startup artifact decoding and descriptor preparation still contribute to host
size. This is a desktop executable, not an ESP32 deployment profile.
The [previous measurements](https://github.com/mech-lang/benchmarks/blob/91f8a97a7f1af30b451a7864d68f767002505f0d/archive/compiler/mech-pre-911-bbd66acb9/source/docs/validation/canonical-knucleotide-capture-pages-v1.json)
retain the earlier Rust #7 results; Rust was not remeasured in this batch.
The [direct-I/O comparison](https://github.com/mech-lang/benchmarks/blob/91f8a97a7f1af30b451a7864d68f767002505f0d/archive/compiler/mech-pre-911-bbd66acb9/source/docs/validation/canonical-knucleotide-streaming-footprint-v1.json)
retains the distinct approximately 0.975-second Rust-backed Mech control.
Clean review and green CI remain required; PR909 stays draft and unmerged
pending user direction.

### Canonical native architecture and limits

The [canonical k-nucleotide source](tests/fixtures/native/knucleotide-idiomatic.mec)
expresses record selection, normalization, overlapping windows, histograms and
queries in Mech. General proofs optimize its canonical artifact into native
control, mapping, query and histogram loops; collection helpers project and
stage values, never interpret the Mech body. Private line views and selected
joins retain genuine owners without fabricating canonical matrices. Unicode or
escaping values keep ordinary canonical operations; an unsupported whole program
is rejected, not silently sent to another evaluator.

Generated launchers install the 27 maintained factories selected from the full
artifact closure, including cold/nested code. Missing private registration
evidence retains the complete catalog. Those same maintained declarations and
owner-specified build features supply both profiles; the factory profile is
packaging metadata, not execution or capability authority.

Generated standalone hosts enable `canonical-native-resources`, not
`resident-routing`. Both profiles share the original admission implementation;
the build/test frontend retains resident APIs. This packaging boundary removes
resident session state from the native host, not security checks or semantics.

The complete schema closure also selects existing core type features. Closed,
known-registration applications omit unused numeric converters; dynamic/reified
value schemas and unknown registrations retain complete conversion support.
Ordinary library defaults and canonical wire tags remain unchanged.

Native regions admit complete work and scratch before entry on one cumulative
account. Repeated-site binding caches retain bounded planning metadata, never
arguments or permissions; a miss must fund replacement before allocation. All
real owners and fresh payload facts remain checked. The ABI, typed IR, work policy
and actual selected semantics are pinned to each Object. Old policy receipts do
not qualify changed accounting.

The executable includes its host and libraries and runs without Rust installed.
Cranelift emits Mech code; Cargo currently compiles the generated Rust launcher.
Prebuilt host distribution is not implemented. Stateless native invocations do
not establish persistent-reactive or all-program coverage.

### Reproduce linked qualification

The secured gate is
`canonical_hosted_artifact`'s ignored test
`linked::complete_original_and_decoded_knucleotide_linked_processes_are_secured_and_pinned`.
It builds and runs both complete original/decoded canonical artifacts with
ordinary CLI providers and grants, checks exact small-fixture and empty output,
denials, post-commit delivery failure, generated-input mutation rejection and
the actual runtime-only dependency closure. By default it records no timing samples.
Object emission alone does not pass this gate.

The qualifier requires an exact committed clean checkout, the pinned toolchain
and offline dependencies, no ambient Cargo configuration, and an absolute
evidence directory that does not already exist. Keep generated projects, build
outputs and evidence outside the checkout; a fresh child of a temporary
directory works. Run it serially after correctness gates, or use the required
`canonical-hosted` job in the existing native-plan workflow:

```sh
MECH_CANONICAL_HOSTED_SOURCE_COMMIT="$(git rev-parse HEAD)" \
MECH_CANONICAL_HOSTED_EVIDENCE_DIR="$(mktemp -d)/hosted" \
CARGO_TARGET_DIR="$(mktemp -d)/target" \
CARGO_BUILD_JOBS=1 \
cargo +nightly-2026-03-03 test --locked --offline -p mech-stdlib -p mech-gpu \
  --no-default-features \
  --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native-program-host \
  --test canonical_hosted_artifact \
  linked::complete_original_and_decoded_knucleotide_linked_processes_are_secured_and_pinned \
  -- --ignored --exact --test-threads=1 --nocapture
```

These remain fresh stateless invocations, not persistent reactive applications.
Set `MECH_CANONICAL_HOSTED_PROFILE=release` to qualify the release Rust shell and
library code. The default is `debug`; other values are rejected. Both original
and decoded builds, including pin-mutation rejection and restored builds, use
the chosen profile. The receipt records the actual Cargo compiler profiles.
The checked Cranelift Object uses `opt_level=speed`; the Rust profile is a
separate setting. A release shell alone does not establish whole-program
optimization, full-size correctness or timing.

The explicitly opt-in `canonical-native-benchmark-policy` generator feature
adds `generate_linked_benchmark_program_application`, not another evaluator or
production CLI option. Its runtime-only executable requires a launch JSON
`benchmark_policy` of exactly `secured` or `trusted` and runs the same checked
Object, phased session, CLI providers, finite budgets and lifecycle in either
mode. Trusted mode bypasses capability-specific authorization decisions using
real live, in-scope, unlimited-use grant identities; subjects, revocation,
transaction scope and finite-use checks remain enforced. The experiment is not
a measurement of all safety overhead and is not safe to ship as a secured
production binary. No environment variable enables it in the production shell.
The required `canonical-policy` CI job tests actual original/decoded
same-binary controls and separately checks that the production binary rejects
both the benchmark JSON field and the legacy trusted environment bypass.
These controls alone are not full-input correctness or timing results.

That benchmark profile can use the same full-input or staged configuration
below, with a base launch containing the unchanged two grants and finite caps
but **no** `benchmark_policy` field. The driver freezes the common input,
oracle and base policy, then derives two immutable launch files differing only
in that field. Both original/decoded binaries must pass both modes' exact output,
report and native-accounting checks before any samples start. Timing alternates
policy order across rounds and reports each variant/policy separately. The
production entry still runs secured-only; it cannot select the comparison.
The required comparison CI uses release binaries and a four-process, zero-sample
small-fixture driver control, not a full-size benchmark or CI timing run.

The optional full-input phase uses those same two release executables after
all builds and pin-mutation/restoration checks finish. Add
`MECH_CANONICAL_HOSTED_PROFILE=release` and
`MECH_CANONICAL_HOSTED_FULL_INPUT_CONFIG=/absolute/full-input.json` to the
command above. With the configuration variable unset, there are no extra runs.
The configuration has this shape; replace every path and expected SHA256:

```json
{
  "schema": "mech.canonical-hosted-full-input-config.v1",
  "input": {"path": "/absolute/input.fasta", "sha256": "<64-lowercase-hex>"},
  "oracle": {"path": "/absolute/expected.stdout", "sha256": "<64-lowercase-hex>"},
  "launch": {"path": "/absolute/full.launch.json", "sha256": "<64-lowercase-hex>"},
  "deadline_seconds": 3600,
  "samples": 0
}
```

Paths must be absolute; hashes pin the exact bytes, not a benchmark-size label.
Use a separately declared finite scale launch policy: the same grants and
`max_ports` as the small gate, positive finite caps in every dimension, and
input/output acquisition caps covering the actual input/oracle bytes. The
driver does not raise small-gate caps or promise that the scale policy suffices.
It freezes byte-identical owned input/oracle/launch files and checks exact
stdout, empty stderr, route/revision/launch pins and completed shutdown for
both original and decoded programs. Actual denials are saved before failure.

`samples: 0` performs correctness only. For 1–20 samples per variant, also set
`MECH_CANONICAL_HOSTED_TIMING_SERIAL=1` and ensure no other build/test workload
overlaps timing. Both full correctness runs must pass first. Each process has
the explicit 1–3600-second deadline. Results live in
`full-input/full-input-result.json` inside the evidence directory, including
attempt/success counts if a later run fails.

To qualify several explicitly pinned sizes with the **same two already-built
release executables**, leave the single-config variable unset and instead set
`MECH_CANONICAL_HOSTED_STAGED_INPUT_CONFIG=/absolute/stages.json`:

```json
{
  "schema": "mech.canonical-hosted-staged-input-config.v1",
  "stages": [
    {"name": "medium", "configuration": {"path": "/absolute/medium.json", "sha256": "<64-lowercase-hex>"}},
    {"name": "large", "configuration": {"path": "/absolute/large.json", "sha256": "<64-lowercase-hex>"}},
    {"name": "full", "configuration": {"path": "/absolute/full.json", "sha256": "<64-lowercase-hex>"}}
  ]
}
```

Each referenced file uses the existing full-input configuration above, including
its own pinned input/oracle/finite launch, deadline and sample count. There must
be 1–3 stages with unique 1–32-character lowercase ASCII names (letters, digits,
`-`, `_`) and distinct absolute config paths, including resolved symlink targets.
All config bytes are pinned and parsed before the first process. Builds and pin
controls run once, not once per size. The two configuration variables are
mutually exclusive. Any nonzero sample count still requires
`MECH_CANONICAL_HOSTED_TIMING_SERIAL=1` and no overlapping build/test workload.

Stages run serially and stop on the first failed process, timeout or preflight
check; the driver never retries with larger caps. Both variants must pass that
stage's exact oracle qualification before its timing starts. Per-stage results
are saved under `staged-input/<name>/full-input-result.json`; aggregate
`staged-input/staged-input-result.json` retains actual attempts, confirmed/unknown
starts, successes and skipped stages even on partial failure. Earlier successful
samples do not make a partially failed staged run qualified. With neither
configuration variable set, no additional runs occur.

Integrity hashing and correctness runs deliberately warm filesystem caches.
Samples measure serial warm-cache, fresh-process wall time including CLI I/O
and report publication, excluding builds, hashing and parent validation—not
cold-cache or kernel time. This facility alone is not a full-size correctness
or timing result.

Persistent state, broader matrix/map/recursive operations, element-wise counts
and all-ten-program coverage remain separate work. The complete k-nucleotide
source is qualified at the two sizes recorded above; this does not qualify other
programs or future revisions. Release comparisons must identify the exact
source, input, execution route and finite policy. The production shell is
secured-only; legacy trusted-mode environment settings do not change its grants.

## Finite FP64 matrices and periodic grids

The compact compiler reads the selected `MatrixRequireFinite` operation
from the typed artifact. The [recipe](src/native_artifact/program/compact/recipes.rs)
requires matching FP64 layouts. An FP64 element type alone allows infinity
and NaN, and a product of two finite operands can overflow.

The [ordinary lowering](src/native_artifact/program/compact/numeric_matrices.rs)
validates the span and inspects the exponent of every element before
publishing the array alias. Exponent 2047 signals an arithmetic error.
The scan handles a final odd element separately. A later slice or scalar
read cannot exempt an element that the source requires checking.

For a straight-line sequence of pure maps, the
[grid planner](src/native_artifact/program/compact/grid_fusion.rs) can
replace intermediate arrays with values in registers. It establishes that
only the last array escapes, inputs are available at entry, and the
coordinate calculations implement periodic translations without unsigned
overflow. Runtime guards check the range, dimensions and spans. The current
schedule visits even cubes of side 4 through 2^18 with unit displacements.
Other shapes can use the ordinary map. A caller observing individual
allocations or source work retains the ordinary traversal.

The planner keys a reused value by its definition and displacement on
all three axes. Each sum keeps its original operands and rounding. Two
adjacent planes can therefore share an identical subexpression. The
[backward pass](src/native_artifact/program/compact/grid_fusion/checks.rs)
removes a check only when a later check covers all its cells. A periodic
translation visits every cell exactly once. Addition, subtraction and
multiplication propagate a nonfinite operand, including infinity times
zero, which produces NaN. A finite quotient can hide an infinite
denominator, so the proof stops at division. On a failed check the
compiler replays the original operations from the start of the private
region to recover the source error before any result becomes visible.

A separate [storage proof](src/native_artifact/program/compact/grid_fusion/reuse.rs)
can reuse a dead input. The runtime verifies that the current heap owns
the entire array exclusively and that every other input span is disjoint.
Before writing anything it checks an input magnitude bound derived through
every arithmetic operation. Bounds grow by one exponent for a sum or
difference and by the sum of exponents for a product. A bound above 1023
cannot establish finite FP64 results. If the proof or any guard fails, the
private-output traversal remains available.

A pointwise input can be overwritten immediately after its last read.
For shifted reads, four output planes suffice. One holds plane zero across
the seam, two alternate the pending odd plane, and one holds the current
even plane. After computing planes z and z+1, planes z-1 and z have no
remaining readers, except for plane zero. The last and first planes are
committed after the final pair. Scratch use grows with area.

The CPU loop uses adjacent FP64 lanes for interior pairs. Only the
first and last pairs can wrap in the fastest dimension. They use the
periodic address calculation. The code generator keeps each arithmetic
instruction close to its operands to reduce register spills.

## Filtered rows and grids

The [position analysis](src/native_artifact/program/compact/indexed/positions.rs)
follows both arms of a single condition in a range comprehension. It
tracks which bits of the unsigned cursor reach each intermediate. It can
prove division and remainder by powers of two, exact shifts, sums without
carries and conjunctions of equality tests. For one dynamic scale, the
compiler checks each possible power of two separately. Unsupported scales
retain the checked loop.

When the range starts at zero and covers complete periods, the fixed
bits of the predicate determine the exact number of selected positions.
Compression visits those positions in order. Expansion also requires
the source index to equal the ordinal of each selected position. The
other arm must write a constant. Both paths check the input shape before
reserving the exact output length and copy the FP64 bits unchanged.

A CPU grid followed by a filter can produce only the selected cells
when the full grid has no other use. The compiler checks the magnitude
bound on **all** inputs before skipping any cell. A failed bound returns
to complete evaluation, so even an overflow in a discarded cell remains
observable. The emitted metadata lists candidate scans in `indexed_scans`
and the exponent for a filtered grid in `compression_bound`. Runtime
guards still decide whether a candidate executes.

## Experimental FP64 Metal qualification

The [binary64 library](src/array_aot/metal/binary64.metal) implements
finite addition, subtraction, multiplication, division and square root,
rounding to nearest with ties to even. Division and square root use FP32
estimates to propose significand digits. Integer multiplication verifies
the full quotient or square and remainder before rounding. If the
estimate fails this check, the original bitwise algorithm runs. An
exponent of 2047 marks a failed operation. NaN payloads and general
IEEE exception handling are outside this finite profile.

* For a counted FP64 stream, pass `metal-f64` in place of `array` and omit
  the worker count. The compiler emits a trusted plan and shader from the
  same reduction and update instructions. Compile
  [MetalStream.swift](src/array_aot/metal/MetalStream.swift) with
  `swiftc -parse-as-library` and pass the path to `plan.json`. The host
  accepts the input frame on stdin and an optional second path for a JSON
  timing report. It measures encoding, execution and synchronization after
  pipeline compilation and buffer allocation. Only a complete, successful
  output frame reaches stdout. Rebuild both the driver and the Swift host
  when changing the plan or the shader argument layout.
* For compact programs, set `MECH_COMPACT_METAL_GRIDS=1` at compile time and
  link [MetalGrid.swift](src/array_aot/metal/MetalGrid.swift) for the
  `mech_metal_grid64` import. The compiler emits the verified maps as Metal
  kernels. CPU code retains control flow, other operations and ownership.
  This synchronous qualification bridge copies buffers, records dispatches
  and reports device failures. An arithmetic failure requests source replay.

For a CPU team, set `MECH_COMPACT_GRID_WORKERS` to an integer from 2 to 8
when compiling and link the matching compact runtime. The default is one
worker. On even cubes of side 64 or larger, eligible Cranelift functions
partition selected planes, complete rows or bands of the three-stage
stream. Every worker gets private scratch. Only an exclusive pointwise
input can be overwritten in parallel. Shifted reuse keeps its serial
window. A synchronous join combines exponent bounds and propagates a
failure from any partition. Smaller cubes use a single interval. The
heap records the peak team size and number of parallel visits.

The alternative `MECH_COMPACT_METAL_GRIDS=transfers` also moves proven
power-of-two filters and zero-filled expansions onto Metal. Each thread
writes one selected output or the eight phases of an expanded cube.
For regular stencils a thread processes up to 16 consecutive planes,
carrying common subexpressions across planes when the root check covers
all intermediate results. A separate status bit certifies when the
absolute values of every output are below 2³². Larger values retain the
ordinary bound scan. A pointwise update requires exclusive ownership,
disjoint peers and a complete bound proof before any write. The kernel
uses the destination binding for that read. Arithmetic replay is reserved
for untouched sources. Device failures propagate in every mode.

On macOS, a host may register `mech_metal_grid_allocate` and
`mech_metal_grid_release` with `Heap::share_grid_pages` for the lifetime
of its private scratch. The heap then retains up to eight mappings.
Requests no larger than a quarter of a shared buffer use separate
storage so the next large result can reuse the whole buffer.
When Metal allocations fit the device's recommended working set,
transfer-mode encoders declare retained buffers from the submitting
thread with `useResource`. This helps keep larger arrays resident while
smaller grids execute. The output buffer keeps its writable binding.
The declarations add no kernel arguments and do not extend allocation
lifetimes beyond the synchronous command.
The bridge binds a live subrange at its byte
offset, borrows whole aligned pages for the duration of a synchronous
command or stages a copy. The host still executes the source control
flow, the smallest grids, and ordered scalar reductions. The bridge
reports each dispatch as `metal-grid` with its side and device time and
each transfer-mode binding as `metal-domain` with its side and tag.
Tags 2, 3, 4 and 5 indicate a regular stencil, selection, expansion and
pointwise update respectively. Rebuild the compiler and bridge together.

The [stream emitter](src/fused_f64/tile/metal.rs) normally assigns a
destination to one thread and carries its ordered sum across bounded
stripes. If the [exchange proof](src/fused_f64/tile/pairs.rs) succeeds,
the compiler can share one interaction across both destinations. The
[paired kernels](src/fused_f64/tile/pairs.metal) process block pairs
`p <= q` in increasing order of `p + q`. Each block participates at
most once per wave. For fixed `p`, its partners therefore arrive in
source order. Inside each block the reduction walks the source indices
in order, negating reverse terms. A finite sum starting at positive zero
cannot observe a change in the sign of a zero term.

The diagonal checks each row magnitude and bitwise equality of the
weights on every snapshot. A failed premise discards all unpublished
work and restarts the ordinary GPU fold on the original frame. Allocation
failure for the optional term buffer also selects that fold. The plan
charges at most 128 MiB for this buffer in addition to both snapshots
and the fault word. The host limits each submission to 512 dispatches
and 2²⁴ pair visits. It applies the CPU stream's total work limit.

From the repository root, with both qualification examples built, run

```sh
driver=target/release/examples/polybench_qualification
python3 scripts/test-compact-finite.py "$driver"
python3 scripts/test-compact-grid.py "$driver" --metal
swift scripts/test-metal-binary64.swift hosts/gpu/src/array_aot/metal/binary64.metal
python3 scripts/test-metal-stream.py target/release/examples/fused_qualification
```

For CPU-only checks omit `--metal` and the two Metal tests.

## Experimental FP32 Metal arrays

With the CPU array driver build below, run
`fused_qualification SOURCE.mec DIR metal SHAPES_JSON` to produce a
`plan.json` with tensor operations, Metal shading language source, buffer
bindings and launch dimensions. On macOS, run
`python3 scripts/test-metal-array.py target/release/examples/fused_qualification`
for independent rectangular tests on a Metal device.

The [shared row graph](src/array_aot/rows.rs) follows the generator index
and validates each logical matrix against its schema before choosing a
physical layout. It uses `shape_for_resolved_extents` to check constants,
repeated parameters and bounds. A mapped operation may read a shared
right-hand matrix, but it cannot transpose or fold across the generator
axis. In-place updates may consume a reduction only when that reduction
reads the same register. A comparison that widens a value has to select
an existing element and preserve the original seed, predicate and exit.

The [product solver](src/array_aot/grid.rs) specializes a Draft 16
signature for `(m·r, k·s) × (k·s, n·t)`. Both inputs have to agree on
the contracted axis. A unit tile gives the logical result shape. Using
the requested tile extents `m, k, n` gives the exact grid `(r, t)`.
The backend accepts only integral, fixed witnesses that reconstruct
both arguments without conversion. If a valid product cannot use a full
tile, the CPU handles tails and Metal can use separate operations.
The FP32, fused and PolyBench drivers use the same
[source frontend](examples/qualification/mod.rs). When a document needs
a type environment, the frontend checks and links it against the runtime
catalog before generating the artifact. A type error ends compilation.
Plain array programs use the canonical catalog directly. The product solver
checks concrete extents when it specializes the artifact.

### Finite intermediate results

The canonical frontend adds `core/require-finite` to arithmetic results.
The [range analysis](src/array_aot/bounds.rs) computes a conservative
absolute bound for each intermediate, including partial dot products and
sums. Each bound is a power of two. For at most 2²⁰ terms, the standard
FP32 rounding factor for a product and an ordered sum is less than two.
With both factors at most 2³² in magnitude, every dot product fits below
2⁸⁵ and subtracting an element of its row fits below 2⁸⁶.

A second fact records whether a row contains an actual zero or one.
Subtracting a selected maximum gives a nonpositive row containing zero.
Its exponential lies in [0, 1] and contains one, so every prefix sum
is finite and the final sum is at least one. Sine can erase this witness.
A division after such a map needs a fresh proof or a check.

When the proof succeeds, the CPU scans both packed inputs after the
barrier. Metal checks the two device buffers in a separate dispatch.
A failed bound selects the fully checked version. It does not reject a
valid, unusually large input. Both versions check the final product
because the last matrix has no magnitude bound. Every invocation checks
the actual data, even if a previous invocation used the same buffers.
The checked streaming shader compares each lane's minimum with the final
maximum, since a negative overflow can disappear under exponentiation.

The [streaming schedule](src/array_aot/metal/stream.rs) tracks how each
operation changes a previous stripe. If a maximum increases from `p` to
`q`, subtraction adds `p - q` to every old term. Exponentiation turns that
change into a common nonnegative multiplier `exp(p - q)`. A subsequent
square root takes the square root of the multiplier. Linear accumulators
can absorb the same multiplier for every column and for the sum.
An unresolved additive shift, a cosine applied after rescaling, or a
denominator without evidence of a positive sum prevents this fusion.
The maximum contributes a unit term after exponentiation, and square
roots preserve that evidence. These rules assume the finite fast FP32
contract below. They do not prove IEEE bitwise equality.

The [kernel](src/array_aot/metal/contract.metal)
keeps partial products in SIMD matrix fragments. Four SIMD groups share
a stripe of 32 terms. Register and threadgroup memory budgets determine
rows per group and whether a second panel is cached. No full intermediate
matrix is allocated. Incompatible maps or partial tiles use [separate
kernels](src/array_aot/metal/elementary.rs) within a 512 MiB scratch budget.

Compile [MetalArray.swift](src/array_aot/metal/MetalArray.swift) with a
macOS host. Give `MetalArray` a trusted compiler output directory, named
row-major FP32 Metal buffers, a scalar row count and a disjoint output.
The count must match the leading output extent. The executor validates
sizes and uses Metal to build pipelines from the emitted shaders. Streaming
requires 32-lane Apple family 7 SIMD matrices and checks the row layout on
the device before executing. Use `let validate = try program.encodeChecked(cb)`,
commit and wait for the command buffer, then call `try validate()` before
reading the result. The status buffer belongs to one submission. Discard
the output on failure.

This opt-in profile allows reassociation, fused arithmetic, changes in
signed zeros and fast transcendental functions. It is intended for data
where inputs, intermediate calculations and results remain finite, divisors
are nonzero and the application can check FP32 error. It does not guarantee
bitwise CPU agreement. Normal CPU compilation, checked resident execution
and WGSL admission are unchanged.

## Experimental CPU array schedules

With `canonical-native-program`, `ComputeLowerer::aot_array` takes an ordinary
pure `ProgramArtifact`, a map from matrix input names to concrete shapes,
and a worker count. It returns a buffer layout and a set of linkable native
objects. The compiler follows operand identities and lexical bindings in
the artifact. It accepts two families of row comprehensions.

* A decreasing FP64 recurrence over two matrices with a mapped sum over
  all source rows. Each destination sees the original source order.
  Workers reuse their team for the whole call. A barrier separates snapshots.
  The source field, scalar broadcast, initializer and pointwise updates
  come from the graph. The first carrier has at most eight columns.
* Two FP32 matrix products with zero or more maps and broadcasts of
  ordered row reductions. The graph determines their sequence. Each map
  visits the panel in place. Each reduction reads the preceding row
  before the next update writes it. Only eight rows of the intermediate
  per worker need storage. Products use the existing batched FP32
  multiply-add contract.

The standalone qualification entries for FP64 turns, observers and
streams return 0 on success, 1 for an invalid stream extent or 2 for a
nonfinite intermediate. The guarded values stay live through scheduling.
A failing worker finishes its team barriers before reporting failure.
The standalone packed FP32 product returns a nonzero status before
writing a failed tile. The standalone scalar row entry returns NaN on
a failed predicate. Callers must discard any mapped prefix on failure.

A streamed sum can share a term if swapping its source and destination
rows negates the term. The [proof](src/fused_f64/tile/pairs.rs) tracks
how each instruction changes under this exchange, including the sign
of products and quotients. It computes conservative FP64 intervals to
exclude nonfinite intermediates, unsafe square roots, zero divisors
and overflow of the ordered sum. Signed zeros can differ only where
adding either zero to a fold starting at +0 has the same result under
round-to-nearest. Generated code reuses the lowered arithmetic in order.

The checks apply across the supported stream widths. Each worker checks
the same immutable snapshot for bit-identical bounded weights and bounded
row values. If either the proof or a runtime check fails, the ordinary
stream still computes both directions. A short stream or incomplete
tile also uses the ordinary path.

The paired path advances through the upper triangle in blocks. Each
worker waits for the preceding block row to finish a column before
updating that column. Progress counters in scratch order these handoffs.
Independent SIMD lanes and a two-by-two transpose let both destinations
accumulate in source order. The extra scratch holds one sum per component
and one padded counter per worker.

When the first FP32 product has complete 8 × 8 tiles, its column-major
output is already packed for the second product. Each worker keeps one
panel. Two four-lane vectors track eight rows, each visiting columns in
source order. Comparisons select the original bits on ties, and the unary
map uses the same scalar math library calls. Row or column tails in the
first product retain the scalar row schedule. The second product can
still have a partial output tile. On little-endian AArch64 each complete
group of four right-hand values uses one load with lane broadcasts.

The planner checks the complete recurrence or row chain, including
selection and exit arms, and rejects unsupported graphs. It admits pure
operations with no retained state, external requirements, integrity constraints
or mixed-placement regions. This standalone qualification entry returns one
result per call. There is no resident publication or GPU dispatch.

Build and test from the workspace root.

```sh
cargo build --locked --release -p mech-gpu --no-default-features \
  --features canonical-native-program --example fused_qualification
driver=target/release/examples/fused_qualification
python3 scripts/test-array-aot.py "$driver"
python3 scripts/test-packed-f32.py "$driver"
python3 scripts/test-fused-stream.py "$driver"
```

Invoke `fused_qualification SOURCE.mec DIR array SHAPES_JSON WORKERS` on a
64-bit little-endian host. For instance, the shape map for two inputs
can be `'{"points":[19,2],"weights":[19,1]}'`. Scalar arguments stay in
the input frame. The command writes the objects and a single generic
[runner](src/array_aot/runner.rs) to DIR and prints JSON with the layout
and object stems. Link the listed objects with the runner using one
`-C link-arg=FILE.o` per object. Use the object list from this compilation
to avoid accidentally linking stale objects from a reused directory.

The exported `mech_array` takes disjoint input, output and zeroed scratch
buffers with their byte lengths, a zero-based worker index, worker count
and a shared barrier pointer. Use the returned input offsets and row-major
geometry. Launch the entire team with identical buffers and exactly one
call per index. The entry checks lengths, counts and iteration limits
before stores. Read the output after all workers return zero. Compilation
and linking are separate from runner timings. Allocation, dispatch, packing,
kernel execution, synchronization and output assembly are included.

### Compact indexed scans

The compact native backend can hoist fixed FP64 row reads and arithmetic
from a stable index filter, a score-based choice of index, or a pair of
lexicographic extrema. The emitted metadata lists each proved loop under
`indexed_scans`. The compiler checks the complete selection recurrence,
including ties. It leaves allocation and exceptional reads to the ordinary
checked path. Filtering writes only to a unique builder's spare capacity.
The fast path is disabled when source work is observed.

For lexicographic extrema the compiler derives the primary and secondary
columns from both comparisons and checks the physical stride. A strictly
interior primary value leaves both winners unchanged. Ties and unordered
keys follow the full comparison. For indexed reductions, four scores can
be compared against the incoming winner independently. A possible update
still runs the original fold in order. A range filter proves the whole
one-based interval before walking rows directly. Indirect filters and
reductions can prefetch sparse rows, with independent bounds checks on
the actual reads. The lookahead distance and density threshold affect
scheduling only.

A single counted recurrence can express several independent filters
and ordered selections. The compiler symbolically checks all combinations
of up to four comparisons, including the unchanged fields on each path.
It requires a common index stream and identical row arithmetic across
paths. Conditional appends must preserve the selected index. Each index
and score pair must follow the same comparison. The generated loop
evaluates each row once and advances only while every destination has
spare capacity and unique ownership. The original code handles growth,
aliasing, checked errors, unsupported transitions and the exit branch.
The compiler records these combined scans as `indexed-batch`.

Run `python3 scripts/test-indexed-scans.py target/release/examples/polybench_qualification`
to check both original and decoded objects, including failed guards.
