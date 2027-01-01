# Complete-call and compiled-entry PolyBench timings

The optimization set selected eliminating proved dead literal seeds from fixed private recurrences. The independent holdout ran after PR #1001 commit `bf2321b54b` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were deriche. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `35ede4c7b3944468227d5a7ea00c734f52c0a0b5`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.239× | 1.259× | -1.59% | -4.09% to +2.46% |
| Optimization | Compiled entry | 15/15 | 1.330× | 1.302× | +2.14% | +0.55% to +3.95% |
| Holdout | Complete call | 15/15 | 5.451× | 5.453× | -0.04% | -2.15% to +2.18% |
| Holdout | Compiled entry | 15/15 | 5.520× | 5.465× | +1.00% | -1.32% to +2.01% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 6/15 | 5/15 | seidel-2d (0.993×), nussinov (0.876×), doitgen (0.841×), gemm (0.827×), covariance (0.755×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 4/15 | 4/15 | seidel-2d (0.988×), gemm (0.946×), nussinov (0.879×), doitgen (0.757×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.102× | 3.188× | -2.68% | 3.023× | 3.142× | -3.77% |
| mvt | 2.121× | 2.138× | -0.79% | 1.464× | 1.428× | +2.52% |
| 3mm | 1.549× | 2.087× | -25.76% | 1.808× | 1.966× | -8.04% |
| deriche | 2.143× | 1.691× | +26.74% | 2.212× | 1.760× | +25.69% |
| cholesky | 1.500× | 1.529× | -1.90% | 1.392× | 1.405× | -0.90% |
| 2mm | 1.330× | 1.285× | +3.47% | 2.321× | 2.272× | +2.15% |
| durbin | 1.187× | 1.162× | +2.14% | 1.258× | 1.194× | +5.38% |
| bicg | 1.123× | 1.123× | -0.02% | 1.042× | 1.083× | -3.85% |
| correlation | 1.036× | 1.080× | -4.06% | 1.175× | 1.165× | +0.84% |
| atax | 0.989× | 1.036× | -4.55% | 1.086× | 1.103× | -1.54% |
| seidel-2d | 0.994× | 0.993× | +0.08% | 0.991× | 0.988× | +0.28% |
| nussinov | 0.894× | 0.876× | +2.13% | 0.931× | 0.879× | +5.97% |
| doitgen | 0.794× | 0.841× | -5.61% | 0.750× | 0.757× | -0.90% |
| gemm | 0.788× | 0.827× | -4.66% | 0.966× | 0.946× | +2.08% |
| covariance | 0.749× | 0.755× | -0.79% | 1.131× | 1.028× | +10.04% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.121× | 23.213× | -0.40% | 24.154× | 24.031× | +0.51% |
| adi | 20.157× | 20.337× | -0.89% | 20.504× | 21.456× | -4.43% |
| ludcmp | 19.946× | 19.821× | +0.63% | 22.489× | 22.533× | -0.19% |
| jacobi-2d | 15.616× | 15.616× | +0.00% | 14.912× | 14.746× | +1.12% |
| jacobi-1d | 11.190× | 11.287× | -0.86% | 9.876× | 9.831× | +0.46% |
| heat-3d | 10.024× | 9.924× | +1.01% | 9.910× | 9.933× | -0.23% |
| floyd-warshall | 8.713× | 8.816× | -1.17% | 7.539× | 7.606× | -0.88% |
| fdtd-2d | 7.309× | 7.339× | -0.41% | 7.268× | 7.262× | +0.08% |
| gemver | 4.013× | 4.125× | -2.73% | 3.829× | 3.780× | +1.29% |
| symm | 2.012× | 2.152× | -6.51% | 1.888× | 1.764× | +7.00% |
| syr2k | 1.814× | 1.817× | -0.18% | 1.704× | 1.726× | -1.28% |
| gesummv | 1.892× | 1.798× | +5.23% | 2.595× | 2.468× | +5.13% |
| trmm | 1.703× | 1.610× | +5.81% | 1.634× | 1.750× | -6.59% |
| syrk | 1.631× | 1.520× | +7.31% | 1.390× | 1.332× | +4.35% |
| trisolv | 1.397× | 1.493× | -6.39% | 2.084× | 1.896× | +9.92% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.433× | 1.457× | -1.67% |
| 3mm | 1.364× | 1.355× | +0.63% |
| atax | 0.903× | 0.967× | -6.64% |
| gemm | 0.631× | 0.670× | -5.81% |
| doitgen | 0.651× | 0.657× | -1.02% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.967×), gemm (0.670×), doitgen (0.657×) |
| Holdout | 0/15 | — | — | No direct measurement |
