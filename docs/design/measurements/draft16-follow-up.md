# Draft 16 follow-up checks

The starting revision was `454918c5122933599126916dba6d773639bbf368`
on `codex/type-system-draft16`. The working tree was clean. The
[earlier composition ledger](draft16-composition.md) describes the
previous 35 probes, including the interpretation of chained division.

## Change history

| Review item | Commits | Implementation |
| --- | --- | --- |
| 1 | `f5b13ac714` | Preserve the token until the optional payload has its representation. |
| 2 | `a5c96e48ff`, `85c43d1671`, `82b7f49147`, `c5ef33974e` | Check return widths at the filter, separate activation from turn evidence and exercise changing masks. |
| 3 | `44cb037f5d` | Convert named and retained tables through the literal column stores. |
| 4 | `5895852c17`, `82b7f49147` | Reuse the checked body per concrete signature, including lexical guard expressions and re-exported calls. |
| 5 | `e2a461b6eb` | Reserve records and payload bytes from the same verified alternatives. |
| Standalone | `b717894cfb`, `88ca4866a2` | Emit checked rescaling and fixed table projections in the compact backend. |
| Physical models | `56835261ff`, `bebf9f0430`, `4824519aad` | Resolve dimensionless math calls through the catalog and compare the unit-typed programs against numerical controls. |

## Reproduction and acceptance

The starting CLI ran the files directly and after `build --emit bytecode`
with default execution and `run --no-opt`. The Rust fixture also sets the
compiler optimizations explicitly before producing each artifact.
A temporary harness also loaded direct artifacts for the single-document
cases and the linked import. The first in-memory import attempt lacked a
root resolver. It failed import resolution and provides no evidence about
return shapes. The imported baseline below uses files, with `rows.mec`
beside its client. Both optimization settings agreed within each row.

The current [shared tests](../../../src/runtime/tests/support/draft16_parity.rs)
compile each program and use a fresh runtime for each of source, the
compiled artifact and encoded then decoded bytecode. They repeat with
`Optimizations::NONE` and `Optimizations::ALL`. A static rejection ends
at compilation. The artifact and bytecode loaders get no module resolver.
The [writer capacity tests](../../../src/runtime/src/runtime/program/tests/writer_capacity.rs)
install the source-compiled and decoded graphs with explicit ledger limits.

| Program or case | Starting observation | Required and observed after repair |
| --- | --- | --- |
| `a<i64?> := 9007199254740993` | Present 9007199254740992 | Present 9007199254740993 |
| Same with `i64` suffix | Present 9007199254740993 | Same exact integer |
| Negative literal | Present −9007199254740992 | Present −9007199254740993 |
| `~a<i64?> := 0` then `a = 9007199254740993` | Present 9007199254740992 | Present 9007199254740993 |
| `x<i64?> := 9007199254740992.5` | Accepted as 9007199254740992 | Invalid number literal at compilation, including on replacement |
| `a<f32?> := 1.000000059604644775390626` | `0x3f800000` | `0x3f800001` |
| `d<m> := 1` before the bare optional integer | Rejected the option payload | Present 9007199254740993 |
| Local and imported fixed return, full mask | Activation failed with `UnsupportedControlLayout` | One row of three binary64 elements `[1 2 3]` |
| Same, empty or partial mask | Same unsupported layout | Shape mismatch at compilation |
| Imported partial mask with `d<m> := 1` | Published `[1 3]` despite the width-three signature | Shape mismatch at compilation |
| Fixed return with a live mask | Unsupported layout or scalar-kind error | First activation publishes `[1 2 3]`. Changing the middle bit fails the shape check and retry preserves that row. |
| [Inline journey](../../../examples/draft16/journey.mec) | 3.048 m/s | Same binary64 word `0x4008624dd2f1a9fc` |
| Named table | Tried to store a table as a matrix | Same value and semantic key as the inline journey |
| Second row and retained table | Same compilation failure | The receiving columns convert in order. The second-row test uses 200 ft in 10 s and expects `0x4018624dd2f1a9fc`. |
| Guarded `outer(3<m>)` | Unknown scalar `limit` during graph construction | 2 m. The small-input control `outer(1<m>)` returns 1 m. |
| One sender, one record and 96 KiB | Admitted | One delivery |
| Two alternative senders, same budget | Ledger requested 131,794 bytes and refused 98,304 | Either selection fits the same budget. The two turns deliver `x` and `alternate` respectively. |

