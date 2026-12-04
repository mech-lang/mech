# Complete-call and compiled-entry PolyBench timings

The optimization set selected centering fusion followed by an admitted borrowed transpose. The fixed holdout ran after PR #1001 commit `aa95aa4c2c` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Covariance is the only program with changed Objects and linked executables. The other 29 complete-call and compiled-entry workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Covariance removes its 224-byte sum and mean vectors. The fused reduction publishes the centered matrix to the existing borrowed transpose, and the same 812 scalar divisions are evaluated across SIMD lanes as in the baseline. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `121bd06248a99b612e13cbb11ec7db504e657ee0`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.036× | 1.030× | +0.60% | -2.06% to +3.13% |
| Optimization | Compiled entry | 15/15 | 1.070× | 1.080× | -0.91% | -2.42% to +1.55% |
| Holdout | Complete call | 15/15 | 5.485× | 5.538× | -0.96% | -2.21% to +0.60% |
| Holdout | Compiled entry | 15/15 | 5.418× | 5.420× | -0.03% | -1.79% to +1.37% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 10/15 | seidel-2d (0.994×), deriche (0.984×), cholesky (0.973×), correlation (0.927×), nussinov (0.912×), bicg (0.908×), gemm (0.849×), atax (0.848×), doitgen (0.824×), covariance (0.648×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 9/15 | 9/15 | deriche (0.997×), seidel-2d (0.986×), gemm (0.957×), correlation (0.950×), covariance (0.920×), cholesky (0.901×), nussinov (0.855×), bicg (0.771×), doitgen (0.726×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 2.025× | 2.037× | -0.59% | 1.626× | 1.637× | -0.72% |
| mvt | 1.579× | 1.526× | +3.45% | 1.032× | 1.180× | -12.53% |
| 2mm | 1.319× | 1.414× | -6.72% | 1.720× | 1.757× | -2.08% |
| durbin | 1.162× | 1.203× | -3.37% | 1.344× | 1.294× | +3.83% |
| 3mm | 1.030× | 1.053× | -2.26% | 1.828× | 1.776× | +2.91% |
| seidel-2d | 0.994× | 0.994× | -0.02% | 0.989× | 0.986× | +0.28% |
| deriche | 0.989× | 0.984× | +0.58% | 0.979× | 0.997× | -1.83% |
| cholesky | 0.983× | 0.973× | +1.03% | 0.889× | 0.901× | -1.38% |
| correlation | 0.952× | 0.927× | +2.78% | 0.940× | 0.950× | -1.04% |
| nussinov | 0.896× | 0.912× | -1.77% | 0.853× | 0.855× | -0.18% |
| bicg | 0.863× | 0.908× | -4.95% | 0.757× | 0.771× | -1.82% |
| gemm | 0.878× | 0.849× | +3.46% | 0.981× | 0.957× | +2.53% |
| atax | 0.937× | 0.848× | +10.42% | 1.053× | 1.140× | -7.68% |
| doitgen | 0.764× | 0.824× | -7.36% | 0.719× | 0.726× | -0.95% |
| covariance | 0.758× | 0.648× | +17.00% | 1.000× | 0.920× | +8.63% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.041× | 22.773× | +1.18% | 24.136× | 24.274× | -0.57% |
| adi | 20.181× | 20.042× | +0.69% | 20.398× | 20.621× | -1.08% |
| ludcmp | 19.908× | 19.787× | +0.61% | 22.802× | 22.771× | +0.14% |
| jacobi-2d | 15.724× | 15.687× | +0.24% | 14.397× | 14.336× | +0.42% |
| jacobi-1d | 9.834× | 9.958× | -1.25% | 9.821× | 9.366× | +4.86% |
| heat-3d | 9.862× | 9.908× | -0.47% | 9.986× | 9.927× | +0.59% |
| floyd-warshall | 8.820× | 8.803× | +0.19% | 7.613× | 7.620× | -0.09% |
| fdtd-2d | 7.481× | 7.439× | +0.57% | 7.335× | 7.298× | +0.50% |
| gemver | 3.889× | 3.877× | +0.31% | 3.297× | 3.319× | -0.67% |
| trmm | 2.047× | 2.111× | -3.00% | 1.340× | 1.547× | -13.41% |
| gesummv | 2.015× | 2.014× | +0.02% | 2.340× | 2.279× | +2.65% |
| symm | 1.904× | 1.892× | +0.62% | 1.907× | 1.814× | +5.12% |
| syr2k | 1.762× | 1.771× | -0.53% | 1.731× | 1.776× | -2.53% |
| trisolv | 1.647× | 1.736× | -5.12% | 2.224× | 2.102× | +5.83% |
| syrk | 1.482× | 1.610× | -7.92% | 1.515× | 1.527× | -0.75% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.612× | 1.600× | +0.77% |
| 3mm | 1.289× | 1.272× | +1.37% |
| atax | 0.946× | 0.946× | +0.00% |
| doitgen | 0.646× | 0.694× | -6.85% |
| gemm | 0.639× | 0.649× | -1.48% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.946×), doitgen (0.694×), gemm (0.649×) |
| Holdout | 0/15 | — | — | No direct measurement |
