# Complete-call and compiled-entry PolyBench timings

The optimization set selected seeding the first streamed product update with positive zero in registers. The independent holdout ran after PR #1001 commit `f171c48618` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were atax. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `fef26024e3158ad4c3f080701fba32254ecbd815`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.190× | 1.192× | -0.16% | -3.51% to +4.50% |
| Optimization | Compiled entry | 15/15 | 1.243× | 1.246× | -0.27% | -2.14% to +2.32% |
| Holdout | Complete call | 15/15 | 5.519× | 5.490× | +0.54% | -1.04% to +2.49% |
| Holdout | Compiled entry | 15/15 | 5.489× | 5.491× | -0.03% | -3.24% to +3.33% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 7/15 | 8/15 | seidel-2d (0.993×), deriche (0.980×), correlation (0.962×), atax (0.917×), nussinov (0.903×), gemm (0.801×), doitgen (0.777×), covariance (0.756×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 5/15 | 6/15 | deriche (0.987×), seidel-2d (0.986×), gemm (0.985×), correlation (0.942×), nussinov (0.887×), doitgen (0.803×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.167× | 3.178× | -0.37% | 3.059× | 2.929× | +4.41% |
| 3mm | 1.648× | 2.321× | -29.00% | 1.880× | 1.889× | -0.47% |
| mvt | 1.873× | 1.826× | +2.59% | 1.366× | 1.350× | +1.24% |
| cholesky | 1.524× | 1.562× | -2.42% | 1.403× | 1.467× | -4.33% |
| durbin | 1.347× | 1.277× | +5.45% | 1.283× | 1.300× | -1.29% |
| 2mm | 1.278× | 1.235× | +3.55% | 2.320× | 2.436× | -4.74% |
| bicg | 1.188× | 1.153× | +3.04% | 1.142× | 1.085× | +5.24% |
| seidel-2d | 0.991× | 0.993× | -0.26% | 0.987× | 0.986× | +0.06% |
| deriche | 0.999× | 0.980× | +1.91% | 0.996× | 0.987× | +0.89% |
| correlation | 1.017× | 0.962× | +5.73% | 0.986× | 0.942× | +4.62% |
| atax | 0.976× | 0.917× | +6.45% | 1.133× | 1.100× | +3.02% |
| nussinov | 0.979× | 0.903× | +8.36% | 0.817× | 0.887× | -7.90% |
| gemm | 0.856× | 0.801× | +6.83% | 1.005× | 0.985× | +2.02% |
| doitgen | 0.735× | 0.777× | -5.45% | 0.754× | 0.803× | -6.13% |
| covariance | 0.741× | 0.756× | -2.07% | 1.028× | 1.023× | +0.46% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.958× | 23.158× | -0.86% | 23.919× | 23.346× | +2.45% |
| ludcmp | 20.384× | 20.113× | +1.34% | 23.340× | 23.267× | +0.31% |
| adi | 20.126× | 20.035× | +0.45% | 20.593× | 20.598× | -0.03% |
| jacobi-2d | 15.592× | 15.535× | +0.37% | 14.721× | 14.677× | +0.30% |
| jacobi-1d | 10.735× | 10.417× | +3.05% | 9.593× | 10.049× | -4.54% |
| heat-3d | 9.791× | 9.845× | -0.55% | 10.024× | 10.044× | -0.20% |
| floyd-warshall | 8.742× | 8.826× | -0.95% | 7.710× | 7.671× | +0.51% |
| fdtd-2d | 7.442× | 7.458× | -0.20% | 7.386× | 7.417× | -0.41% |
| gemver | 3.788× | 3.847× | -1.54% | 3.312× | 3.114× | +6.36% |
| symm | 2.030× | 2.170× | -6.43% | 1.793× | 1.749× | +2.55% |
| gesummv | 2.192× | 2.119× | +3.45% | 2.449× | 2.530× | -3.23% |
| syr2k | 1.837× | 1.865× | -1.54% | 1.750× | 1.760× | -0.54% |
| trmm | 1.616× | 1.593× | +1.46% | 1.712× | 1.795× | -4.64% |
| trisolv | 1.725× | 1.565× | +10.20% | 2.230× | 2.125× | +4.92% |
| syrk | 1.551× | 1.539× | +0.76% | 1.374× | 1.425× | -3.52% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.501× | 1.464× | +2.52% |
| 3mm | 1.396× | 1.379× | +1.24% |
| atax | 0.966× | 0.949× | +1.83% |
| doitgen | 0.667× | 0.667× | +0.00% |
| gemm | 0.636× | 0.665× | -4.44% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.949×), doitgen (0.667×), gemm (0.665×) |
| Holdout | 0/15 | — | — | No direct measurement |
