# Complete-call and compiled-entry PolyBench timings

The optimization set selected automatic storage planning through nonescaping transpose views. The independent holdout ran after PR #1001 commit `e2ba8a2a08` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were atax. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `50dba1f95eaea6bb77f15fe8dd11312a91352c85`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.303× | 1.276× | +2.16% | +0.23% to +5.65% |
| Optimization | Compiled entry | 15/15 | 1.378× | 1.356× | +1.65% | -0.33% to +4.54% |
| Holdout | Complete call | 15/15 | 5.434× | 5.527× | -1.70% | -3.10% to +0.95% |
| Holdout | Compiled entry | 15/15 | 5.388× | 5.444× | -1.02% | -2.93% to +2.43% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 5/15 | 5/15 | seidel-2d (0.992×), nussinov (0.888×), gemm (0.795×), doitgen (0.771×), covariance (0.746×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 4/15 | 3/15 | seidel-2d (0.989×), nussinov (0.896×), doitgen (0.738×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.245× | 3.263× | -0.55% | 3.066× | 3.229× | -5.03% |
| mvt | 2.036× | 2.148× | -5.19% | 1.419× | 1.419× | +0.00% |
| deriche | 2.087× | 2.114× | -1.25% | 2.136× | 2.144× | -0.38% |
| cholesky | 1.569× | 1.617× | -2.98% | 1.432× | 1.420× | +0.89% |
| durbin | 1.421× | 1.434× | -0.90% | 1.532× | 1.516× | +1.04% |
| 3mm | 1.539× | 1.430× | +7.64% | 1.764× | 1.756× | +0.46% |
| 2mm | 1.339× | 1.358× | -1.40% | 2.334× | 2.320× | +0.57% |
| bicg | 1.159× | 1.219× | -4.99% | 1.111× | 1.097× | +1.28% |
| correlation | 1.162× | 1.149× | +1.15% | 1.208× | 1.168× | +3.39% |
| atax | 1.338× | 1.024× | +30.64% | 1.750× | 1.334× | +31.22% |
| seidel-2d | 0.993× | 0.992× | +0.14% | 0.985× | 0.989× | -0.36% |
| nussinov | 0.951× | 0.888× | +7.14% | 0.842× | 0.896× | -6.03% |
| gemm | 0.810× | 0.795× | +1.86% | 1.000× | 1.000× | -0.01% |
| doitgen | 0.825× | 0.771× | +7.03% | 0.697× | 0.738× | -5.59% |
| covariance | 0.737× | 0.746× | -1.27% | 1.080× | 1.000× | +8.02% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.945× | 22.900× | +0.20% | 23.432× | 23.585× | -0.65% |
| ludcmp | 20.847× | 20.557× | +1.41% | 23.161× | 23.154× | +0.03% |
| adi | 20.282× | 20.191× | +0.45% | 20.448× | 20.419× | +0.14% |
| jacobi-2d | 15.792× | 15.641× | +0.97% | 14.885× | 14.661× | +1.53% |
| jacobi-1d | 11.804× | 11.606× | +1.71% | 9.967× | 9.694× | +2.82% |
| heat-3d | 9.787× | 9.923× | -1.37% | 9.963× | 9.973× | -0.11% |
| floyd-warshall | 8.677× | 8.667× | +0.12% | 7.660× | 7.734× | -0.96% |
| fdtd-2d | 7.420× | 7.256× | +2.26% | 7.225× | 7.159× | +0.92% |
| gemver | 3.709× | 3.639× | +1.92% | 3.345× | 3.253× | +2.82% |
| symm | 1.970× | 2.518× | -21.74% | 1.799× | 1.833× | -1.88% |
| gesummv | 1.853× | 1.973× | -6.08% | 2.204× | 2.490× | -11.47% |
| syr2k | 1.806× | 1.844× | -2.06% | 1.678× | 1.704× | -1.48% |
| trisolv | 1.598× | 1.570× | +1.78% | 1.883× | 1.961× | -4.01% |
| trmm | 1.598× | 1.567× | +2.01% | 1.800× | 1.807× | -0.37% |
| syrk | 1.492× | 1.555× | -4.07% | 1.369× | 1.393× | -1.71% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.543× | 1.580× | -2.34% |
| 3mm | 1.385× | 1.344× | +3.04% |
| gemm | 0.619× | 0.698× | -11.34% |
| doitgen | 0.662× | 0.662× | -0.05% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | gemm (0.698×), doitgen (0.662×) |
| Holdout | 0/15 | — | — | No direct measurement |
