# Complete-call and compiled-entry PolyBench timings

The optimization set selected seeding the first shared matrix-vector tile in registers. The independent holdout ran after PR #1001 commit `51900e1c29` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were bicg, mvt. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `675eacaf8dca95bec303bb2c274c5475311d30fc`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.316× | 1.327× | -0.80% | -2.87% to +2.30% |
| Optimization | Compiled entry | 15/15 | 1.410× | 1.389× | +1.49% | -0.60% to +3.47% |
| Holdout | Complete call | 15/15 | 5.426× | 5.496× | -1.28% | -2.62% to +1.24% |
| Holdout | Compiled entry | 15/15 | 5.464× | 5.447× | +0.32% | -1.74% to +1.29% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 5/15 | 5/15 | seidel-2d (0.993×), nussinov (0.908×), gemm (0.820×), doitgen (0.804×), covariance (0.724×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 3/15 | 4/15 | gemm (0.990×), seidel-2d (0.987×), nussinov (0.866×), doitgen (0.722×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.162× | 3.270× | -3.31% | 3.127× | 3.030× | +3.18% |
| deriche | 2.140× | 2.112× | +1.36% | 2.134× | 2.139× | -0.20% |
| 3mm | 1.616× | 2.031× | -20.44% | 1.814× | 1.746× | +3.87% |
| mvt | 2.088× | 2.018× | +3.46% | 1.509× | 1.390× | +8.55% |
| cholesky | 1.524× | 1.537× | -0.86% | 1.415× | 1.456× | -2.83% |
| durbin | 1.440× | 1.440× | +0.04% | 1.485× | 1.549× | -4.15% |
| atax | 1.482× | 1.397× | +6.06% | 1.889× | 1.852× | +1.99% |
| 2mm | 1.367× | 1.358× | +0.68% | 2.436× | 2.346× | +3.82% |
| correlation | 1.243× | 1.274× | -2.39% | 1.288× | 1.288× | +0.00% |
| bicg | 1.193× | 1.068× | +11.69% | 1.167× | 1.070× | +9.07% |
| seidel-2d | 0.990× | 0.993× | -0.32% | 0.987× | 0.987× | +0.02% |
| nussinov | 0.886× | 0.908× | -2.52% | 0.848× | 0.866× | -2.08% |
| gemm | 0.829× | 0.820× | +1.17% | 1.005× | 0.990× | +1.52% |
| doitgen | 0.762× | 0.804× | -5.19% | 0.729× | 0.722× | +0.95% |
| covariance | 0.739× | 0.724× | +2.12% | 1.057× | 1.062× | -0.44% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.883× | 23.003× | -0.52% | 23.644× | 23.484× | +0.68% |
| adi | 20.030× | 20.347× | -1.56% | 20.664× | 20.632× | +0.16% |
| ludcmp | 20.560× | 20.115× | +2.21% | 22.495× | 22.704× | -0.92% |
| jacobi-2d | 15.667× | 15.647× | +0.13% | 14.588× | 14.695× | -0.73% |
| jacobi-1d | 11.190× | 11.286× | -0.85% | 10.497× | 10.598× | -0.95% |
| heat-3d | 9.890× | 9.900× | -0.11% | 10.025× | 9.863× | +1.65% |
| floyd-warshall | 8.733× | 8.764× | -0.35% | 7.636× | 7.644× | -0.10% |
| fdtd-2d | 7.331× | 7.382× | -0.69% | 7.443× | 7.401× | +0.58% |
| gemver | 3.691× | 3.655× | +0.98% | 3.272× | 3.240× | +1.00% |
| symm | 2.048× | 2.173× | -5.75% | 1.825× | 1.825× | +0.00% |
| gesummv | 1.872× | 2.058× | -9.03% | 2.397× | 2.543× | -5.74% |
| syr2k | 1.822× | 1.861× | -2.09% | 1.723× | 1.720× | +0.18% |
| trisolv | 1.612× | 1.761× | -8.46% | 2.274× | 2.137× | +6.41% |
| trmm | 1.530× | 1.500× | +2.01% | 1.596× | 1.563× | +2.13% |
| syrk | 1.564× | 1.475× | +6.03% | 1.348× | 1.336× | +0.88% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.597× | 1.597× | +0.00% |
| 3mm | 1.322× | 1.356× | -2.52% |
| doitgen | 0.634× | 0.655× | -3.16% |
| gemm | 0.690× | 0.635× | +8.52% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | doitgen (0.655×), gemm (0.635×) |
| Holdout | 0/15 | — | — | No direct measurement |
