# Complete-call and compiled-entry PolyBench timings

The optimization set selected aligned final backing and a wider SIMD loop for complete shared matrix-vector rectangles. The fixed holdout ran after PR #1001 commit `7e7a05d1ed` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. Both Mech arms are linked against the same compact runtime. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Only bicg, mvt changed their timed binaries in the same-runtime comparison. All 15 programs contribute to each geometric mean. A separate crossover checks the runtime change on byte-identical Objects.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `b446c824730682e09e053f3f4f854dfa1ac89be3`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.117× | 1.115× | +0.15% | -2.76% to +2.27% |
| Optimization | Compiled entry | 15/15 | 1.174× | 1.180× | -0.51% | -2.12% to +0.95% |
| Holdout | Complete call | 15/15 | 5.527× | 5.543× | -0.29% | -1.44% to +0.81% |
| Holdout | Compiled entry | 15/15 | 5.439× | 5.395× | +0.81% | -0.73% to +2.48% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The full same-runtime run observed seven optimization cases below C. Cholesky and Deriche crossed parity between repeated timings of the same binaries. Four independent complete-call comparisons with the published runtime reproduced all nine earlier wins when pooled. Cholesky measured 0.997× and Deriche 0.987× in that comparison. [Matched component and protected-winner evidence](../component-matvec-aligned-and-exact/README.md)

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 8/15 | 7/15 | correlation (<1.000×), seidel-2d (0.995×), doitgen (0.921×), nussinov (0.896×), atax (0.875×), gemm (0.790×), covariance (0.764×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 7/15 | 6/15 | deriche (0.993×), seidel-2d (0.991×), gemm (0.945×), nussinov (0.944×), cholesky (0.888×), doitgen (0.740×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 2.618× | 2.700× | -3.05% | 2.497× | 2.503× | -0.24% |
| mvt | 2.091× | 1.836× | +13.90% | 1.410× | 1.312× | +7.53% |
| 3mm | 1.616× | 1.390× | +16.31% | 1.864× | 1.975× | -5.62% |
| 2mm | 1.231× | 1.299× | -5.27% | 2.151× | 2.174× | -1.07% |
| durbin | 1.171× | 1.145× | +2.29% | 1.274× | 1.225× | +3.95% |
| bicg | 1.097× | 1.122× | -2.17% | 0.958× | 1.028× | -6.75% |
| cholesky | 1.000× | 1.027× | -2.65% | 0.876× | 0.888× | -1.40% |
| deriche | 1.000× | 1.000× | +0.00% | 0.980× | 0.993× | -1.33% |
| correlation | 0.949× | 1.000× | -5.13% | 1.060× | 1.020× | +3.92% |
| seidel-2d | 0.990× | 0.995× | -0.52% | 0.988× | 0.991× | -0.24% |
| doitgen | 0.762× | 0.921× | -17.26% | 0.733× | 0.740× | -0.93% |
| nussinov | 0.908× | 0.896× | +1.37% | 0.859× | 0.944× | -9.06% |
| atax | 0.888× | 0.875× | +1.44% | 1.129× | 1.093× | +3.33% |
| gemm | 0.845× | 0.790× | +6.97% | 0.965× | 0.945× | +2.11% |
| covariance | 0.768× | 0.764× | +0.43% | 1.043× | 1.047× | -0.46% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.311× | 23.484× | -0.74% | 23.867× | 23.746× | +0.51% |
| adi | 20.139× | 20.587× | -2.18% | 20.262× | 20.554× | -1.42% |
| ludcmp | 20.245× | 20.315× | -0.34% | 22.900× | 22.674× | +1.00% |
| jacobi-2d | 15.855× | 15.690× | +1.05% | 14.796× | 14.557× | +1.64% |
| jacobi-1d | 10.734× | 10.507× | +2.16% | 9.683× | 9.412× | +2.89% |
| heat-3d | 9.883× | 9.885× | -0.01% | 9.940× | 9.960× | -0.21% |
| floyd-warshall | 8.679× | 8.691× | -0.15% | 7.669× | 7.655× | +0.17% |
| fdtd-2d | 7.435× | 7.273× | +2.23% | 7.327× | 7.330× | -0.04% |
| gemver | 3.926× | 4.064× | -3.39% | 3.073× | 3.157× | -2.67% |
| trmm | 2.046× | 2.030× | +0.75% | 1.703× | 1.549× | +9.99% |
| gesummv | 1.917× | 1.917× | -0.02% | 2.265× | 2.227× | +1.71% |
| symm | 1.939× | 1.867× | +3.90% | 1.778× | 1.790× | -0.64% |
| syr2k | 1.831× | 1.796× | +1.95% | 1.699× | 1.740× | -2.34% |
| trisolv | 1.500× | 1.675× | -10.47% | 2.145× | 2.104× | +1.95% |
| syrk | 1.621× | 1.594× | +1.73% | 1.584× | 1.580× | +0.24% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.454× | 1.384× | +5.06% |
| 3mm | 1.289× | 1.355× | -4.86% |
| atax | 0.855× | 0.823× | +3.91% |
| gemm | 0.678× | 0.663× | +2.27% |
| doitgen | 0.648× | 0.648× | -0.05% |

## Holdout runtime change

This separate matched run uses the previously published runtime and the current runtime with identical compiler Objects. Both schedules were frozen alongside the primary holdout schedule.

| Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| Complete call | 5.479× | 5.560× | -1.45% |
| Compiled entry | 5.461× | 5.465× | -0.07% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.823×), gemm (0.663×), doitgen (0.648×) |
| Holdout | 0/15 | — | — | No direct measurement |
