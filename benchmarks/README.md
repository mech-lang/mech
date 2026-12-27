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
From the Mech repository root, build and test the qualification driver with

```sh
cargo build --locked --release -p mech-gpu --no-default-features \
  --features canonical-native-program --example polybench_qualification
cargo test --locked --release -p mech-gpu --no-default-features \
  --features canonical-native-program --example polybench_qualification
```

The driver takes `SOURCE.mec INPUTS.json SAMPLES [MODE]`. With no mode it
keeps the PolyBench cache walk. Two opt-in modes support this study.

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
