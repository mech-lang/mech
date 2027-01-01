# Complete-call and compiled-entry PolyBench timings

The optimization set selected shared matrix-vector calculations on BiCG and MVT. The final compiler retains the previous Gram–Schmidt implementation after two complete-call measurements found the outlined variant slower. The independent holdout ran after PR #1001 commit `a8c2546764` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

BiCG and MVT were the only optimization programs whose complete-call executable bytes changed. The other 13 retained their exact pinned SHA-256 identities, including 3mm. All 15 programs contribute to the official geometric mean.

3mm again varied in the complete-call table. The same executable path measured 2.198× C as the current compiler in the preceding milestone and 1.564× C as the previous compiler here. The new copy measured 2.139× C. An independent study running only 3mm found that the preceding slowdown did not recur when the same two paths were compared in three new batches. The mixed-suite observations and isolated crossover leave the underlying source of variation unresolved. [3mm crossover](../three-mm-complete-crossover/README.md)

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `fb7311bd77b4c8452850b5c08642f8175a430fac`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.441× | 1.445× | -0.25% | -2.79% to +3.85% |
| Optimization | Compiled entry | 15/15 | 1.545× | 1.492× | +3.51% | +1.80% to +5.54% |
| Holdout | Complete call | 15/15 | 6.533× | 6.514× | +0.29% | -0.84% to +1.76% |
| Holdout | Compiled entry | 15/15 | 6.486× | 6.517× | -0.48% | -1.77% to +1.47% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 4/15 | 4/15 | nussinov (0.884×), gemm (0.826×), covariance (0.825×), doitgen (0.824×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 3/15 | 3/15 | gemm (0.986×), nussinov (0.898×), doitgen (0.744×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 4.250× | 4.227× | +0.54% | 4.011× | 4.170× | -3.81% |
| deriche | 2.831× | 2.841× | -0.38% | 2.904× | 2.887× | +0.60% |
| mvt | 2.722× | 2.426× | +12.18% | 2.031× | 1.412× | +43.79% |
| 3mm | 1.564× | 2.139× | -26.90% | 1.758× | 1.734× | +1.40% |
| cholesky | 1.543× | 1.553× | -0.62% | 1.503× | 1.481× | +1.47% |
| durbin | 1.557× | 1.468× | +6.04% | 1.657× | 1.767× | -6.20% |
| correlation | 1.407× | 1.435× | -1.98% | 1.546× | 1.588× | -2.63% |
| atax | 1.404× | 1.404× | +0.00% | 1.714× | 1.666× | +2.88% |
| 2mm | 1.313× | 1.357× | -3.28% | 2.279× | 2.256× | +1.04% |
| bicg | 1.364× | 1.250× | +9.14% | 1.419× | 1.163× | +22.04% |
| seidel-2d | 1.033× | 1.031× | +0.20% | 1.027× | 1.028× | -0.09% |
| nussinov | 0.987× | 0.884× | +11.58% | 0.866× | 0.898× | -3.55% |
| gemm | 0.780× | 0.826× | -5.67% | 0.962× | 0.986× | -2.38% |
| covariance | 0.841× | 0.825× | +1.90% | 1.122× | 1.117× | +0.41% |
| doitgen | 0.824× | 0.824× | +0.00% | 0.796× | 0.744× | +7.05% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| jacobi-2d | 28.400× | 28.797× | -1.38% | 27.231× | 27.465× | -0.85% |
| lu | 27.073× | 27.538× | -1.69% | 29.006× | 28.727× | +0.97% |
| ludcmp | 23.725× | 23.819× | -0.39% | 27.183× | 27.043× | +0.52% |
| adi | 20.240× | 20.286× | -0.23% | 20.588× | 20.938× | -1.67% |
| heat-3d | 10.459× | 10.281× | +1.74% | 10.274× | 10.281× | -0.07% |
| jacobi-1d | 10.144× | 10.008× | +1.36% | 9.007× | 9.097× | -0.98% |
| floyd-warshall | 7.672× | 7.695× | -0.29% | 8.274× | 8.184× | +1.09% |
| fdtd-2d | 7.578× | 7.341× | +3.22% | 7.227× | 7.296× | -0.94% |
| gemver | 3.876× | 3.827× | +1.29% | 3.507× | 3.391× | +3.40% |
| trmm | 3.439× | 3.339× | +2.99% | 2.660× | 2.680× | -0.73% |
| symm | 2.899× | 2.863× | +1.25% | 2.786× | 2.682× | +3.87% |
| syrk | 2.571× | 2.575× | -0.15% | 2.367× | 2.379× | -0.49% |
| syr2k | 2.528× | 2.535× | -0.25% | 2.412× | 2.365× | +2.00% |
| gesummv | 1.903× | 2.014× | -5.53% | 2.145× | 2.218× | -3.28% |
| trisolv | 1.548× | 1.507× | +2.71% | 1.941× | 2.141× | -9.35% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.465× | 1.511× | -3.06% |
| 3mm | 1.341× | 1.310× | +2.41% |
| gemm | 0.654× | 0.682× | -4.17% |
| doitgen | 0.667× | 0.641× | +4.06% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | gemm (0.682×), doitgen (0.641×) |
| Holdout | 0/15 | — | — | No direct measurement |