The optional tests assert the presence tag and the actual numeric payload.
The existing present, absent and live typed conversion controls still
apply. A direct numeric literal takes the payload representation before
wrapping. The option remains the type of the binding.

## The filter's return promise

```mech
+> sequence
keep(x<[f64]:1,3>, mask<[bool]:1,3>) => <[f64]:1,3> :=
  [x[j] | j <- 1..=x_length, mask[j]].
<+ keep
```

```mech
+> rows/{keep}
out<[f64]:1,3> := keep([1 2 3], [true false true])
```

The fixed promise belongs to `keep`. A closed mask supplies its population
only when the generator covers that whole axis. A live edge has its own
extent. The ordinary comprehension checks the output shape. The linked
graph checks the returned row length before publication.

A second test changes only the result axis to `*k` and leaves the receiving
binding unannotated. This permits `[]`, `[1 3]` and `[1 2 3]`. Testing a
live change exposed an additional error during this repair. The checker
had treated the population of the initial mask as permanent. Entering a
handler now invalidates mutable values for the handler and dependent
declarations. The test checks the actual two axes and each element, with a
change from width three to two on the same input. The fixed promise still
rejects this turn. The existing generic identity test also rejects a required
width of one for a two-element result.

## Named and retained tables

```mech
<journey> := <| distance<m> duration<s> |:1>
raw := | distance<ft> duration<s> | 100 10 |
trip<journey> := raw
speed<(m / s)_f64> := trip[1].distance / trip[1].duration
```

The [unit identity check](../../../src/runtime/tests/draft16_graph.rs)
constructs the expected key independently from length to power 1, time
to power −1 and scale 1/1. The inline and named outputs have that key
before and after encoding. A separate source column declared `m_f32`
rounds 16777217 to 16777216 before widening. A time-valued distance
fails the dimension check during compilation. In the live integer case
the first turn attempts to change 100 cm to 101 cm. The whole-meter
store fails twice and the previous 1 m remains visible.

For the live journey, make `raw` mutable and add
`~> tick { raw[1].distance += 100<ft> }` before `trip`. The step changes
3.048 to 6.096 m/s. Each row below summarizes six identical counter
samples, covering three loading routes and both optimization settings.
The counters reset after activation.

| Executor | Adds per step | Divisions per step | Dispatched kernels / lanes | Host arithmetic lanes |
| --- | ---: | ---: | ---: | ---: |
| Interpreter | 1 | 1 | 0 / 0 | 2 |
| Resident CPU | 1 | 1 | 2 / 2 | 0 |
| Cranelift JIT | 1 | 1 | 2 / 2 | 0 |
| Apple M3 Metal | 1 | 1 | 2 / 2 | 0 |

The resident coordinator performs the table work and checked scale
conversion on the CPU. Only the instrumented arithmetic enters these
counters. The closed journey has no dispatch requirement. Its acceptance
criteria are the value and semantic identity.

## Call and capacity evidence

```mech
limit<m> := 2
cap(x<m>) => <m>
  ├ * if x > limit => limit
  └ * => x.
outer(limit<m>) => <m> := cap(limit).
y := outer(3<m>)
```

Guard and arm resolve the defining module's constant. Making the captured
value mutable fails at checking. The body cache separates declarations and
concrete signatures. In the same program, a generic call to a generic
halving function returns `2u32` for `5u32` and `2.5f64` for `5.0<f64>`.
The successful divisibility guard still grants no proof in the fallback arm.

