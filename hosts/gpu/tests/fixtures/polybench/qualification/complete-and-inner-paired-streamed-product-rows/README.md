# Complete-call and compiled-entry PolyBench timings

The optimization set selected two source-ordered producer rows per streamed product output pass. The independent holdout ran after PR #1001 commit `206f386716` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were atax. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `b539ba5afc27aec30626eebc49c82c8e73374d0c`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.195× | 1.182× | +1.13% | -3.42% to +4.49% |
| Optimization | Compiled entry | 15/15 | 1.204× | 1.220× | -1.30% | -3.07% to +0.81% |
| Holdout | Complete call | 15/15 | 5.336× | 5.470× | -2.45% | -4.67% to -0.00% |
| Holdout | Compiled entry | 15/15 | 5.435× | 5.494× | -1.07% | -2.57% to +0.28% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 6/15 | 8/15 | deriche (0.994×), seidel-2d (0.994×), correlation (0.979×), atax (0.963×), doitgen (0.924×), nussinov (0.906×), gemm (0.778×), covariance (0.758×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 6/15 | 5/15 | gemm (0.995×), seidel-2d (0.988×), deriche (0.988×), nussinov (0.903×), doitgen (0.705×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.029× | 3.000× | +0.97% | 2.470× | 2.494× | -0.97% |
| mvt | 2.143× | 2.178× | -1.61% | 1.366× | 1.433× | -4.66% |
| 3mm | 1.949× | 1.516× | +28.62% | 1.842× | 1.825× | +0.92% |
| cholesky | 1.495× | 1.485× | +0.69% | 1.305× | 1.299× | +0.47% |
| 2mm | 1.315× | 1.306× | +0.71% | 2.293× | 2.280× | +0.54% |
| durbin | 1.184× | 1.263× | -6.25% | 1.242× | 1.242× | -0.03% |
| bicg | 1.177× | 1.094× | +7.59% | 1.027× | 1.068× | -3.83% |
| deriche | 1.019× | 0.994× | +2.45% | 0.996× | 0.988× | +0.81% |
| seidel-2d | 0.991× | 0.994× | -0.24% | 0.989× | 0.988× | +0.06% |
| correlation | 0.958× | 0.979× | -2.12% | 0.960× | 1.050× | -8.52% |
| atax | 1.025× | 0.963× | +6.48% | 1.214× | 1.178× | +3.02% |
| doitgen | 0.754× | 0.924× | -18.37% | 0.712× | 0.705× | +1.00% |
| nussinov | 0.895× | 0.906× | -1.20% | 0.865× | 0.903× | -4.23% |
| gemm | 0.788× | 0.778× | +1.28% | 0.930× | 0.995× | -6.47% |
| covariance | 0.790× | 0.758× | +4.11% | 1.043× | 1.010× | +3.28% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.215× | 23.496× | -1.20% | 24.043× | 24.158× | -0.48% |
| adi | 20.389× | 20.455× | -0.32% | 20.327× | 20.303× | +0.12% |
| ludcmp | 20.117× | 20.016× | +0.51% | 23.424× | 23.350× | +0.32% |
| jacobi-2d | 15.679× | 15.707× | -0.18% | 14.749× | 14.711× | +0.26% |
| jacobi-1d | 10.416× | 11.009× | -5.38% | 9.953× | 10.333× | -3.67% |
| heat-3d | 9.957× | 9.988× | -0.31% | 9.978× | 9.989× | -0.11% |
| floyd-warshall | 8.763× | 8.682× | +0.93% | 7.672× | 7.660× | +0.15% |
| fdtd-2d | 7.427× | 7.439× | -0.16% | 7.321× | 7.306× | +0.21% |
| gemver | 3.548× | 3.711× | -4.39% | 3.329× | 3.466× | -3.94% |
| symm | 2.018× | 2.236× | -9.74% | 1.727× | 1.784× | -3.19% |
| gesummv | 1.801× | 2.000× | -9.97% | 2.325× | 2.479× | -6.21% |
| syr2k | 1.803× | 1.863× | -3.23% | 1.725× | 1.737× | -0.73% |
| trmm | 1.636× | 1.690× | -3.23% | 1.727× | 1.647× | +4.86% |
| syrk | 1.541× | 1.490× | +3.45% | 1.335× | 1.350× | -1.16% |
| trisolv | 1.370× | 1.404× | -2.44% | 2.130× | 2.174× | -1.99% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.488× | 1.440× | +3.36% |
| 3mm | 1.353× | 1.294× | +4.52% |
| atax | 1.054× | 1.018× | +3.54% |
| gemm | 0.627× | 0.672× | -6.57% |
| doitgen | 0.694× | 0.667× | +4.15% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 2/5 | 2/5 | gemm (0.672×), doitgen (0.667×) |
| Holdout | 0/15 | — | — | No direct measurement |
