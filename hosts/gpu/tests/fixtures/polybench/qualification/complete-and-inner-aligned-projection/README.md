# Complete-call and compiled-entry PolyBench timings

The optimization set selected even-column SIMD pairs for an admitted private projection. The fixed holdout ran after PR #1001 commit `b34bc64171` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed optimization programs are gramschmidt. The other 29 Objects and timing workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The projection phase replaces 4,200 unaligned vector loads and 2,205 unaligned vector stores with aligned accesses on the measured inputs. Ordered arithmetic, the number of matrix loads and stores, and exact replay are preserved. Retain even-column SIMD pairs on the exact address evidence and the directional complete-call gain. Eight optimization-only confirmations moved Gram–Schmidt from 1.261× to 1.238× C on complete calls (+1.88%, 95% interval -0.43% to +3.29%). Compiled entry moved from 1.152× to 1.146× C (+0.47%). Both intervals include zero. The other 29 programs have byte-identical Objects and timed workers in both forms. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../projection-width-and-alignment-trials/README.md)

Compiler commit `75685479affc1d6d32ebbe86cce21aae48a6a1fa`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.922× | 0.926× | -0.41% | -2.96% to +1.94% |
| Optimization | Compiled entry | 15/15 | 1.001× | 1.020× | -1.83% | -3.74% to +2.52% |
| Holdout | Complete call | 15/15 | 5.500× | 5.520× | -0.37% | -1.86% to +1.09% |
| Holdout | Compiled entry | 15/15 | 5.517× | 5.461× | +1.04% | -0.85% to +2.40% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 11/15 | cholesky (0.997×), seidel-2d (0.991×), deriche (0.986×), correlation (0.945×), nussinov (0.911×), atax (0.888×), 3mm (0.865×), gemm (0.854×), doitgen (0.789×), covariance (0.651×), bicg (0.554×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 10/15 | 10/15 | deriche (0.999×), seidel-2d (0.986×), atax (0.939×), correlation (0.912×), covariance (0.880×), cholesky (0.863×), mvt (0.838×), nussinov (0.820×), doitgen (0.736×), bicg (0.614×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.360× | 1.347× | +0.90% | 1.218× | 1.163× | +4.70% |
| 2mm | 1.302× | 1.264× | +3.01% | 1.930× | 1.907× | +1.21% |
| durbin | 1.091× | 1.156× | -5.63% | 1.234× | 1.266× | -2.59% |
| mvt | 1.086× | 1.017× | +6.75% | 0.735× | 0.838× | -12.29% |
| cholesky | 0.993× | 0.997× | -0.34% | 0.872× | 0.863× | +1.07% |
| seidel-2d | 0.992× | 0.991× | +0.12% | 0.987× | 0.986× | +0.12% |
| deriche | 1.004× | 0.986× | +1.83% | 0.995× | 0.999× | -0.44% |
| correlation | 0.932× | 0.945× | -1.35% | 0.868× | 0.912× | -4.81% |
| nussinov | 0.856× | 0.911× | -6.09% | 0.895× | 0.820× | +9.11% |
| atax | 0.850× | 0.888× | -4.22% | 0.970× | 0.939× | +3.25% |
| 3mm | 0.860× | 0.865× | -0.66% | 1.777× | 2.339× | -24.03% |
| gemm | 0.828× | 0.854× | -2.98% | 1.060× | 1.025× | +3.42% |
| doitgen | 0.747× | 0.789× | -5.35% | 0.757× | 0.736× | +2.85% |
| covariance | 0.629× | 0.651× | -3.39% | 0.903× | 0.880× | +2.63% |
| bicg | 0.626× | 0.554× | +13.05% | 0.573× | 0.614× | -6.62% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.097× | 23.031× | +0.29% | 24.175× | 24.138× | +0.15% |
| ludcmp | 20.618× | 20.453× | +0.81% | 23.275× | 23.428× | -0.65% |
| adi | 20.294× | 20.049× | +1.22% | 20.487× | 20.573× | -0.42% |
| jacobi-2d | 15.785× | 15.590× | +1.25% | 14.403× | 14.338× | +0.45% |
| jacobi-1d | 12.090× | 11.940× | +1.26% | 10.741× | 10.541× | +1.90% |
| heat-3d | 9.909× | 9.924× | -0.14% | 10.062× | 9.991× | +0.71% |
| floyd-warshall | 8.820× | 8.765× | +0.63% | 7.619× | 7.625× | -0.08% |
| fdtd-2d | 7.289× | 7.316× | -0.37% | 7.377× | 7.420× | -0.57% |
| gemver | 3.802× | 3.698× | +2.82% | 3.194× | 3.194× | +0.00% |
| trmm | 1.923× | 2.047× | -6.05% | 1.526× | 1.545× | -1.26% |
| symm | 1.935× | 1.923× | +0.62% | 1.762× | 1.852× | -4.90% |
| gesummv | 1.855× | 1.868× | -0.71% | 2.407× | 2.241× | +7.42% |
| syr2k | 1.769× | 1.760× | +0.54% | 1.735× | 1.741× | -0.36% |
| syrk | 1.593× | 1.597× | -0.25% | 1.584× | 1.615× | -1.91% |
| trisolv | 1.466× | 1.576× | -6.97% | 2.334× | 2.000× | +16.65% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.268× | 1.232× | +2.95% |
| 3mm | 1.085× | 1.060× | +2.42% |
| atax | 0.769× | 0.800× | -3.83% |
| gemm | 0.634× | 0.644× | -1.49% |
| doitgen | 0.662× | 0.641× | +3.23% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.800×), gemm (0.644×), doitgen (0.641×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | mvt | 1.01738× | 0.900× to 1.204× |
| Complete call | cholesky | 0.99655× | 0.960× to 1.031× |
| Complete call | seidel-2d | 0.99071× | 0.971× to 0.996× |
| Complete call | deriche | 0.98558× | 0.971× to 1.000× |
| Compiled entry | gemm | 1.02497× | 0.980× to 1.051× |
| Compiled entry | deriche | 0.99927× | 0.977× to 1.014× |
| Compiled entry | seidel-2d | 0.98557× | 0.966× to 0.989× |