The capacity probes use the [replaceable client](../../../examples/draft16/replaceable.mec).
An additional linked target sends the text `alternate`. Activation derives
cases from the same pre-update selector. The host sums bytes per case,
takes the largest sum, then adds independent cases. A one-byte budget
and two independent senders sharing 96 KiB still fail before delivery.
Eight sequential calls require eight records. The calculation preserves
each physical site, grant check, ordinal and payload limit.

## Standalone compilation

The starting compact build rejected node 0, `core/rescale-f64`, with
`MissingSemanticWitness`. After admitting this operation the build reached
a separate unsupported fixed table layout. The native binder now certifies
the typed three-input operation. Emitted integer instructions compute the
quotient and round once using the guard bit, residual and low product bits.
The [live scalar tests](../../../hosts/gpu/tests/canonical_artifact_f64.rs)
supply binary64 and two unsigned inputs to that operation, checking signs,
subnormals, ties, overflow and invalid ratios. Errors leave output unchanged.

The compact compiler represents fixed scalar packs as column products
and projects statically selected cells. The representation applies to those
edges only. The [CLI test](../../../tests/draft16_run.rs) builds independent
executables from source and bytecode for five programs. It deletes the
source before the bytecode build and deletes the bytecode before running
either executable. The scalar, inline-table and named-table journeys return
`0x4008624dd2f1a9fc`. The second-row result is `0x4018624dd2f1a9fc` and
the stored `1.3<ft>` converts to `0x3fd95bff04577d96` meters. One more
binary doubles live inputs 1.5 and −3.25. Dynamic table AOT and standalone
GPS/IMU execution remain outside this qualification.

The resident graph stays at revision 18. The new scalar operation is
appended to the native operation vocabulary. Existing operation identities
are unchanged. No new bytecode evidence is trusted for selector exclusivity
or for live filter populations.

## Qualification

The compiler and executor changes end at `bebf9f0430`. The shared
physical tests and demo followed in `4824519aad` and `77ebfa0cf9`.
The last Rust change, `7fd98b8045`, applies formatting only. The final
debug GPS and architecture checks include the formatting changes.
A targeted `rustfmt` comparison found no outstanding differences in the
lines changed here. Five touched files still have unrelated formatting
differences against `rustfmt`.

