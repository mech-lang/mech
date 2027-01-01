# Complete-call and compiled-entry PolyBench timings

The optimization set selected inline owner storage for updates to small, fixed-size F64 vectors. The fixed holdout ran after PR #1001 commit `21a18016f6` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Deriche and Durbin are the two changed programs in the optimization set. Across both sets, 25 programs keep byte-identical Objects and timing workers in the two compiler arms. Both arms use the current runtime. Compared with the previously published ATAX executables, the rebuilt baseline has different file hashes with identical loaded sections, addresses, branch code, entry metadata and fixups in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The optimized Durbin removes one physical 320-byte allocation and its free. Its 320-byte seed copy, logical reservation, reduction order and original output bits are preserved. The same runtime uses the original writable path for caller-funded storage and incompatible backing. Retain compiler-selected inline backing for eligible borrowed fixed F64 vector updates. Complete calls move from 1.140× to 0.956× C (+19.32%, 95% interval +13.63% to +23.46%). Compiled entry move from 1.221× to 1.070× C (+14.12%, 95% interval +8.89% to +17.69%). Deriche also emits the new helper, retains its allocation counts, and remains below C in the pooled matched comparisons. Complete call 0.979× to 0.978× C (+0.11%, 95% interval -0.95% to +1.49%). Compiled entry 0.981× to 0.976× C (+0.57%, 95% interval -0.51% to +1.43%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 12 original Objects and 12 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 12 programs and prepared executables for 12.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-inline-f64-cell-copy/README.md)

Compiler commit `b307d8856d27ddf76ad9ac21dc7a3796f2c62d58`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.910× | 0.900× | +1.06% | -1.31% to +3.23% |
| Optimization | Compiled entry | 15/15 | 1.022× | 1.017× | +0.39% | -2.07% to +4.26% |
| Holdout | Complete call | 15/15 | 5.531× | 5.546× | -0.27% | -1.16% to +1.08% |
| Holdout | Compiled entry | 15/15 | 5.456× | 5.447× | +0.15% | -0.91% to +2.26% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 11/15 | 11/15 | seidel-2d (0.993×), deriche (0.986×), nussinov (0.956×), durbin (0.935×), correlation (0.904×), 3mm (0.889×), gemm (0.850×), doitgen (0.815×), atax (0.692×), covariance (0.630×), bicg (0.614×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 11/15 | 11/15 | gemm (0.995×), seidel-2d (0.989×), deriche (0.979×), correlation (0.933×), cholesky (0.898×), covariance (0.884×), mvt (0.855×), nussinov (0.849×), atax (0.840×), bicg (0.761×), doitgen (0.734×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| 2mm | 1.168× | 1.224× | -4.58% | 1.953× | 1.917× | +1.85% |
| gramschmidt | 1.279× | 1.198× | +6.79% | 1.206× | 1.147× | +5.15% |
| cholesky | 0.986× | 1.044× | -5.51% | 0.889× | 0.898× | -1.06% |
| mvt | 1.069× | 1.035× | +3.24% | 0.839× | 0.855× | -1.95% |
| seidel-2d | 0.990× | 0.993× | -0.30% | 0.987× | 0.989× | -0.20% |
| deriche | 0.992× | 0.986× | +0.65% | 0.987× | 0.979× | +0.75% |
| nussinov | 0.914× | 0.956× | -4.39% | 0.849× | 0.849× | -0.00% |
| durbin | 1.091× | 0.935× | +16.66% | 1.194× | 1.048× | +13.84% |
| correlation | 0.887× | 0.904× | -1.86% | 0.904× | 0.933× | -3.09% |
| 3mm | 0.959× | 0.889× | +7.83% | 2.484× | 2.312× | +7.45% |
| gemm | 0.775× | 0.850× | -8.80% | 0.980× | 0.995× | -1.51% |
| doitgen | 0.833× | 0.815× | +2.24% | 0.769× | 0.734× | +4.78% |
| atax | 0.692× | 0.692× | -0.04% | 0.893× | 0.840× | +6.38% |
| covariance | 0.624× | 0.630× | -1.02% | 0.880× | 0.884× | -0.52% |
| bicg | 0.662× | 0.614× | +7.82% | 0.597× | 0.761× | -21.55% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.989× | 23.107× | -0.51% | 23.590× | 23.398× | +0.82% |
| ludcmp | 20.541× | 21.053× | -2.43% | 22.806× | 23.445× | -2.73% |
| adi | 20.332× | 20.352× | -0.10% | 20.550× | 20.168× | +1.90% |
| jacobi-2d | 15.634× | 15.691× | -0.36% | 14.207× | 14.172× | +0.25% |
| jacobi-1d | 11.392× | 11.540× | -1.28% | 9.921× | 9.921× | +0.00% |
| heat-3d | 9.936× | 9.939× | -0.04% | 9.900× | 10.018× | -1.18% |
| floyd-warshall | 8.806× | 8.777× | +0.33% | 7.621× | 7.662× | -0.54% |
| fdtd-2d | 7.364× | 7.367× | -0.04% | 7.535× | 7.428× | +1.44% |
| gemver | 3.950× | 4.124× | -4.20% | 3.674× | 3.523× | +4.28% |
| trmm | 2.015× | 2.030× | -0.74% | 1.567× | 1.653× | -5.24% |
| symm | 1.834× | 1.899× | -3.42% | 1.790× | 1.830× | -2.18% |
| syr2k | 1.798× | 1.875× | -4.11% | 1.725× | 1.744× | -1.09% |
| gesummv | 1.719× | 1.682× | +2.21% | 2.251× | 2.347× | -4.09% |
| syrk | 1.561× | 1.620× | -3.63% | 1.533× | 1.548× | -0.99% |
| trisolv | 1.789× | 1.546× | +15.74% | 2.079× | 1.843× | +12.79% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.185× | 1.210× | -2.03% |
| 3mm | 1.008× | 1.025× | -1.63% |
| atax | 0.910× | 0.945× | -3.79% |
| gemm | 0.627× | 0.647× | -3.04% |
| doitgen | 0.639× | 0.639× | +0.00% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 10/15 | 9/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.945×), gemm (0.647×), doitgen (0.639×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | cholesky | 1.04395× | 0.973× to 1.092× |
| Complete call | mvt | 1.03518× | 0.983× to 1.130× |
| Complete call | seidel-2d | 0.99309× | 0.974× to 0.995× |
| Complete call | deriche | 0.98571× | 0.967× to 1.003× |
| Complete call | nussinov | 0.95577× | 0.880× to 0.994× |
| Compiled entry | durbin | 1.04839× | 1.000× to 1.100× |
| Compiled entry | gemm | 0.99513× | 0.910× to 1.031× |
| Compiled entry | seidel-2d | 0.98875× | 0.985× to 1.003× |
| Compiled entry | deriche | 0.97949× | 0.959× to 0.999× |
