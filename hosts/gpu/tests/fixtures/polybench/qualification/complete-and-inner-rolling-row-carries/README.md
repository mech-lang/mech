# Complete-call and compiled-entry PolyBench timings

The optimization set selected grouping adjacent checked updates in the horizontal row loop. The independent holdout ran after PR #1001 commit `924b7c283e` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were seidel-2d. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `3d0087f4610926849dd71f3404311060a98dd9ad`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.356× | 1.351× | +0.40% | -2.65% to +3.57% |
| Optimization | Compiled entry | 15/15 | 1.442× | 1.408× | +2.43% | +0.72% to +3.79% |
| Holdout | Complete call | 15/15 | 5.532× | 5.505× | +0.50% | -1.86% to +2.05% |
| Holdout | Compiled entry | 15/15 | 5.401× | 5.387× | +0.25% | -0.84% to +2.66% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 4/15 | 5/15 | seidel-2d (0.989×), nussinov (0.876×), gemm (0.827×), doitgen (0.770×), covariance (0.725×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 3/15 | 4/15 | seidel-2d (0.987×), gemm (0.985×), nussinov (0.870×), doitgen (0.736×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 4.301× | 4.199× | +2.44% | 4.219× | 4.131× | +2.15% |
| mvt | 2.386× | 2.352× | +1.45% | 1.442× | 1.345× | +7.26% |
| deriche | 2.094× | 2.089× | +0.24% | 2.134× | 2.135× | -0.07% |
| 3mm | 1.624× | 1.794× | -9.46% | 1.843× | 1.760× | +4.71% |
| cholesky | 1.554× | 1.575× | -1.29% | 1.402× | 1.411× | -0.67% |
| 2mm | 1.365× | 1.421× | -3.93% | 2.279× | 2.267× | +0.53% |
| durbin | 1.440× | 1.400× | +2.86% | 1.516× | 1.516× | +0.00% |
| atax | 1.337× | 1.313× | +1.85% | 1.777× | 1.690× | +5.12% |
| correlation | 1.276× | 1.276× | -0.01% | 1.330× | 1.345× | -1.06% |
| bicg | 1.232× | 1.174× | +4.92% | 1.186× | 1.143× | +3.75% |
| seidel-2d | 1.032× | 0.989× | +4.36% | 1.031× | 0.987× | +4.43% |
| nussinov | 0.868× | 0.876× | -0.86% | 0.959× | 0.870× | +10.17% |
| gemm | 0.817× | 0.827× | -1.22% | 1.000× | 0.985× | +1.51% |
| doitgen | 0.801× | 0.770× | +4.03% | 0.722× | 0.736× | -1.88% |
| covariance | 0.737× | 0.725× | +1.67% | 1.042× | 1.028× | +1.35% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.217× | 23.111× | +0.46% | 24.251× | 24.123× | +0.53% |
| adi | 20.387× | 20.445× | -0.29% | 20.453× | 20.499× | -0.22% |
| ludcmp | 20.151× | 20.239× | -0.44% | 22.992× | 22.922× | +0.30% |
| jacobi-2d | 15.799× | 15.776× | +0.15% | 14.675× | 14.902× | -1.52% |
| jacobi-1d | 11.691× | 11.989× | -2.49% | 9.553× | 9.599× | -0.48% |
| heat-3d | 10.038× | 9.888× | +1.52% | 9.924× | 9.931× | -0.07% |
| floyd-warshall | 8.664× | 8.697× | -0.37% | 7.605× | 7.660× | -0.71% |
| fdtd-2d | 7.339× | 7.315× | +0.33% | 7.402× | 7.417× | -0.21% |
| gemver | 3.904× | 4.085× | -4.42% | 3.476× | 3.477× | -0.01% |
| symm | 2.393× | 2.065× | +15.85% | 1.812× | 1.834× | -1.24% |
| gesummv | 1.945× | 1.932× | +0.69% | 2.146× | 2.092× | +2.59% |
| syr2k | 1.821× | 1.808× | +0.70% | 1.740× | 1.740× | +0.00% |
| trmm | 1.553× | 1.629× | -4.66% | 1.694× | 1.586× | +6.82% |
| syrk | 1.585× | 1.541× | +2.82% | 1.364× | 1.387× | -1.71% |
| trisolv | 1.520× | 1.534× | -0.92% | 2.001× | 2.001× | +0.00% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.524× | 1.561× | -2.36% |
| 3mm | 1.315× | 1.276× | +3.08% |
| gemm | 0.658× | 0.654× | +0.75% |
| doitgen | 0.676× | 0.635× | +6.41% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | gemm (0.654×), doitgen (0.635×) |
| Holdout | 0/15 | — | — | No direct measurement |
