# Building a closed numeric executable

Build the CLI with `cargo build --release -p mech --features cranelift_build --bin mech`.
The compact backend requires a supported native host, a system linker and
`rustc` with Rust 2024 support. It accepts a closed numeric Mech program
with named inputs. Normal `mech build` retains resident execution.

For example, put this expression in `project.mec`.

```mech
a := A<[f64]>
a' ** (a ** x<[f64]>)
```

Save the input dimensions as `project.mcfg`.

```mech
config := {build: {matrix-shapes: {
  A: [2 3]
  x: [3 1]
}}}
```

```sh
mech --config project.mcfg build --backend compact --profile release --keep-project --out project project.mec
printf 'A 2 3 1 2 3 4 5 6\nx 3 1 1 0 0\n' > values.txt
./project values.txt
```

The result is `3 1 17 22 27`. A fully typed program can instead use
`A<[f64]:2,3>` and `x<[f64]:3,1>` with `mech --no-config build`.
Configured sizes must satisfy the declared types. Sizes specialize the
layout, and do not supply any input values.

## Contract

* Each input occurs once on its own line. Supply the source name followed
  by a scalar (F64, U64 or I64), or the name, row count, column count and
  row-major F64 cells. Dimensions must be positive, fit the native address
  space and match the build. Unknown names, bad shapes, missing cells,
  duplicate inputs and extra cells fail before the native call.
* The executable borrows immutable input slices for one invocation.
  Runtime memory includes the inputs, call packets, private owner storage,
  the generated frame and any dynamic payloads for temporaries and results.
  The invocation heap stays alive until results have been consumed. Each
  returned scalar or matrix occupies one line, in product field order.
  Native failures report status and origin and cause a nonzero exit.
* Only the numeric subset admitted by the compact compiler is supported.
  The backend has no capabilities, managed services or fallback. It
  rejects managed configuration, unsupported programs and cross-compilation.
  Keep using resident or hosted execution for programs needing those services.
* `--native-compile-limits limits.json` supplies the canonical
  [NativeCompileLimits](../../hosts/gpu/src/native_artifact/compiler/mod.rs).
  The limits cover individual definition tables, nodes, input and output
  counts, code and stack sizes. They do not cap total compilation memory
  or the dynamic invocation heap. `--keep-project` preserves the generated
  Rust host, layout, object, metadata and runtime beside the executable.
* `./project values.txt entry` measures one native entry after binding.
  `./project values.txt whole` includes binding, creation and reclamation
  of the invocation heap and the output packet. Both perform an untimed
  warm call. Optional final argument `CACHE_BYTES` requests a cache walk
  before measurement. File parsing, output formatting and validation are
  outside the timer. Timing goes to standard error, values to standard output.
