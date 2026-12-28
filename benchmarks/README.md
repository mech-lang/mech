# Benchmarks

Benchmark programs, timing evidence, optimization history, and the chart now live
in [mech-lang/benchmarks](https://github.com/mech-lang/benchmarks). The extraction
preserves every historical benchmark tree and records the original Mech commit
IDs in its [migration map](https://github.com/mech-lang/benchmarks/blob/main/migration/commit-map.tsv).

The [published explorer](https://mech-lang.org/benchmarks/) continues at the same
address. Compiler regression tests remain in this repository under `hosts/gpu/tests`
and `src/engine/src/native_sequence`. New benchmark results belong in the benchmark
repository.

## Parallel functional arrays

Use the matching `codex/parallel-array-languages` branch of
[mech-lang/benchmarks](https://github.com/mech-lang/benchmarks) for the
programs, references and runner in `experiments/mech/parallel-arrays-v1/`.
The compiler baseline is `a000f9ebf9`, the parent of the first Draft 16 change.
Run these commands from the Mech repository root to build and check both
qualification drivers.

```sh
cargo build --locked --release -p mech-gpu --no-default-features \
  --features canonical-native-program --example polybench_qualification --example fused_qualification
cargo test --locked --release -p mech-gpu --no-default-features \
  --features canonical-native-program --example polybench_qualification
driver=target/release/examples/fused_qualification
python3 scripts/test-array-aot.py "$driver"
python3 scripts/test-packed-f32.py "$driver"
python3 scripts/test-fused-stream.py "$driver"
```

The benchmark repository's `optimized.py` uses the
[standalone CPU array compiler](../hosts/gpu/README.md#experimental-cpu-array-schedules)
in `fused_qualification` for the original `nbody.mec` and `attention-f32.mec`.
The compiler derives the schedule from the program and input shapes for
the requested worker count. The shared runner times the call including
allocation, packing, synchronization and result assembly. This path
publishes one result per call. Resident execution and GPU admission
are separate checks.

The `polybench_qualification` driver takes `SOURCE.mec INPUTS.json SAMPLES [MODE]`.
Its default mode keeps the PolyBench cache walk. Two opt-in modes support
this study.

* `verified-warm` compiles once with Cranelift, makes one untimed call and
  times subsequent checked calls on the same inputs. After each sample it
  checks the last output's resolved dimensions and canonical value against
  the untimed result. The runner separately checks that result against a
  reference implementation.
* `resident-check` requires zero samples. It activates a resident instance,
  prepares and publishes one turn, and returns its final output. Only that
  instance receives the qualification driver's compute and comparison
  allowances of 10¹⁵ each. The ordinary `resident-reference` mode retains
  the runtime defaults.

Both modes report the element type and shape. Scalars have a null shape.
The examples use round-trip JSON parsing to preserve double-precision inputs.

### Compact FP64 range maps

The MultiGrid CPU comparison uses `polybench_qualification` in
`emit-compact=PATH` mode. The object metadata lists `range_run_maps`
when the compiler emits two-lane code for flat array reads. Each record
identifies the source loop header, body step count, read count and lane
count. The optional `periodic_dimensions` field identifies a square or
cube traversal. The `pointwise` and `reuse` flags indicate a fused matrix
consumer and eligibility for storage reuse. Runtime guards decide which
path runs.

For an immutable input and a fresh private result, Cranelift checks the
first element of a run and stops the run before a wrap, branch change,
integer overflow or out-of-bounds read. A pair of overlapping windows can
reuse the previous vector after checking their address difference. The
emitter keeps the scalar order of floating-point operations in every lane.
A failed check or nonfinite result discards the private output and replays
the original loop. Caller workspaces keep source allocation order.

For periodic stencils, the compiler proves that each array read has the
same relative offset throughout the grid, including the corners. It
follows the source branches symbolically in each of 9 or 27 regions and
checks that they all evaluate the same floating-point expression. A
complete square or cube with an even side from 4 through 2¹⁸ can use
the row loop. It computes the neighboring row addresses once, reuses
adjacent pairs and wraps the last pair back to the first column. Other
extents retain the ordinary checked runs.

In a cube, the compiler can also reuse expressions across adjacent
planes. It matches the input array, in-plane offsets and ordered tree of
FP64 operations. It considers expressions with copies on both neighboring
planes. For each candidate it counts the operations that would disappear
from the live result, including any work needed to save the next value.
It keeps up to two candidates, each saving at least three operations per
pair. It never changes the grouping of the arithmetic.

A band of rows moves through the planes with two alternating buffers per
expression. The first two planes in each band or depth tile run the full
calculation. Subsequent planes read the saved pairs before overwriting
them. The buffers share a 64 KiB stack reservation in the outlined map.
If four rows per buffer would exceed that budget, the map runs its
ordinary periodic loop. The `shared_expressions`, `saved_vector_ops` and
`rolling_scratch_bytes` fields describe this schedule. Saved operations
are per steady-state SIMD pair. The map's `code_bytes` and `stack_bytes`
include the generated paths and the complete frame respectively.

A fused chain of periodic maps can carry pairs in registers. With a
two-column step, the previous right pair supplies the next left pair.
The inner lanes of those two pairs supply the current pair. The emitter
caps this at twelve carried pairs to limit register pressure. Private
outputs accumulate failure flags across a row before publishing any
results. Reuse and filtering first scan every input exponent, including
cells a filter would omit. The scan conservatively declines at the
magnitude limit and leaves the original checked computation available.

Repeated expressions at the same row and column in adjacent planes
can use the same row bands as standalone maps. The compiler counts the
remaining operations after cutting the graph at stored expressions,
including the work to update them. It requires six saved vector operations
per output pair. Each band starts with two complete planes. The two banks
then rotate after each plane. Wide rows keep the ordinary traversal.
A shifted in-place write still requires the four-plane window. The
`strips` and `reuse_strips` entries report code and stack bytes for the
private and in-place loops, including the 64 KiB scratch area.

When a proved position mask selects one parity on each of three axes,
the CPU can compute two selected outputs together. The mask and selected
values must agree with the runtime side and cover complete periods.
The `compression_phase` metadata records the three residues. In the other
direction, an `expanded-grid` plan traces each of the eight output
coordinates to a compact input or a positive-zero fill. It can follow
named fields through a private, owner-free pack and exact scalar
projections using their typed offsets. It checks the signs and magnitudes
of scalar inputs before folding products with positive zero. It retains
additions involving a possible negative zero and the original operand
order. Only the output needs full-size storage.

When periodic maps read an unmodified input at the current cell, they
can share an 8,200-byte directory for the duration of the call. This
also applies to a fused chain inside a loop. Every access to the input
in that chain must be at the output coordinate. The input must be an
immutable port with no local redefinition. A shifted read or a write
back to that port precludes this substitution.
The generated loop compares each newly reached 128 KiB block with the
first block using integer vector operations. A mismatch at any byte
keeps the original block. Only complete rows inside a matching block
can read from the first block. The directory covers up to 1 GiB and
leaves any suffix on the ordinary path. The optional `repeated_input`
field gives the matrix index within a standalone map. Within
`grid_fusion` it identifies the immutable input by its value ID.
No assumption about input values or numerical tolerance is required.
The directory is reset on each call.

A sole immediate addition, subtraction or multiplication of equal-sized
rows can run inside the map. A periodic traversal may write its answer
over the other operand if that operand is an exclusive last use with the
right capacity and disjoint from every map input. The loop validates all
indices before writing. In this case it recomputes exceptional pairs in
scalar order before either store, since a full replay would need the
original operand.

In closed computations returning scalars, the compiler can also retain
an internal contiguous FP64 subrow instead of copying its cells. Repeated
horizontal concatenations can reserve a prefix up to a quarter of the
new row length, capped at 64 MiB. A later prepend can write there only
when the backing is exclusive and the prefix is large enough. Live aliases
keep their original words. The owner retains the full allocation for
accounting and release. The `internal_row_views` report lists eligible
sites. Caller workspaces and entries with mutating array operations keep
the original storage path.

On macOS, an invocation that borrows owner storage can reuse retired
spans of large uninitialized word arrays. It prefers an exact fit, then
splits the largest available mapping first. Worker heaps and zero-filled
requests keep their original allocation paths. Peak logical payload in
the report excludes unused spans, runtime metadata and host input.

Run the focused compiler and allocator tests from the repository root.

```sh
cargo test --locked --release -p mech-gpu --no-default-features \
  --features canonical-native-program --lib -- compact_range_runs compact_large_scratch
```

## Archived campaigns

The compression records from [Mech PR #973](https://github.com/mech-lang/mech/pull/973)
are preserved in the [benchmarks archive](https://github.com/mech-lang/benchmarks/blob/4fb50f3879599b4a799e85a73fa39eccd8706e2c/archive/compiler/mech-pr-973-9087b1f077/)
and its [pinned payload release](https://github.com/mech-lang/benchmarks/releases/tag/mech-pr-973-evidence-9087b1f077).
The archive manifest records every original path, Git blob, SHA-256 and byte count.
Maintained regression inputs live under `hosts/gpu/tests/fixtures/native/`;
correctness tests do not download benchmark records.

The follow-up records from [PR #993](https://github.com/mech-lang/mech/pull/993)
and [PR #995](https://github.com/mech-lang/mech/pull/995) are preserved in
[benchmarks PR #10](https://github.com/mech-lang/benchmarks/pull/10), with
[pinned payloads](https://github.com/mech-lang/benchmarks/releases/tag/mech-pr-993-995-evidence-20261121).
Their manifests preserve original paths, Git blobs, SHA-256 and byte counts.
Qualification policy tests now belong to the benchmarks correctness workflow.
Compiler regression inputs remain local under `hosts/gpu/tests/fixtures/native/`.

PR #995 retains a byte-identical compact compiler regression program at
`hosts/gpu/tests/fixtures/native/compact-compiler-regression.mec`. The archive
also preserves its final parser-repair and complete-build checkpoint.
