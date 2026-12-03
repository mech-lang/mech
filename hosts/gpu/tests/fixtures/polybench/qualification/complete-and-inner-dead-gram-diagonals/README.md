# Complete-call and compiled-entry PolyBench timings

The optimization set selected omitting the standalone Gram dots for diagonals replaced by the sole consumer. The independent holdout ran after PR #1001 commit `741bfdcd3e` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were correlation. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `a7fbcb6f6db7e136c6d559aa01a505fdbf4b018f`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.256× | 1.234× | +1.78% | -1.37% to +5.51% |
| Optimization | Compiled entry | 15/15 | 1.249× | 1.260× | -0.91% | -2.96% to +1.88% |
| Holdout | Complete call | 15/15 | 5.607× | 5.502× | +1.91% | -0.23% to +4.01% |
| Holdout | Compiled entry | 15/15 | 5.479× | 5.507× | -0.51% | -3.16% to +1.04% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 6/15 | 6/15 | deriche (0.992×), seidel-2d (0.980×), nussinov (0.897×), covariance (0.823×), doitgen (0.821×), gemm (0.807×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 5/15 | 5/15 | deriche (0.993×), seidel-2d (0.989×), gemm (0.975×), nussinov (0.871×), doitgen (0.712×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.378× | 3.347× | +0.91% | 3.225× | 3.201× | +0.76% |
| 3mm | 2.350× | 2.295× | +2.42% | 1.846× | 1.931× | -4.42% |
| mvt | 2.241× | 2.112× | +6.13% | 1.390× | 1.374× | +1.17% |
| cholesky | 1.508× | 1.502× | +0.44% | 1.354× | 1.387× | -2.42% |
| 2mm | 1.333× | 1.272× | +4.82% | 2.422× | 2.265× | +6.91% |
| durbin | 1.218× | 1.219× | -0.03% | 1.222× | 1.270× | -3.75% |
| bicg | 1.253× | 1.193× | +5.04% | 1.042× | 1.222× | -14.78% |
| atax | 1.084× | 1.060× | +2.21% | 1.173× | 1.190× | -1.39% |
| correlation | 1.081× | 1.026× | +5.42% | 1.144× | 1.070× | +6.93% |
| deriche | 0.971× | 0.992× | -2.08% | 0.986× | 0.993× | -0.73% |
| seidel-2d | 0.996× | 0.980× | +1.63% | 0.979× | 0.989× | -1.06% |
| nussinov | 0.957× | 0.897× | +6.79% | 0.868× | 0.871× | -0.34% |
| covariance | 0.800× | 0.823× | -2.73% | 1.023× | 1.028× | -0.46% |
| doitgen | 0.797× | 0.821× | -2.90% | 0.733× | 0.712× | +2.88% |
| gemm | 0.802× | 0.807× | -0.60% | 0.965× | 0.975× | -1.01% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.979× | 22.890× | +0.39% | 24.382× | 23.946× | +1.82% |
| adi | 20.339× | 20.255× | +0.41% | 20.549× | 20.377× | +0.84% |
| ludcmp | 19.742× | 19.684× | +0.30% | 23.200× | 22.713× | +2.15% |
| jacobi-2d | 15.660× | 15.560× | +0.64% | 14.704× | 14.541× | +1.12% |
| jacobi-1d | 10.781× | 10.690× | +0.85% | 9.873× | 9.781× | +0.94% |
| heat-3d | 10.012× | 10.126× | -1.13% | 9.930× | 10.041× | -1.10% |
| floyd-warshall | 8.642× | 8.682× | -0.45% | 7.516× | 7.659× | -1.86% |
| fdtd-2d | 7.400× | 7.316× | +1.15% | 7.146× | 7.188× | -0.58% |
| gemver | 3.901× | 3.889× | +0.33% | 3.711× | 3.856× | -3.76% |
| symm | 2.784× | 2.114× | +31.73% | 1.912× | 1.825× | +4.78% |
| gesummv | 2.038× | 1.999× | +1.96% | 2.431× | 2.490× | -2.38% |
| syr2k | 1.828× | 1.838× | -0.51% | 1.736× | 1.676× | +3.56% |
| trisolv | 1.666× | 1.680× | -0.81% | 2.040× | 2.100× | -2.83% |
| trmm | 1.661× | 1.677× | -0.90% | 1.586× | 1.803× | -12.02% |
| syrk | 1.524× | 1.543× | -1.28% | 1.380× | 1.341× | +2.88% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.478× | 1.489× | -0.73% |
| 3mm | 1.413× | 1.318× | +7.26% |
| atax | 1.048× | 0.967× | +8.36% |
| doitgen | 0.687× | 0.694× | -0.99% |
| gemm | 0.673× | 0.673× | +0.00% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 2/5 | 3/5 | atax (0.967×), doitgen (0.694×), gemm (0.673×) |
| Holdout | 0/15 | — | — | No direct measurement |
