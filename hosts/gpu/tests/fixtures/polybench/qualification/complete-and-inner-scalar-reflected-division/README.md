# Complete-call and compiled-entry PolyBench timings

The optimization set selected sharing the source coefficient division across reflected scalar updates. The independent holdout ran after PR #1001 commit `eecfac8346` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were durbin. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `c1e6df1e795f354056d1c3f91077ef99b890a8b0`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.213× | 1.170× | +3.69% | +0.07% to +5.31% |
| Optimization | Compiled entry | 15/15 | 1.255× | 1.242× | +0.99% | -1.29% to +2.92% |
| Holdout | Complete call | 15/15 | 5.484× | 5.443× | +0.76% | -1.73% to +2.14% |
| Holdout | Compiled entry | 15/15 | 5.448× | 5.456× | -0.16% | -2.29% to +1.29% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 7/15 | 8/15 | seidel-2d (0.993×), deriche (0.977×), correlation (0.966×), atax (0.927×), nussinov (0.895×), gemm (0.884×), doitgen (0.767×), covariance (0.766×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 5/15 | 6/15 | deriche (0.991×), seidel-2d (0.987×), gemm (0.980×), correlation (0.976×), nussinov (0.877×), doitgen (0.729×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.167× | 3.168× | -0.01% | 3.214× | 3.092× | +3.94% |
| mvt | 2.142× | 2.071× | +3.43% | 1.475× | 1.559× | -5.43% |
| 3mm | 2.245× | 1.533× | +46.47% | 1.831× | 1.807× | +1.34% |
| cholesky | 1.526× | 1.515× | +0.68% | 1.405× | 1.396× | +0.69% |
| 2mm | 1.295× | 1.250× | +3.55% | 2.375× | 2.375× | +0.00% |
| bicg | 1.093× | 1.209× | -9.62% | 1.097× | 1.056× | +3.95% |
| durbin | 1.253× | 1.133× | +10.56% | 1.283× | 1.250× | +2.69% |
| seidel-2d | 0.991× | 0.993× | -0.26% | 0.988× | 0.987× | +0.12% |
| deriche | 0.989× | 0.977× | +1.16% | 1.004× | 0.991× | +1.40% |
| correlation | 0.970× | 0.966× | +0.42% | 0.980× | 0.976× | +0.49% |
| atax | 1.013× | 0.927× | +9.25% | 1.133× | 1.133× | +0.00% |
| nussinov | 0.904× | 0.895× | +1.03% | 0.882× | 0.877× | +0.52% |
| gemm | 0.818× | 0.884× | -7.45% | 0.965× | 0.980× | -1.54% |
| doitgen | 0.822× | 0.767× | +7.18% | 0.757× | 0.729× | +3.82% |
| covariance | 0.753× | 0.766× | -1.64% | 1.038× | 1.005× | +3.28% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.584× | 23.712× | -0.54% | 22.659× | 22.588× | +0.31% |
| adi | 20.409× | 20.418× | -0.04% | 20.477× | 20.525× | -0.23% |
| ludcmp | 19.869× | 19.806× | +0.32% | 22.363× | 22.175× | +0.85% |
| jacobi-2d | 15.373× | 15.404× | -0.20% | 14.648× | 14.579× | +0.47% |
| jacobi-1d | 10.722× | 10.769× | -0.44% | 9.640× | 9.548× | +0.96% |
| heat-3d | 9.987× | 9.948× | +0.39% | 9.940× | 9.939× | +0.01% |
| floyd-warshall | 8.819× | 8.873× | -0.61% | 7.680× | 7.627× | +0.69% |
| fdtd-2d | 7.418× | 7.397× | +0.29% | 7.546× | 7.299× | +3.38% |
| gemver | 3.840× | 3.840× | -0.01% | 3.340× | 3.285× | +1.67% |
| symm | 2.238× | 2.143× | +4.43% | 1.832× | 1.913× | -4.22% |
| gesummv | 1.986× | 2.043× | -2.80% | 2.675× | 2.389× | +11.98% |
| syr2k | 1.752× | 1.870× | -6.31% | 1.700× | 1.741× | -2.36% |
| trmm | 1.609× | 1.562× | +3.02% | 1.697× | 1.908× | -11.04% |
| syrk | 1.572× | 1.516× | +3.70% | 1.357× | 1.388× | -2.26% |
| trisolv | 1.567× | 1.409× | +11.19% | 2.042× | 2.062× | -0.99% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.542× | 1.446× | +6.66% |
| 3mm | 1.288× | 1.272× | +1.27% |
| atax | 1.016× | 1.033× | -1.63% |
| gemm | 0.650× | 0.675× | -3.68% |
| doitgen | 0.651× | 0.651× | +0.00% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 2/5 | 2/5 | gemm (0.675×), doitgen (0.651×) |
| Holdout | 0/15 | — | — | No direct measurement |
