# Complete-call and compiled-entry PolyBench timings

The optimization set selected sharing an admitted row span across checked folds and pairing ordered products from opposing vector streams. The independent holdout ran after PR #1001 commit `1af73fbd65` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were cholesky, durbin. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `ac399b939ecb5a399ef8210fbda8f41f16eae3b5`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.350× | 1.315× | +2.69% | -0.63% to +6.15% |
| Optimization | Compiled entry | 15/15 | 1.565× | 1.537× | +1.84% | +0.72% to +3.66% |
| Holdout | Complete call | 15/15 | 5.545× | 5.421× | +2.28% | -0.48% to +3.70% |
| Holdout | Compiled entry | 15/15 | 5.385× | 5.381× | +0.06% | -1.13% to +3.74% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 4/15 | 5/15 | seidel-2d (<1.000×), nussinov (0.884×), doitgen (0.873×), gemm (0.848×), covariance (0.733×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 3/15 | 3/15 | seidel-2d (0.995×), doitgen (0.930×), nussinov (0.892×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.220× | 3.328× | -3.23% | 3.398× | 3.424× | -0.77% |
| deriche | 2.120× | 2.145× | -1.16% | 2.196× | 2.204× | -0.37% |
| mvt | 2.291× | 2.130× | +7.56% | 1.792× | 1.779× | +0.72% |
| 3mm | 2.217× | 1.956× | +13.36% | 2.269× | 2.138× | +6.12% |
| cholesky | 1.655× | 1.553× | +6.58% | 1.484× | 1.445× | +2.76% |
| 2mm | 1.209× | 1.333× | -9.31% | 2.676× | 2.784× | -3.88% |
| durbin | 1.500× | 1.287× | +16.52% | 1.717× | 1.582× | +8.49% |
| correlation | 1.167× | 1.252× | -6.81% | 1.285× | 1.268× | +1.32% |
| bicg | 1.200× | 1.145× | +4.82% | 1.476× | 1.598× | -7.66% |
| atax | 1.150× | 1.115× | +3.12% | 1.441× | 1.338× | +7.70% |
| seidel-2d | 1.001× | 1.000× | +0.13% | 0.994× | 0.995× | -0.15% |
| nussinov | 0.901× | 0.884× | +1.90% | 0.898× | 0.892× | +0.70% |
| doitgen | 0.895× | 0.873× | +2.51% | 0.924× | 0.930× | -0.69% |
| gemm | 0.828× | 0.848× | -2.27% | 1.319× | 1.283× | +2.76% |
| covariance | 0.807× | 0.733× | +10.09% | 1.350× | 1.203× | +12.29% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.230× | 23.093× | +0.60% | 23.441× | 23.185× | +1.10% |
| adi | 20.430× | 20.385× | +0.22% | 20.569× | 20.333× | +1.16% |
| ludcmp | 20.220× | 20.116× | +0.52% | 22.901× | 22.894× | +0.03% |
| jacobi-2d | 15.442× | 15.515× | -0.47% | 14.615× | 14.533× | +0.56% |
| jacobi-1d | 10.303× | 10.484× | -1.72% | 9.905× | 9.904× | +0.01% |
| heat-3d | 9.943× | 10.012× | -0.69% | 9.896× | 9.937× | -0.41% |
| floyd-warshall | 8.721× | 8.716× | +0.06% | 7.623× | 7.575× | +0.64% |
| fdtd-2d | 7.500× | 7.392× | +1.47% | 7.298× | 7.310× | -0.17% |
| gemver | 3.814× | 3.745× | +1.86% | 3.338× | 3.326× | +0.34% |
| symm | 2.702× | 2.012× | +34.33% | 1.831× | 1.953× | -6.25% |
| gesummv | 1.916× | 1.902× | +0.75% | 2.231× | 2.160× | +3.31% |
| syr2k | 1.878× | 1.795× | +4.65% | 1.695× | 1.711× | -0.93% |
| trisolv | 1.592× | 1.634× | -2.59% | 2.079× | 2.039× | +1.95% |
| trmm | 1.641× | 1.602× | +2.44% | 1.603× | 1.609× | -0.40% |
| syrk | 1.496× | 1.536× | -2.58% | 1.368× | 1.364× | +0.29% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.430× | 1.421× | +0.68% |
| 3mm | 1.250× | 1.250× | +0.00% |
| atax | 0.939× | 1.000× | -6.07% |
| doitgen | 0.660× | 0.667× | -0.95% |
| gemm | 0.680× | 0.658× | +3.40% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (1.000×), doitgen (0.667×), gemm (0.658×) |
| Holdout | 0/15 | — | — | No direct measurement |
