# Complete-call and compiled-entry PolyBench timings

The optimization set selected lowering source-proved rectangles with runtime row bounds. The independent holdout ran after PR #1001 commit `2c05a16f9c` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were correlation. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 10 original Objects and 10 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 10 programs and prepared executables for 10.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `8e7ec03f39c1c8b0d1cea4f99e920dc59f22f0cf`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.352× | 1.375× | -1.66% | -5.18% to +1.89% |
| Optimization | Compiled entry | 15/15 | 1.431× | 1.426× | +0.32% | -1.80% to +2.09% |
| Holdout | Complete call | 15/15 | 6.435× | 5.557× | +15.80% | +14.66% to +18.28% |
| Holdout | Compiled entry | 15/15 | 6.608× | 5.570× | +18.63% | +17.31% to +20.22% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 4/15 | 4/15 | doitgen (0.905×), nussinov (0.819×), gemm (0.818×), covariance (0.759×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 3/15 | 3/15 | gemm (0.951×), nussinov (0.874×), doitgen (0.729×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 4.244× | 4.173× | +1.71% | 4.113× | 4.113× | -0.00% |
| deriche | 2.243× | 2.266× | -1.01% | 2.275× | 2.283× | -0.32% |
| mvt | 2.370× | 2.223× | +6.64% | 1.313× | 1.297× | +1.21% |
| 3mm | 1.722× | 1.654× | +4.10% | 1.832× | 1.798× | +1.86% |
| cholesky | 1.527× | 1.520× | +0.43% | 1.396× | 1.389× | +0.45% |
| durbin | 1.513× | 1.513× | +0.00% | 1.726× | 1.677× | +2.91% |
| atax | 1.337× | 1.375× | -2.73% | 1.689× | 1.689× | +0.02% |
| correlation | 1.430× | 1.373× | +4.16% | 1.530× | 1.560× | -1.92% |
| 2mm | 1.296× | 1.352× | -4.12% | 2.119× | 2.203× | -3.79% |
| bicg | 1.080× | 1.218× | -11.32% | 1.141× | 1.098× | +3.85% |
| seidel-2d | 1.029× | 1.037× | -0.74% | 1.027× | 1.025× | +0.23% |
| doitgen | 0.768× | 0.905× | -15.16% | 0.729× | 0.729× | +0.00% |
| nussinov | 0.818× | 0.819× | -0.08% | 0.915× | 0.874× | +4.67% |
| gemm | 0.823× | 0.818× | +0.58% | 0.926× | 0.951× | -2.61% |
| covariance | 0.721× | 0.759× | -4.95% | 1.005× | 1.019× | -1.40% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 27.462× | 27.829× | -1.32% | 28.427× | 28.497× | -0.24% |
| ludcmp | 23.444× | 23.481× | -0.16% | 27.297× | 27.737× | -1.59% |
| adi | 20.216× | 20.144× | +0.36% | 20.169× | 20.249× | -0.40% |
| jacobi-2d | 28.017× | 14.691× | +90.71% | 27.685× | 14.748× | +87.72% |
| heat-3d | 10.510× | 10.379× | +1.26% | 10.254× | 10.346× | -0.89% |
| jacobi-1d | 10.007× | 10.190× | -1.80% | 9.668× | 9.525× | +1.50% |
| floyd-warshall | 7.573× | 7.720× | -1.91% | 8.085× | 8.089× | -0.05% |
| fdtd-2d | 7.387× | 7.339× | +0.65% | 7.370× | 7.357× | +0.17% |
| gemver | 3.564× | 3.713× | -4.02% | 3.364× | 3.364× | +0.00% |
| gesummv | 1.903× | 2.083× | -8.67% | 2.469× | 2.510× | -1.64% |
| trmm | 3.246× | 1.946× | +66.79% | 2.664× | 1.724× | +54.57% |
| symm | 2.948× | 1.871× | +57.55% | 2.941× | 1.509× | +94.95% |
| syr2k | 2.481× | 1.811× | +36.98% | 2.466× | 1.704× | +44.71% |
| trisolv | 1.543× | 1.612× | -4.26% | 2.061× | 2.021× | +2.01% |
| syrk | 2.518× | 1.560× | +61.40% | 2.362× | 1.473× | +60.32% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Payload work in the five changed holdout programs

These are the untimed complete invocations from the compact-entry qualification. The heap reports payload requests and its own copied bytes. Original and decoded Objects agree on the counters.

| Program | Previous requests | Current requests | Previous copied bytes | Current copied bytes |
|---|---:|---:|---:|---:|
| jacobi-2d | 1,480 | 40 | 297,600 | 0 |
| trmm | 29 | 3 | 4,960 | 0 |
| symm | 31 | 5 | 4,960 | 0 |
| syr2k | 46 | 10 | 7,440 | 0 |
| syrk | 42 | 6 | 7,440 | 0 |

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.455× | 1.398× | +4.06% |
| 3mm | 1.279× | 1.287× | -0.59% |
| gemm | 0.660× | 0.651× | +1.46% |
| doitgen | 0.640× | 0.640× | +0.00% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | gemm (0.651×), doitgen (0.640×) |
| Holdout | 0/15 | — | — | No direct measurement |
