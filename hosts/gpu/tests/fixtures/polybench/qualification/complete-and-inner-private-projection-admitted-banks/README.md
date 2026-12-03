# Complete-call and compiled-entry PolyBench timings

The optimization set selected SIMD normalization forwarded to the selected column stores and projection over the admitted private banks. The fixed holdout ran after PR #1001 commit `296deb3759` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. Both Mech arms are linked against the same compact runtime. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were gramschmidt. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `2f82584c4369908e39348d418ad2a64b7113ed30`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.121× | 1.097× | +2.14% | -2.12% to +5.07% |
| Optimization | Compiled entry | 15/15 | 1.153× | 1.129× | +2.13% | +0.13% to +3.90% |
| Holdout | Complete call | 15/15 | 5.547× | 5.489× | +1.06% | -0.44% to +2.41% |
| Holdout | Compiled entry | 15/15 | 5.562× | 5.453× | +2.01% | -0.22% to +3.39% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 8/15 | 9/15 | seidel-2d (0.994×), bicg (0.989×), deriche (0.983×), correlation (0.954×), nussinov (0.904×), atax (0.862×), gemm (0.832×), doitgen (0.785×), covariance (0.771×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 8/15 | 8/15 | gemm (0.995×), correlation (0.995×), seidel-2d (0.988×), deriche (0.984×), atax (0.983×), cholesky (0.925×), nussinov (0.858×), doitgen (0.760×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 2.089× | 2.036× | +2.62% | 2.006× | 1.539× | +30.39% |
| 3mm | 2.154× | 1.982× | +8.68% | 1.850× | 1.833× | +0.91% |
| mvt | 1.831× | 1.746× | +4.89% | 1.356× | 1.259× | +7.69% |
| 2mm | 1.263× | 1.289× | -2.02% | 2.381× | 2.250× | +5.83% |
| durbin | 1.197× | 1.197× | +0.00% | 1.259× | 1.291× | -2.52% |
| cholesky | 1.024× | 1.020× | +0.34% | 0.925× | 0.925× | +0.00% |
| seidel-2d | 0.995× | 0.994× | +0.06% | 0.989× | 0.988× | +0.10% |
| bicg | 1.034× | 0.989× | +4.45% | 0.973× | 1.014× | -4.00% |
| deriche | 0.973× | 0.983× | -1.03% | 0.982× | 0.984× | -0.15% |
| correlation | 0.958× | 0.954× | +0.44% | 0.985× | 0.995× | -0.97% |
| nussinov | 0.887× | 0.904× | -1.86% | 0.815× | 0.858× | -4.98% |
| atax | 0.988× | 0.862× | +14.54% | 1.033× | 0.983× | +5.08% |
| gemm | 0.827× | 0.832× | -0.61% | 0.975× | 0.995× | -2.01% |
| doitgen | 0.785× | 0.785× | -0.02% | 0.754× | 0.760× | -0.89% |
| covariance | 0.794× | 0.771× | +2.92% | 1.056× | 1.037× | +1.82% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.916× | 23.031× | -0.50% | 24.008× | 24.106× | -0.40% |
| ludcmp | 20.647× | 20.674× | -0.13% | 23.183× | 23.039× | +0.62% |
| adi | 20.273× | 20.392× | -0.58% | 20.560× | 20.525× | +0.17% |
| jacobi-2d | 15.664× | 15.726× | -0.40% | 14.351× | 14.253× | +0.69% |
| jacobi-1d | 10.644× | 10.462× | +1.74% | 10.598× | 10.497× | +0.96% |
| heat-3d | 9.907× | 9.952× | -0.46% | 9.895× | 9.849× | +0.47% |
| floyd-warshall | 8.684× | 8.755× | -0.80% | 7.757× | 7.798× | -0.52% |
| fdtd-2d | 7.436× | 7.421× | +0.21% | 7.449× | 7.413× | +0.49% |
| gemver | 3.713× | 3.563× | +4.22% | 3.376× | 3.225× | +4.67% |
| gesummv | 2.000× | 2.026× | -1.28% | 2.600× | 2.300× | +13.04% |
| trmm | 2.039× | 2.016× | +1.15% | 1.684× | 1.624× | +3.72% |
| symm | 1.939× | 1.975× | -1.86% | 1.799× | 1.810× | -0.63% |
| syr2k | 1.880× | 1.778× | +5.69% | 1.758× | 1.711× | +2.75% |
| syrk | 1.654× | 1.563× | +5.81% | 1.573× | 1.561× | +0.75% |
| trisolv | 1.552× | 1.500× | +3.47% | 2.063× | 1.980× | +4.19% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.447× | 1.482× | -2.36% |
| 3mm | 1.289× | 1.289× | -0.00% |
| atax | 0.860× | 0.813× | +5.77% |
| doitgen | 0.647× | 0.640× | +1.05% |
| gemm | 0.668× | 0.630× | +6.08% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.813×), doitgen (0.640×), gemm (0.630×) |
| Holdout | 0/15 | — | — | No direct measurement |
