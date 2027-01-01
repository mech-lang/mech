# Complete-call and compiled-entry PolyBench timings

The optimization set selected six-row SIMD groups for exact shared matrix-vector geometry with less auxiliary traffic. The fixed holdout ran after PR #1001 commit `c4bdd1261d` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. Both Mech arms are linked against the same compact runtime. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were bicg, mvt. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `7bb37abc712b13ced52a873a964a7a29d158e540`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.123× | 1.108× | +1.40% | -2.12% to +5.21% |
| Optimization | Compiled entry | 15/15 | 1.150× | 1.128× | +1.95% | +0.26% to +3.52% |
| Holdout | Complete call | 15/15 | 5.584× | 5.573× | +0.19% | -1.00% to +1.84% |
| Holdout | Compiled entry | 15/15 | 5.482× | 5.507× | -0.47% | -1.79% to +0.76% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 8/15 | 8/15 | seidel-2d (0.992×), deriche (0.978×), bicg (0.964×), nussinov (0.881×), atax (0.853×), gemm (0.780×), covariance (0.752×), doitgen (0.747×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 8/15 | 8/15 | covariance (0.991×), seidel-2d (0.989×), correlation (0.980×), gemm (0.950×), cholesky (0.890×), bicg (0.871×), nussinov (0.857×), doitgen (0.701×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| 3mm | 2.232× | 2.269× | -1.65% | 1.805× | 1.822× | -0.93% |
| gramschmidt | 2.090× | 2.018× | +3.57% | 1.597× | 1.603× | -0.38% |
| mvt | 1.889× | 1.944× | -2.81% | 1.431× | 1.362× | +5.04% |
| 2mm | 1.312× | 1.321× | -0.72% | 2.392× | 2.329× | +2.70% |
| durbin | 1.216× | 1.230× | -1.13% | 1.250× | 1.317× | -5.04% |
| cholesky | 1.031× | 1.031× | +0.01% | 0.906× | 0.890× | +1.82% |
| correlation | 0.970× | 1.013× | -4.20% | 0.965× | 0.980× | -1.53% |
| seidel-2d | 0.992× | 0.992× | -0.06% | 0.989× | 0.989× | +0.06% |
| deriche | 0.980× | 0.978× | +0.15% | 0.988× | 1.015× | -2.60% |
| bicg | 1.095× | 0.964× | +13.54% | 1.000× | 0.871× | +14.75% |
| nussinov | 0.916× | 0.881× | +4.02% | 0.939× | 0.857× | +9.47% |
| atax | 0.854× | 0.853× | +0.03% | 1.110× | 1.164× | -4.65% |
| gemm | 0.810× | 0.780× | +3.85% | 0.995× | 0.950× | +4.75% |
| covariance | 0.761× | 0.752× | +1.26% | 1.038× | 0.991× | +4.72% |
| doitgen | 0.795× | 0.747× | +6.43% | 0.722× | 0.701× | +2.97% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.288× | 23.183× | +0.45% | 23.361× | 23.436× | -0.32% |
| adi | 20.348× | 20.455× | -0.52% | 20.139× | 20.255× | -0.57% |
| ludcmp | 20.192× | 20.407× | -1.06% | 22.731× | 22.912× | -0.79% |
| jacobi-2d | 15.753× | 15.739× | +0.09% | 14.522× | 14.414× | +0.75% |
| jacobi-1d | 11.523× | 10.953× | +5.21% | 10.348× | 10.148× | +1.96% |
| heat-3d | 9.747× | 9.957× | -2.10% | 9.918× | 9.929× | -0.11% |
| floyd-warshall | 8.676× | 8.729× | -0.60% | 7.748× | 7.706× | +0.54% |
| fdtd-2d | 7.355× | 7.473× | -1.58% | 7.328× | 7.258× | +0.96% |
| gemver | 3.889× | 3.741× | +3.97% | 3.470× | 3.531× | -1.71% |
| trmm | 1.969× | 1.985× | -0.77% | 1.556× | 1.576× | -1.26% |
| symm | 1.952× | 1.963× | -0.60% | 1.761× | 1.784× | -1.27% |
| gesummv | 1.881× | 1.934× | -2.73% | 2.404× | 2.553× | -5.84% |
| syr2k | 1.808× | 1.853× | -2.41% | 1.757× | 1.722× | +2.03% |
| trisolv | 1.905× | 1.764× | +7.99% | 2.134× | 2.111× | +1.06% |
| syrk | 1.528× | 1.556× | -1.80% | 1.563× | 1.598× | -2.21% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.524× | 1.512× | +0.81% |
| 3mm | 1.364× | 1.381× | -1.21% |
| atax | 0.965× | 0.948× | +1.83% |
| doitgen | 0.644× | 0.658× | -2.10% |
| gemm | 0.691× | 0.632× | +9.28% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.948×), doitgen (0.658×), gemm (0.632×) |
| Holdout | 0/15 | — | — | No direct measurement |
