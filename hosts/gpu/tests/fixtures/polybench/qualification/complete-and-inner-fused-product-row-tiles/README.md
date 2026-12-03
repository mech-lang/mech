# Complete-call and compiled-entry PolyBench timings

The optimization set selected row-band forwarding between proved ordered products with pointwise epilogues. The fixed holdout ran after PR #1001 commit `0c2025c53c` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. Both Mech arms are linked against the same compact runtime. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were 2mm. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `7a29427d220ff2dbcfdd6a4f4859410a1a8f0af5`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.054× | 1.058× | -0.42% | -2.67% to +1.67% |
| Optimization | Compiled entry | 15/15 | 1.138× | 1.112× | +2.39% | +0.43% to +4.07% |
| Holdout | Complete call | 15/15 | 5.543× | 5.565× | -0.40% | -1.48% to +1.04% |
| Holdout | Compiled entry | 15/15 | 5.493× | 5.462× | +0.57% | -1.28% to +2.16% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 9/15 | seidel-2d (0.994×), bicg (0.989×), deriche (0.982×), atax (0.905×), correlation (0.887×), nussinov (0.886×), gemm (0.844×), doitgen (0.776×), covariance (0.752×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 7/15 | 8/15 | deriche (0.993×), seidel-2d (0.990×), bicg (0.972×), gemm (0.946×), nussinov (0.921×), correlation (0.911×), cholesky (0.880×), doitgen (0.778×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 2.030× | 2.036× | -0.29% | 1.577× | 1.637× | -3.64% |
| mvt | 1.930× | 1.805× | +6.91% | 1.300× | 1.317× | -1.28% |
| 2mm | 1.348× | 1.486× | -9.29% | 2.202× | 1.678× | +31.22% |
| durbin | 1.184× | 1.132× | +4.63% | 1.279× | 1.279× | +0.00% |
| 3mm | 1.029× | 1.094× | -5.88% | 1.714× | 1.747× | -1.92% |
| cholesky | 0.987× | 1.024× | -3.63% | 0.924× | 0.880× | +5.03% |
| seidel-2d | 0.994× | 0.994× | +0.06% | 1.004× | 0.990× | +1.44% |
| bicg | 0.921× | 0.989× | -6.82% | 0.957× | 0.972× | -1.46% |
| deriche | 0.989× | 0.982× | +0.65% | 0.992× | 0.993× | -0.07% |
| atax | 0.881× | 0.905× | -2.62% | 1.178× | 1.142× | +3.15% |
| correlation | 0.912× | 0.887× | +2.82% | 0.970× | 0.911× | +6.50% |
| nussinov | 0.888× | 0.886× | +0.17% | 0.919× | 0.921× | -0.24% |
| gemm | 0.843× | 0.844× | -0.01% | 0.976× | 0.946× | +3.11% |
| doitgen | 0.847× | 0.776× | +9.11% | 0.743× | 0.778× | -4.48% |
| covariance | 0.749× | 0.752× | -0.43% | 1.051× | 1.023× | +2.74% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.224× | 23.192× | +0.14% | 23.534× | 23.782× | -1.04% |
| adi | 20.161× | 20.366× | -1.01% | 20.551× | 20.739× | -0.91% |
| ludcmp | 19.649× | 19.842× | -0.97% | 23.758× | 23.865× | -0.45% |
| jacobi-2d | 15.608× | 15.670× | -0.40% | 14.016× | 14.030× | -0.10% |
| jacobi-1d | 10.917× | 10.962× | -0.41% | 9.593× | 9.412× | +1.92% |
| heat-3d | 9.953× | 9.944× | +0.10% | 10.001× | 10.005× | -0.04% |
| floyd-warshall | 8.798× | 8.715× | +0.94% | 7.607× | 7.806× | -2.54% |
| fdtd-2d | 7.377× | 7.374× | +0.04% | 7.467× | 7.363× | +1.41% |
| gemver | 3.813× | 3.707× | +2.86% | 3.507× | 3.330× | +5.31% |
| gesummv | 1.974× | 2.066× | -4.45% | 2.641× | 2.501× | +5.59% |
| trmm | 1.925× | 2.015× | -4.49% | 1.571× | 1.494× | +5.21% |
| symm | 1.940× | 1.905× | +1.88% | 1.768× | 1.893× | -6.56% |
| syr2k | 1.807× | 1.859× | -2.78% | 1.712× | 1.730× | -1.09% |
| trisolv | 1.701× | 1.686× | +0.89% | 2.040× | 2.079× | -1.89% |
| syrk | 1.636× | 1.605× | +1.97% | 1.585× | 1.515× | +4.60% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.554× | 1.494× | +4.07% |
| 3mm | 1.138× | 1.163× | -2.11% |
| atax | 0.848× | 1.017× | -16.64% |
| doitgen | 0.646× | 0.667× | -3.10% |
| gemm | 0.649× | 0.649× | +0.02% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 2/5 | doitgen (0.667×), gemm (0.649×) |
| Holdout | 0/15 | — | — | No direct measurement |