The commands are in the [composition runbook](draft16-composition.md#local-commands).
The runtime unit retry used the same Cargo command with `--lib` alone and
one build worker. The release replay used a fresh CSV in the temporary
directory. To reproduce the demo with the same test profile, use the
following command in the same shell as the runbook.

```sh
CARGO_PROFILE_DEV_STRIP=symbols cargo run --profile test --locked --offline --target-dir target/graph-tests \
  -p mech-runtime --no-default-features \
  --features full_compiler,full_source,resident-routing-source,resident_ekf_benchmarks \
  --example typed_physics
```

The builds ran on an Apple M3 with locked dependencies. The compiler-only
and full engine profiles ran separately. Jobs used one or two build workers.
For the large test binaries the run reused a target directory with package
build outputs cleared between feature profiles. Temporary disk space ran
out during native linking and again while stripping the runtime unit test
binary. The native build succeeded after
clearing generated files. The runtime integration tests ran together.
The unit suite ran separately with the same features.

| Suite | Results |
| --- | --- |
| Core | 474 tests. The separate `no_std` check passed. |
| Syntax | 555 unit and 48 integration tests |
| Compiler-only engine | 393 unit, 86 source semantics and 29 memory tests |
| Full engine | 997 unit, 169 source semantics, 22 structures and 5 EKF tests |
| Runtime | 895 unit, 69 source acceptance and 14 graph tests. The manual source-admission profiler was ignored. |
| Native and hardware-required conformance | 6 scalar artifact, 4 cross-backend and 3 scalar lowering tests |
| Architecture | Type system, semantic authority and memory boundary checks passed. |
| Browser compute | CPU and software WebGPU published the same two six-element frames in Chrome. |
| CLI and host | 158 unit, 12 Draft 16 and 31 host tests, including the standalone runs |
| GPS/IMU | Four debug and four release checks with hardware required |
| Release verification replay | 528 event rows in 11 configurations on four numeric executors. 484 commits and 44 expected aborts. |

Each release replay used 12 inputs. Ten actions were staged and nine
delivered. The failed turn contributed one staged action. Each backend
saw 63 instrumented arithmetic lanes per replay. With optimization off,
the resident, JIT and Metal executors used 63 dispatches. With all passes
on they used 27. The interpreter used 63 host lanes in both modes. The
packed filter ran ten times with the passes on and zero times with them
off. A single correctness sample does not provide a timing comparison.

## Physical programs

[Both examples](../type-system-draft16.md#step-the-physical-examples) run
in retained graphs. The [shared tests](../../../src/runtime/tests/support/typed_physics.rs)
compare source, directly activated artifacts and decoded bytecode with
optimizations off and on. The numerical tolerance for each coordinate or
covariance is `2e-12 * max(1, abs(reference))`. Storage checks read the
retained symbols and the detached, row-major position matrices.

- N-body starts with ten sets of positions and velocities. The reference
  reads the initial state, checks Earth’s initial x position and y velocity,
  uses the original mass ratios, computes all pair contributions with
  `powf(-1.5)` and advances three steps. The Mech implementation uses
  `dt / (r² * sqrt(r²))` with explicit units. Each step checks all 60
  position and velocity components. An independent decimal comparison
  with the original resident source matched all 60 initial component
  values and ten mass ratios. The pair list covers all 45 combinations.
- The EKF consumes the first three frames from `ekf-input-v1.bin` twice.
  Each of six turns checks the pose and all nine covariance entries
  against `ResidentEkfBatch`, using symmetry for the three off-diagonal
  pairs in the scalar program. This covers a deterministic replay,
  without a live trace provider or the full 4,096-frame trajectory.
- The first math binding widened `math/sqrt(2f32)` to binary64 when
  a unit was in scope. It also allowed `math/sqrt(2u32)`. After reusing
  the ordinary overload solver the first returns `0x3fb504f3` in binary32
  and the second fails type checking in both contexts. Mixed floating
  arguments to `math/atan2` widen to binary64. A live invalid root aborts
  on two attempts without changing either retained magnitude.

The numeric counters reset after activation. All six combinations of
loading route and optimization mode reported the same work per executor.

| Program | Turns | Add | Subtract | Multiply | Divide | Arithmetic lanes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| N-body | 3 | 765 | 1,620 | 2,385 | 270 | 5,040 |
| EKF | 6 | 510 | 156 | 930 | 102 | 1,698 |

The interpreter ran these lanes on the host. Resident CPU, Cranelift JIT
and Apple M3 Metal each reported one kernel dispatch per listed lane and
zero host fallback lanes for those operations. The CPU handles the graph,
state, unit conversions and catalog operations such as roots and trigonometry.
The Metal test synchronizes every scalar dispatch. A first EKF turn took
2,395 ms and exceeded the default 1,000 ms limit. The hardware conformance
fixture now allows up to 60 seconds per turn for these two programs.
Host defaults are unchanged. These tests check the calculations and
dispatch. They do not establish real-time performance.

## Remaining integration work

- Whole-value transfers and retained nominal rows are covered. Partial
  owner moves that return a remainder need a representation of the
  surviving places and transfer evidence.
- A mask supplies a fresh population per invocation. More general size
  equations and arbitrary nested higher-order aggregate returns still
  need graph lowering.
- The writer reservation uses the graph's verified choices. This leaves
  broader effectful calls, provider-specific recovery and durable
  participant decisions open.
- Unit and nominal identities remain machine-comparable keys. Human-readable
  semantic schemas for all retained values remain open.
- The resident coordinator executes the examples. There is no independent
  standalone N-body, EKF or GPS/IMU executable in this qualification.
