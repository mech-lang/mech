# Complete-call and compiled-entry PolyBench timings

The optimization set selected inline storage for the single final F64 result of a streamed product chain. The fixed holdout ran after PR #1001 commit `2473d5ad8b` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Only atax has a different Object and different timing workers. The other 29 Objects and timing workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The streamed product reserves its final element span in the existing owner storage. ATAX removes one physical allocation and its deallocation while retaining the logical 336-byte reservation. It keeps the original input bytes, ordered operations, empty-result handling, and checked source replay for caller-funded heaps. The two-word backing return also avoids a temporary result descriptor and a separate mode query. Complete calls move from 0.908× to 0.695× C (+30.69%, 95% interval +23.88% to +37.61%). Compiled entry moves from 1.035× to 0.817× C (+26.81%, 95% interval +19.96% to +32.60%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-inline-terminal-product/README.md)

Compiler commit `631ff2e13f9e202ce5aba809bfcee6cca8d1ca00`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.922× | 0.904× | +2.02% | -0.41% to +4.08% |
| Optimization | Compiled entry | 15/15 | 1.006× | 1.000× | +0.60% | -1.71% to +2.88% |
| Holdout | Complete call | 15/15 | 5.640× | 5.612× | +0.50% | -0.96% to +2.30% |
| Holdout | Compiled entry | 15/15 | 5.436× | 5.507× | -1.29% | -2.90% to +0.36% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 10/15 | seidel-2d (0.990×), deriche (0.984×), correlation (0.908×), 3mm (0.832×), gemm (0.824×), nussinov (0.823×), doitgen (0.746×), atax (0.658×), covariance (0.646×), bicg (0.609×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 10/15 | 11/15 | seidel-2d (0.989×), deriche (0.983×), gemm (0.922×), correlation (0.915×), mvt (0.897×), covariance (0.897×), cholesky (0.885×), nussinov (0.853×), atax (0.817×), doitgen (0.711×), bicg (0.606×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.226× | 1.292× | -5.08% | 1.122× | 1.159× | -3.15% |
| durbin | 1.236× | 1.236× | +0.00% | 1.246× | 1.213× | +2.73% |
| 2mm | 1.202× | 1.222× | -1.57% | 1.903× | 1.903× | +0.00% |
| mvt | 1.018× | 1.127× | -9.64% | 0.896× | 0.897× | -0.09% |
| cholesky | 0.993× | 1.034× | -3.98% | 0.917× | 0.885× | +3.62% |
| seidel-2d | 0.994× | 0.990× | +0.46% | 0.988× | 0.989× | -0.12% |
| deriche | 1.002× | 0.984× | +1.88% | 0.989× | 0.983× | +0.59% |
| correlation | 0.934× | 0.908× | +2.88% | 0.945× | 0.915× | +3.26% |
| 3mm | 0.919× | 0.832× | +10.38% | 1.690× | 2.138× | -20.97% |
| gemm | 0.819× | 0.824× | -0.60% | 0.947× | 0.922× | +2.63% |
| nussinov | 0.831× | 0.823× | +0.95% | 0.843× | 0.853× | -1.21% |
| doitgen | 0.882× | 0.746× | +18.27% | 0.746× | 0.711× | +4.92% |
| atax | 0.854× | 0.658× | +29.70% | 1.000× | 0.817× | +22.49% |
| covariance | 0.664× | 0.646× | +2.87% | 0.892× | 0.897× | -0.53% |
| bicg | 0.552× | 0.609× | -9.46% | 0.605× | 0.606× | -0.06% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.734× | 22.636× | +0.43% | 23.601× | 23.212× | +1.68% |
| ludcmp | 20.432× | 20.399× | +0.16% | 22.929× | 23.133× | -0.88% |
| adi | 20.382× | 20.172× | +1.04% | 20.426× | 20.593× | -0.81% |
| jacobi-2d | 16.095× | 16.023× | +0.45% | 14.422× | 14.398× | +0.17% |
| jacobi-1d | 11.791× | 11.842× | -0.43% | 10.536× | 10.585× | -0.46% |
| heat-3d | 9.849× | 9.890× | -0.41% | 9.976× | 10.000× | -0.24% |
| floyd-warshall | 8.667× | 8.719× | -0.60% | 7.706× | 7.685× | +0.27% |
| fdtd-2d | 7.390× | 7.324× | +0.90% | 7.300× | 7.398× | -1.31% |
| gemver | 3.869× | 3.834× | +0.92% | 3.118× | 3.311× | -5.84% |
| gesummv | 1.973× | 2.067× | -4.52% | 2.255× | 2.392× | -5.72% |
| trmm | 2.078× | 2.055× | +1.14% | 1.542× | 1.554× | -0.82% |
| symm | 1.951× | 2.024× | -3.60% | 1.802× | 1.825× | -1.28% |
| syr2k | 1.832× | 1.766× | +3.76% | 1.712× | 1.722× | -0.56% |
| trisolv | 1.797× | 1.680× | +6.91% | 2.153× | 2.240× | -3.87% |
| syrk | 1.607× | 1.579× | +1.75% | 1.575× | 1.564× | +0.74% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.325× | 1.225× | +8.18% |
| 3mm | 1.000× | 0.975× | +2.56% |
| atax | 0.838× | 0.839× | -0.05% |
| doitgen | 0.644× | 0.644× | -0.03% |
| gemm | 0.662× | 0.637× | +3.90% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 8/15 | 9/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 4/5 | 4/5 | 3mm (0.975×), atax (0.839×), doitgen (0.644×), gemm (0.637×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | cholesky | 1.03436× | 0.969× to 1.077× |
| Complete call | seidel-2d | 0.98992× | 0.974× to 0.992× |
| Complete call | deriche | 0.98361× | 0.973× to 0.999× |
| Compiled entry | seidel-2d | 0.98872× | 0.967× to 0.991× |
| Compiled entry | deriche | 0.98328× | 0.963× to 1.001× |

The Cholesky confirmation and MVT phase measurements are available alongside the archived 2mm and 3mm schedule comparisons. [Boundary diagnostics](../current-optimization-boundary-diagnostics/README.md) · [Product schedule comparisons](../product-entry-competitors/README.md)
