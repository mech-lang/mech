# PolyBench MINI proof audit

This experiment compares the [published compiler](https://github.com/mech-lang/mech/commit/38373ecb6ea23a8856168c5e5904cca962b362b3),
that same compiler with six schedules disabled, and the
[revised compiler](https://github.com/mech-lang/mech/commit/b4a9f2a1e4427104ad17714bfe9b60320c39a83b).
The [protocol](README.md) was committed in
[5dbf5bcf69](https://github.com/mech-lang/mech/commit/5dbf5bcf695597055c431f8cf6874f88bfe76825)
before the initial comparison. The [follow-up protocol](https://github.com/mech-lang/mech/commit/22570ee975113e9eb19f3381f6f1a31b79895e2d)
was committed before measuring the packed operand correction.
The tables below use this second, fixed comparison throughout, except
where the initial experiment is explicitly labeled.
The revised compiler also includes intervening work on
dense products and compact scalar operations. Only the comparison between
the two builds of the published compiler isolates the historical schedules.

The machine was an Apple M3 running macOS 27.2.1. The C reference used
Apple Clang 15.0.0 (clang-1500.3.9.4) with double precision, `-O3`,
`-ffp-contract=off` and `-fno-fast-math`. Workers linked with rustc
1.96.0-nightly (ec818fda3). Analysis used Python 3.14.8.

Ratios are Mech / Clang C. Lower is faster. The full set gives equal
geometric weight to each program. A confirmed result has its entire
two-sided 95% interval below 1×. Brackets give the interval endpoints.
The speedup from enabling a schedule is 100 × (disabled / published − 1).
The full 30-row table uses bold for confirmed cases. Counts use unrounded
ratios and interval bounds, so a displayed 1.000× can be close to the threshold on either side. The [historical campaign](../parity-confidence/inlined-stencil-placement/README.md)
used a larger sample. Its 30/30 count is separate from these fresh results.

## Full MINI suite

| Compiler | Entry / C | Entry <1× | Entry confirmed | Complete / C | Complete <1× | Complete confirmed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Published, fresh build | 0.866× | 25/30 | 23/30 | 0.849× | 26/30 | 21/30 |
| Published, six disabled | 1.005× | 21/30 | 20/30 | 0.987× | 22/30 | 19/30 |
| Revised PR | 0.835× | 26/30 | 24/30 | 0.827× | 28/30 | 23/30 |

The six schedules make a material difference on the published build.
Removing them moves the compiled-entry mean from 0.866× to 1.005× and
the complete-call mean from 0.849× to 0.987×. The largest effect is on
Durbin. Trisolv's complete-call estimate differs by only 1.6% in the
opposite direction, with overlapping intervals.

The fresh comparison does **not** reproduce 30/30. The corrected PR
has 26 point estimates below 1× at entry and 28 on complete calls.
Under the strict per-program interval rule those counts are 24 and 23.
For 3mm the entry upper bound is below 1× by less than 0.001%.
These are conditional measurements on one machine and one tuned corpus.

Most of the aggregate difference between the published revision and the
corrected branch comes from Doitgen, outside the six exclusions. As a
sensitivity check, the other 29 programs together move from 0.849× to
0.846× for entry and from 0.842× to 0.841× for complete calls. The
full 30-program mean remains the headline measure. The stronger
evidence for the new analysis is its acceptance of other computations
and rejection of invalid dependencies.

## Compiled entry with each historical schedule disabled

| Program | Schedule removed | Published / C | Disabled / C | Speedup from enabling | Revised PR / C |
| --- | ---: | ---: | ---: | ---: | ---: |
| Durbin | reflected | 1.000× [0.967, 1.104] | 4.550× [4.467, 4.726] | +355.0% | 1.000× [0.950, 1.068] |
| Gram–Schmidt | projection | 1.012× [0.988, 1.066] | 2.535× [2.471, 2.612] | +150.6% | 1.012× [0.988, 1.042] |
| Nussinov | selection | 0.943× [0.884, 0.984] | 1.879× [1.800, 1.904] | +99.2% | 0.943× [0.884, 0.984] |
| GEMVER | connected | 0.791× [0.753, 0.853] | 1.559× [1.513, 1.674] | +97.2% | 0.791× [0.753, 0.853] |
| Jacobi 1D | stencil | 0.865× [0.801, 1.092] | 1.273× [1.181, 1.499] | +47.2% | 0.819× [0.799, 1.000] |
| Trisolv | row | 0.885× [0.815, 0.923] | 1.135× [1.038, 1.192] | +28.3% | 0.885× [0.815, 0.923] |

## Complete call with each historical schedule disabled

| Program | Schedule removed | Published / C | Disabled / C | Speedup from enabling | Revised PR / C |
| --- | ---: | ---: | ---: | ---: | ---: |
| Durbin | reflected | 0.974× [0.854, 1.110] | 4.042× [3.683, 4.312] | +315.1% | 0.974× [0.900, 1.056] |
| Gram–Schmidt | projection | 1.000× [0.976, 1.024] | 2.618× [2.547, 2.694] | +161.8% | 0.982× [0.965, 1.047] |
| Nussinov | selection | 0.965× [0.931, 0.994] | 1.902× [1.850, 1.938] | +97.1% | 0.965× [0.931, 0.994] |
| Jacobi 1D | stencil | 0.901× [0.852, 1.112] | 1.852× [1.603, 2.221] | +105.5% | 0.901× [0.899, 1.109] |
| GEMVER | connected | 0.848× [0.802, 0.920] | 1.827× [1.706, 1.988] | +115.4% | 0.848× [0.802, 0.920] |
| Trisolv | row | 0.911× [0.816, 0.999] | 0.897× [0.838, 0.984] | -1.6% | 0.911× [0.816, 0.999] |

## All MINI programs by revised complete-call ratio

| Program | Entry published | Entry disabled | Entry revised | Complete published | Complete disabled | Complete revised |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| SYR2K | **0.667×** | **0.667×** | **0.667×** | 1.078× | 1.078× | 1.078× |
| Correlation | 0.966× | 0.966× | 0.966× | 1.008× | 1.008× | 1.008× |
| FDTD 2D | **0.953×** | **0.953×** | **0.938×** | 0.982× | 0.982× | 0.994× |
| Gram–Schmidt | 1.012× | 2.535× | 1.012× | 1.000× | 2.618× | 0.982× |
| Cholesky | **0.929×** | **0.929×** | **0.929×** | 0.977× | 0.977× | 0.977× |
| Durbin | 1.000× | 4.550× | 1.000× | 0.974× | 4.042× | 0.974× |
| Jacobi 2D | **0.884×** | **0.884×** | **0.870×** | 0.986× | 0.986× | **0.972×** |
| Nussinov | **0.943×** | 1.879× | **0.943×** | **0.965×** | 1.902× | **0.965×** |
| Floyd–Warshall | **0.949×** | **0.949×** | **0.950×** | **0.949×** | **0.949×** | **0.949×** |
| Deriche | **0.948×** | **0.948×** | **0.948×** | **0.940×** | **0.940×** | **0.940×** |
| ADI | **0.909×** | **0.909×** | **0.909×** | **0.926×** | **0.926×** | **0.926×** |
| Seidel 2D | **0.924×** | **0.924×** | **0.924×** | **0.926×** | **0.926×** | **0.926×** |
| LUDCMP | **0.934×** | **0.934×** | **0.946×** | **0.931×** | **0.931×** | **0.925×** |
| Trisolv | **0.885×** | 1.135× | **0.885×** | **0.911×** | **0.897×** | **0.911×** |
| Jacobi 1D | 0.865× | 1.273× | 0.819× | 0.901× | 1.852× | 0.901× |
| Heat 3D | **0.837×** | **0.837×** | **0.837×** | **0.863×** | **0.863×** | **0.863×** |
| MVT | **0.742×** | **0.742×** | **0.742×** | **0.862×** | **0.862×** | **0.862×** |
| GEMVER | **0.791×** | 1.559× | **0.791×** | **0.848×** | 1.827× | **0.848×** |
| 3mm | **0.959×** | **0.959×** | **0.959×** | **0.801×** | **0.801×** | **0.801×** |
| SYMM | **0.682×** | **0.682×** | **0.682×** | **0.800×** | **0.800×** | **0.800×** |
| 2mm | 1.000× | 1.000× | 1.000× | **0.766×** | **0.766×** | **0.766×** |
| LU | **0.695×** | **0.695×** | **0.691×** | **0.714×** | **0.714×** | **0.716×** |
| Covariance | **0.835×** | **0.835×** | **0.835×** | **0.711×** | **0.711×** | **0.711×** |
| TRMM | **0.880×** | **0.880×** | **0.880×** | **0.690×** | **0.690×** | **0.690×** |
| SYRK | 1.115× | 1.115× | 1.115× | **0.668×** | **0.668×** | **0.668×** |
| ATAX | **0.864×** | **0.864×** | **0.864×** | **0.666×** | **0.666×** | **0.666×** |
| GEMM | **0.608×** | **0.608×** | **0.608×** | **0.663×** | **0.663×** | **0.663×** |
| GESUMMV | **0.513×** | **0.513×** | **0.513×** | **0.641×** | **0.641×** | **0.641×** |
| BICG | **0.672×** | **0.672×** | **0.672×** | **0.581×** | **0.581×** | **0.581×** |
| Doitgen | 1.577× | 1.577× | **0.563×** | 1.086× | 1.086× | **0.512×** |

## Follow-up on packed operands

The initial proof-based compiler [03d2ee9df1](https://github.com/mech-lang/mech/commit/03d2ee9df13412d4d41a6dfa9d8711295e409513)
placed a broadcast lane on the left of a multiply. On AArch64, the
by-element multiply encodes that lane on the right. The compiler now
identifies the packed operand in the proved expression and places it
accordingly. No arithmetic term is reassociated. Only the Gram–Schmidt
workers changed between the first and second revisions.

| Generated projection function | Instructions | Lane multiplies | Stack references |
| --- | ---: | ---: | ---: |
| Published | 832 | 120 | 15 |
| Initial proof change | 992 | 60 | 137 |
| Corrected | 832 | 120 | 15 |

The counts come from disassembling `_mech_compact_numeric_5` with
`otool -tvV`. Lane multiplies count `fmul.2d` with an indexed lane.
Stack references count instructions addressing `[sp`. These are static
counts. Both corrected worker hashes differ from the published ones.

The next table compares the two proof revisions in the **same follow-up
blocks**. The speedup is 100 × (previous / corrected − 1). The interval
for that contrast uses the same paired block resampling as the ratios.

| Gram–Schmidt | Previous / C | Corrected / C | Speedup | 95% interval for speedup |
| --- | ---: | ---: | ---: | ---: |
| Compiled entry | 1.065× | 1.012× | +5.2% | [+1.2%, +8.9%] |
| Complete call | 1.088× | 0.982× | +10.8% | [+4.6%, +14.4%] |

### Initial comparison retained separately

The first comparison exposed the extra stack traffic. These observations
are excluded from the follow-up results. The complete records of both
comparisons are available below.

| Initial comparison | Entry / C | Confirmed | Complete / C | Confirmed |
| --- | ---: | ---: | ---: | ---: |
| Published | 0.857× | 23/30 | 0.858× | 21/30 |
| Published, six disabled | 0.994× | 20/30 | 1.002× | 19/30 |
| Initial proof change | 0.834× | 24/30 | 0.835× | 22/30 |

## Release checks

The final release run passed all 30 PolyBench integration tests. The
focused compiler test groups passed 555 tests, with six ignored. The
[added test](../../../../../src/native_artifact/program/codegen/projection_schedule_tests.rs)
verifies the multiply operand and subtraction order in the generated IR.
It exercises both source orders with four rows and eight columns.

## Which programs changed

The unmodified published build and the diagnostic build with all six
schedules enabled produced identical objects and input/output packets for
all 30 programs. Original and decoded forms agreed throughout. The six
individual exclusions changed disjoint programs. Each changed program
produced the same worker with its individual exclusion and with all six
excluded. The remaining 24 programs shared their published observations
with the disabled configuration.

| Schedule excluded | Only changed MINI program | Original object | Object with schedule disabled |
| --- | --- | --- | --- |
| Ordered prefix rows | Trisolv | `6c5ff232af` | `b593e25c34` |
| Column projection | Gram–Schmidt | `1e888a4657` | `ecab4eadd4` |
| Connected products | GEMVER | `2e46b1965e` | `d14f5df76c` |
| Reflected maps | Durbin | `9103e5ee48` | `081d9091e4` |
| Alternating stencils | Jacobi 1D | `25f3e28293` | `38a76a6056` |
| Conditional selection | Nussinov | `f67ea64f32` | `d0acac70e6` |

Each MINI configuration passed the C comparison for all 29,482 output
cells at both timing boundaries. The Mech output hashes also agreed
exactly across configurations. No benchmark source was changed in the
timed comparison. Changes in a generated object include any resulting
layout effects. The study does not separately estimate those effects.

## Where the proofs transfer

The tests below check schedule admission and numerical correctness.
They do not measure speed on the new inputs. The corpus was designed
to exercise the proof obligations, so its acceptance rate does not
estimate how often the schedules would apply to arbitrary programs.

| Test group | Published selections | Revised selections |
| --- | ---: | ---: |
| Equivalent rewrites of the six MINI programs | 3/6 | 6/6 |
| Independently authored programs | 0/3 | 3/3 |
| Different arithmetic, shapes, chains and ties | 1/9 | 9/9 |
| Deliberate violations of proof requirements | 0/6 | 0/6 |

All 24 original and decoded variants matched their expected output bits.
The changed rewrites reverse multiplication operands, swap the order of
two guards, reverse a comparison or reverse a boundary disjunction.
The independent programs and their input data were constructed without
reading the MINI source files.

* A 23-sample causal energy detector reads its output prefix and squares
  the mixture. It requires neither the triangular solver formula nor a
  division. Two other recurrences cover 137 and 138 rows.
* A signal transform mixes opposite ends of a growing prefix by subtracting
  paired values. It has no coefficient recurrence or dot product.
* A 17 × 11 calibration matrix receives three rank updates and feeds
  one adjoint product. A separate rectangular example has five product
  stages. Its two reusable vector banks follow the last use of each result.

The other tests include a nonlinear residual update, a 42-cell transport
stencil and a minimum over products with explicit signed-zero ties.
The six negative checks change a row read, reach outside the reflected
pair, retain an intermediate column, read the wrong residual column,
lose the magnitude bound or stop carrying the selected result. The
compiler must preserve the program while declining that schedule.

### What the new object contains

In `mirror-contrast` (object `5d8552f9d803`), the generated AArch64
function `_mech_compact_numeric_4` loads both old pairs before storing
either result. Lane reversal supplies the reflected coordinates. The
emitted arithmetic follows the source subtraction and scaling.

```asm
009c  ldr     q1, [x11]
00a0  ldr     q2, [x10]
00a4  ext.16b v3, v2, v2, #0x8
00a8  fsub.2d v3, v1, v3
00ac  fmul.2d v3, v3, v0
00b0  str     q3, [x11]
00b4  ext.16b v1, v1, v1, #0x8
00b8  fsub.2d v1, v2, v1
00bc  fmul.2d v1, v1, v0
00c0  str     q1, [x10]
```

In `feedback-five`, the emitted plan reserves 1,112 private bytes for
a 13 × 9 matrix plus 9- and 13-cell banks. Five products use the same
two temporary banks, with zero intermediate heap allocations in the plan.
Both examples describe generated code. Runtime checks still control entry
into that code.

## Larger inputs

Both compilers matched 48,880 output cells across the six SMALL programs
using independent upstream C initializers and controls. Each ran through
both forms and both call boundaries. The two compilers produced identical
Mech output hashes. Both selected the audited schedules for Trisolv,
Durbin and Nussinov. Gram–Schmidt, GEMVER and Jacobi 1D used other
compact schedules. For example, a 120 × 120 F64 matrix alone exceeds
the connected-product pass's 32 KiB private storage budget, and the
120-cell stencil needs more live pairs than the target register file.
No claim of SMALL parity follows from these correctness checks.

## Recheck the evidence

The two compressed JSON files contain the qualification receipts, schedule markers, worker and
object hashes, launch orders, samples, and computed ratios and intervals.
Neither contains upstream sources or binaries. From the repository root, run

```sh
python3 -B scripts/verify-polybench-proofs.py hosts/gpu/tests/fixtures/polybench/qualification/compile-time-proofs/evidence.json.gz
python3 -B scripts/verify-polybench-proofs.py hosts/gpu/tests/fixtures/polybench/qualification/compile-time-proofs/initial-evidence.json.gz
```

The verifier checks output hashes, worker identity, launch balance,
variant admission, and the ratios and intervals recomputed from all
blocks. To package a fresh run of the [reproduction commands](README.md#reproduction),
use `python3 -B scripts/verify-polybench-proofs.py my-evidence.json.gz --collect "$out"`.
