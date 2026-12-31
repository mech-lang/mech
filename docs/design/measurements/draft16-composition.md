# Draft 16 composition probes

The starting worktree was clean at `56b8a87986344b2c96b02df2295b826a8613b546`.
It matched the reviewed revision. The first probe run used that revision
with the test harness added. The second ran on the same Apple M3 with
the changes through retained storage and generic row lowering. The
[production tests](../../../src/runtime/tests/support/draft16_parity.rs)
carry the expectations forward, including additional controls.

## Reading the results

Each row records six requests per revision. The columns group source,
direct artifact loading and encoded then decoded bytecode. Each request
used a new runtime with `Optimizations::NONE` or `Optimizations::ALL`.
The two modes agreed for every entry in this table. A compilation failure
stops an artifact request before encoding or execution. The table reports
the rejection at that phase. A tick in the input ran once. Binary32
results use raw bits. The probes print stored magnitudes. The expected
column identifies the intended units, which the semantic key tests check
separately.

| Case | Expected | Before source | Before artifact | Before bytes | After source | After artifact | After bytes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [P00](#p00) | 30.48 m | 100.0 | 100.0 | 100.0 | 30.48 | 30.48 | 30.48 |
| [P01](#p01) | 30.48 m | 30.48 | 30.48 | 30.48 | 30.48 | 30.48 | 30.48 |
| [P02](#p02) | 100 m | 100.0 | 100.0 | 100.0 | 100.0 | 100.0 | 100.0 |
| [P03](#p03) | 1 m (f32) | 0x00000000 | 0x00000000 | 0x00000000 | 0x3f800000 | 0x3f800000 | 0x3f800000 |
| [P04](#p04) | 1 m (f32) | compile · unsupported | compile · unsupported | compile · unsupported | 0x3f800000 | 0x3f800000 | 0x3f800000 |
| [P05](#p05) | 9007199254740993, 0 | 9007199254740992, 0 | 9007199254740992, 0 | 9007199254740992, 0 | 9007199254740993, 0 | 9007199254740993, 0 | 9007199254740993, 0 |
| [P06](#p06) | 9007199254740993, 0 | 9007199254740993, 0 | 9007199254740993, 0 | 9007199254740993, 0 | 9007199254740993, 0 | 9007199254740993, 0 | 9007199254740993, 0 |
| [P07](#p07) | 5u32 | 4 | 4 | 4 | 5 | 5 | 5 |
| [P08](#p08) | 5u32 | 5 | 5 | 5 | 5 | 5 | 5 |
| [P09](#p09) | 5u32 | 5 | 5 | 5 | 5 | 5 | 5 |
| [P10](#p10) | 2u32 | 2 | 2 | 2 | 2 | 2 | 2 |
| [P11](#p11) | reject fraction | present 2 | present 2 | present 2 | compile · fractional | compile · fractional | compile · fractional |
| [P12](#p12) | 0x3f800001, 0 | 0x3f800000, 0x00000000 | 0x3f800000, 0x00000000 | 0x3f800000, 0x00000000 | 0x3f800001, 0x00000000 | 0x3f800001, 0x00000000 | 0x3f800001, 0x00000000 |
| [P13](#p13) | 0, 0x3f800001 | 0x00000000, 0x3f800000 | 0x00000000, 0x3f800000 | 0x00000000, 0x3f800000 | 0x00000000, 0x3f800001 | 0x00000000, 0x3f800001 | 0x00000000, 0x3f800001 |
| [P14](#p14) | reject value | map · truncated | map · truncated | map · truncated | activation · arithmetic | activation · arithmetic | activation · arithmetic |
| [P15](#p15) | reject key | map · truncated | map · truncated | map · truncated | activation · arithmetic | activation · arithmetic | activation · arithmetic |
| [P16](#p16) | 1→2, 2→3 | map · 1→2, 2→3 | map · 1→2, 2→3 | map · 1→2, 2→3 | map · 1→2, 2→3 | map · 1→2, 2→3 | map · 1→2, 2→3 |
| [P17](#p17) | 100 m | compile · unsupported | compile · unsupported | compile · unsupported | 100.0 | 100.0 | 100.0 |
| [P18](#p18) | 100 m, 3 s | compile · unsupported | compile · unsupported | compile · unsupported | 100.0, 3.0 | 100.0, 3.0 | 100.0, 3.0 |
| [P19](#p19) | 16777216 m | 16777217.0 | 16777217.0 | 16777217.0 | 16777216.0 | 16777216.0 | 16777216.0 |
| [P20](#p20) | 1 m | compile · unsupported | compile · unsupported | compile · unsupported | 1 | 1 | 1 |
| [P21](#p21) | 0 m | compile · unsupported | compile · unsupported | compile · unsupported | 0 | 0 | 0 |
| [P22](#p22) | 4u32 | 4 | 4 | 4 | 4 | 4 | 4 |
| [P23](#p23) | 5u32 | 5 | 5 | 5 | 5 | 5 | 5 |
| [P24](#p24) | 2u32 | 2 | 2 | 2 | 2 | 2 | 2 |
| [P25](#p25) | 2u32 | 2 | 2 | 2 | 2 | 2 | 2 |
| [P26](#p26) | 9007199254740993, 0 | 9007199254740993, 0 | 9007199254740993, 0 | 9007199254740993, 0 | 9007199254740993, 0 | 9007199254740993, 0 | 9007199254740993, 0 |
| [P27](#p27) | 102 m | compile · unsupported | compile · unsupported | compile · unsupported | 102.0 | 102.0 | 102.0 |
| [P28](#p28) | reject dimension | compile · dimension | compile · dimension | compile · dimension | compile · dimension | compile · dimension | compile · dimension |
| [P29](#p29) | present 2 | present 2 | present 2 | present 2 | present 2 | present 2 | present 2 |
| [P30](#p30) | absent | absent | absent | absent | absent | absent | absent |
| [P31](#p31) | 9007199254740993, 0 | 9007199254740992, 0 | 9007199254740992, 0 | 9007199254740992, 0 | 9007199254740993, 0 | 9007199254740993, 0 | 9007199254740993, 0 |
| [P32](#p32) | reject index | step · invalid index | step · invalid index | step · invalid index | step · invalid index | step · invalid index | step · invalid index |
| [P33](#p33) | [1, 0] m (f32) | compile · unsupported | compile · unsupported | compile · unsupported | 0x3f800000, 0x00000000 | 0x3f800000, 0x00000000 | 0x3f800000, 0x00000000 |
| [P34](#p34) | reject dimension | compile · dimension | compile · dimension | compile · dimension | compile · dimension | compile · dimension | compile · dimension |

## Providers and state

The [writer suite](../../../src/runtime/tests/support/writer_parity.rs)
checks the failed prefix before retrying. The old graph staged one intent
in both orders. With ordered activation blocks the send followed by an
odd division stages one intent. Reversing them stages zero. Both retain
5 m, leave the original delivery intact and admit a later divisor of 1.
The original silent-only limited client failed compilation. Its current
graph retains the inactive provider requirement and needs the grant even
when the selected implementation sends nothing.

The [coordinator tests](../../../src/runtime/src/runtime/program/tests/writer_capacity.rs)
set limits below the public default. A single call with two eligible senders
fits one record. Eight calls fit eight, and seven records cause admission
failure. Independent selectors and multiple sends under a single guard
still need separate records. These tests exercise the new limit injection.
The previous head did not run this low-limit fixture.

## Execution evidence

The last code change is `834e578ccf7f76fd2d37560be92e080abebadd6f`.
This record covers local runs on an Apple M3. The engine and sensor
checks ran before the CLI-only fix. The runtime and GPU conformance
runs include the expanded writer checks from `938d3cf6b0`. The CLI was
rebuilt with the standalone entry change at `db018fd8d4`. The final
change selects allocation imports for the core-only `no_std` build.
Core tests ran again after that change. Production engine and runtime
code stayed fixed during qualification. The engine and core used separate
Cargo invocations to keep the compiler-only feature set isolated.
A replay here is a conformance check with one paired sample per cell.
The [earlier multi-sample experiments](gps-imu-graph.md) report timings.

| Check | Passing results |
| --- | --- |
| Syntax unit and focused syntax integration | 555 and 48 |
| Core unit | 474 |
| Core with `no_std` | Passed. The same check on `56b8a87986` failed with nine errors originating in the composite snapshot imports. |
| Engine compiler-only unit, canonical source semantics and memory | 393, 86 and 29 |
| Engine full unit, canonical source semantics, structures and EKF | 997, 169, 22 and 5 |
| Runtime unit, graph acceptance and source acceptance | 893, 12 and 69. One manual source profiler was ignored. |
| Native scalar artifacts, Draft 16 conformance and native scalar lowering | 5, 3 and 3. The initial parallel link ran out of temporary disk space. All passed on a serial rebuild. |
| Debug GPS/IMU tests with a required GPU | 4 |
| Release GPS/IMU tests with a required GPU | 4 |
| CLI unit, Draft 16 command tests and host tests | 158, 12 and 31 |
| Browser compute | CPU and software WebGPU published the same two frames |
| Type system, semantic authority and memory boundary scripts | 3 |

The [writer cases](../../../src/runtime/tests/support/writer_parity.rs)
run the quiet, limited and unrestricted clients through all three routes.
They repeat load without authority and deliberately remove the outer
requirement list while preserving the inner graph. Decode must reject that
mismatch before activation. A separate [wire test](../../../src/runtime/tests/draft16_graph.rs)
constructs the canonical dimension key for length to power 1 and time to
power −1, with ratio 1/1. Both versions of the [journey](../../../examples/draft16/journey.mec)
carry that key, and the expected binary64 result is `0x4008624dd2f1a9fc`.

### GPS/IMU dispatch

The release replay verified 528 attempts across 11 switch configurations
and four backends. Of those, 484 committed and 44 intentionally aborted.
Each off or on cell below includes 12 attempts, 11 commits, 10 staged
intents and 9 deliveries. The abort accounted for the difference. Each
cell covers 63 instrumented numeric lanes.

| Numeric executor | Kernel calls off | Kernel calls on | Dispatched lanes per cell | Host arithmetic lanes per cell |
| --- | ---: | ---: | ---: | ---: |
| Interpreter | 0 | 0 | 0 | 63 |
| Resident CPU | 63 | 27 | 63 | 0 |
| Cranelift JIT | 63 | 27 | 63 | 0 |
| Apple M3 Metal | 63 | 27 | 63 | 0 |

The resident coordinator still handles control, admission, stores and
effects. In the on configuration each executor used ten packed filters
on the CPU. GPU counters describe the dispatched arithmetic only. The
browser canary used Chrome's software adapter in a separate run.

### Standalone AOT

The [CLI integration test](../../../tests/draft16_run.rs) builds the
[scalar speed program](../../../examples/draft16/speed.mec) with
`--backend compact`. It removes the source, builds a second executable
from the bytecode, removes the bytecode, then runs both binaries. Each must
print `3.048` with an empty input file. A separate invocation supplies live
input values to exercise the scalar entry's input pointer.

The original host requested the heap-bearing three-argument entry even
when Cranelift emitted the two-argument entry. This failed at link time.
The host now uses the emitted ABI and rejects an unknown symbol. The
[table program](../../../examples/draft16/journey.mec) executed through
the CLI from source and bytecode with and without `--no-opt`. Its standalone
compact build still reports `MissingSemanticWitness` on node 0,
`core/rescale-f64`, before reaching the table packing operation. Coverage of
that operation and whole-program AOT parity remain open.

### Local commands

All paths below are relative to the worktree root, except for temporary
output. Before switching compiler profiles on a space-limited disk we
removed generated test outputs. No Cargo dependency resolution changed.

```sh
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_BUILD_JOBS=1
cargo check --locked --offline --target-dir target/graph-tests -p mech-core --no-default-features --features no_std
cargo test --offline --locked --target-dir target/graph-tests -p mech-syntax --features compiler,serde --lib --test canonical_draft16 --test canonical_parser_isolation --test canonical_function_arrows --test canonical_multiline_comprehensions --test canonical_document_classification --no-fail-fast
cargo test --offline --locked --target-dir target/graph-tests -p mech-core --features full --lib
cargo test --offline --locked -p mech-engine --lib --test memory_runtime --test canonical_source_semantics --no-default-features --features full_compiler --target-dir target/graph-tests --no-fail-fast
cargo test --locked --offline --target-dir target/graph-tests -p mech-engine --features full_compiler,serde,resident-artifact,mech-core/full --lib --test canonical_source_semantics --test canonical_source_structures --test resident_ekf_artifact_closure --no-fail-fast
cargo test --locked --offline -p mech-runtime --lib --test source_acceptance --test draft16_graph --no-default-features --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks --no-fail-fast --target-dir target/graph-tests
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu -p mech-stdlib --no-default-features --features mech-stdlib/full_compiler,mech-stdlib/native-artifact,mech-gpu/canonical-native,mech-gpu/draft16-native,mech-gpu/draft16-gpu --test canonical_artifact_f64 --test native_artifact_f64_lowering --test draft16_conformance --target-dir target/graph-tests --no-fail-fast -- --nocapture
MECH_REQUIRE_GPU=1 cargo test --offline --locked -p mech-gpu --no-default-features --features gps-imu --bin draft16-gps-imu --target-dir target/graph-tests -- --test-threads=1 --nocapture
cargo rustc --locked --offline --release -p mech-gpu --features gps-imu --bin draft16-gps-imu -- --test && \
  MECH_REQUIRE_GPU=1 target/release/draft16-gps-imu --test-threads 1 --nocapture
cargo build --offline --locked --release -p mech-gpu --features gps-imu --bin draft16-gps-imu && \
  MECH_REQUIRE_GPU=1 target/release/draft16-gps-imu --backend all --samples 1 --check > /tmp/d16c-release-replay.csv && \
  python3 scripts/summarize-gps-imu.py /tmp/d16c-release-replay.csv
CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_OPT_LEVEL=1 python3 scripts/build-wasm.py --profile browser-compute-canary --locked && \
  python3 scripts/smoke-canonical-compute-browser.py --software-adapter --browser '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
MECH_REQUIRE_GPU=1 cargo test --offline --locked --target-dir target/graph-tests -p mech --no-default-features --features run,build,cranelift_build,draft16-native,draft16-gpu,pretty_print --lib --test draft16_run --test mech_cli_host --no-fail-fast
python3 scripts/check-type-system.py && \
  python3 scripts/check-semantic-type-authority.py && \
  python3 scripts/check-type-memory-boundary.py
```

## Probe inputs

### P00

```mech
<samples> := <| d<m> t<s> |:1>
measurements<samples> := | d<ft> t<s> | 100 10 |
x := measurements[1].d
```

### P01

```mech
<samples> := <| d<m> t<s> |:1>
measurements<samples> := | d<ft> t<s> | 100<ft> 10 |
x := measurements[1].d
```

### P02

```mech
<samples> := <| d<m> t<s> |:1>
measurements<samples> := | d<m> t<s> | 100 10 |
x := measurements[1].d
```

### P03

```mech
a<[m_f32]:1,2> := [16777217<m_f64> 0<m_f64>] - [16777216<m_f64> 0<m_f64>]
x := a[1]
```

### P04

```mech
u := [16777217<m_f64> 0<m_f64>]
v := [16777216<m_f64> 0<m_f64>]
a<[m_f32]:1,2> := u - v
x := a[1]
```

### P05

```mech
~x<[i64]:1,2> := [0i64 0i64]
~> tick { x[1] = 9007199254740993 }
x
```

### P06

```mech
~x<[i64]:1,2> := [0i64 0i64]
~> tick { x[1] = 9007199254740993i64 }
x
```

### P07

```mech
x<u32> := 5 / 2 * 2
```

### P08

```mech
d<m> := 1
x<u32> := 5 / 2 * 2
```

### P09

```mech
x<u32> := (5 / 2) * 2
```

### P10

```mech
x<u32> := 5 / 2
```

### P11

```mech
v := 2.5
p<f64?> := v
x<i64?> := p
```

### P12

```mech
n<c32> := 1.000000059604644775390626
```

### P13

```mech
n<c32> := 1.000000059604644775390626i
```

### P14

```mech
a := [(1.0, 2.5) (2.0, 3.0)]
x<{f64:i64}> := a
```

### P15

```mech
a := [(1.5, 2.0) (2.0, 3.0)]
x<{i64:f64}> := a
```

### P16

```mech
a := [(1.0, 2.0) (2.0, 3.0)]
x<{i64:i64}> := a
```

### P17

```mech
a := | d<m> t<s> | 100 10 |
identity(d<m>) => <m> := d.
x := identity(a[1].d)
```

### P18

```mech
~a := | d<m> t<s> | 100 10 |
~> tick { a[1].t = 3000<ms> }
a
```

### P19

```mech
<samples> := <| d<m> t<s> |:1>
measurements<samples> := | d<m_f32> t<s> | 16777217 10 |
x := measurements[1].d
```

### P20

```mech
whole(x<m_u32>) => <m_u32> := x.
guarded(c<cm_u32>) => <m_u32>
  ├ * if c % 100<cm_u32> == 0 => whole(c)
  └ * => 0.
x := guarded(100<cm_u32>)
```

### P21

```mech
whole(x<m_u32>) => <m_u32> := x.
guarded(c<cm_u32>) => <m_u32>
  ├ * if c % 100<cm_u32> == 0 => whole(c)
  └ * => 0.
x := guarded(101<cm_u32>)
```

### P22

```mech
x<u32> := 5u32 / 2 * 2
```

### P23

```mech
d<m> := 1
x<u32> := (5 / 2) * 2
```

### P24

```mech
d<m> := 1
x<u32> := 5 / 2
```

### P25

```mech
n<u32> := 5
x := n / 2
```

### P26

```mech
~x<[i64]:1,2> := [0i64 0i64]
n<i64> := 9007199254740993
~> tick { x[1 + 0] = n }
x
```

### P27

```mech
~a := | d<m> t<s> | 100 10 |
~> tick { a[1].d += 2<m> }
a[1].d
```

### P28

```mech
a := | d<m> t<s> | 100<s> 10 |
x := a[1].d
```

### P29

```mech
v := 2.0
p<f64?> := v
x<i64?> := p
```

### P30

```mech
v<f64?> := _
x<i64?> := v
```

### P31

```mech
~x<[i64]:1,2> := [0i64 0i64]
~i<u32> := 1
~> tick { x[i] = 9007199254740993 }
x
```

### P32

```mech
~x<[i64]:1,2> := [0i64 0i64]
~i<u32> := 3
~> tick { x[i] = 9007199254740993 }
x
```

### P33

```mech
~u := [16777217<m_f64> 0<m_f64>]
v := [16777216<m_f64> 0<m_f64>]
a<[m_f32]:1,2> := u - v
a
```

### P34

```mech
a<[m_f32]:1,2> := [16777217<m_f64> 0<m_f64>] - [16777216<s_f64> 0<s_f64>]
x := a[1]
```
