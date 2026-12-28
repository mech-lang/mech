# Complete-call and compiled-entry PolyBench timings

The optimization set selected source-proved triangular output initialization with a compact vector copy. The fixed holdout ran after PR #1001 commit `405f4a34b8` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed optimization programs are gramschmidt. The other 29 Objects and timing workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Complete Gram–Schmidt staging copies 3,640 bytes instead of 7,360. The projection machine code is byte-identical and both arms retain the same three output reservations. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../projection-triangular-copy-trials/README.md)

Compiler commit `9061bb3e1b6a6c1e1e3db1c0a476984d4b9bf6d1`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.941× | 0.933× | +0.81% | -1.67% to +3.49% |
| Optimization | Compiled entry | 15/15 | 0.991× | 1.001× | -1.04% | -3.42% to +1.47% |
| Holdout | Complete call | 15/15 | 5.463× | 5.459× | +0.06% | -1.10% to +1.80% |
| Holdout | Compiled entry | 15/15 | 5.460× | 5.570× | -1.97% | -3.29% to +0.21% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 11/15 | 3mm (<1.000×), deriche (0.994×), seidel-2d (0.994×), cholesky (0.963×), correlation (0.940×), nussinov (0.903×), atax (0.886×), gemm (0.785×), doitgen (0.726×), covariance (0.649×), bicg (0.600×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 10/15 | 10/15 | seidel-2d (0.991×), deriche (0.989×), cholesky (0.987×), gemm (0.961×), covariance (0.911×), correlation (0.891×), nussinov (0.850×), mvt (0.844×), doitgen (0.747×), bicg (0.603×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.315× | 1.315× | +0.00% | 1.218× | 1.248× | -2.41% |
| 2mm | 1.204× | 1.301× | -7.43% | 2.013× | 2.103× | -4.27% |
| mvt | 1.055× | 1.164× | -9.30% | 0.844× | 0.844× | +0.00% |
| durbin | 1.178× | 1.124× | +4.86% | 1.161× | 1.226× | -5.24% |
| 3mm | 1.136× | 1.000× | +13.66% | 1.311× | 1.238× | +5.96% |
| deriche | 0.975× | 0.994× | -1.94% | 0.986× | 0.989× | -0.29% |
| seidel-2d | 0.992× | 0.994× | -0.22% | 0.988× | 0.991× | -0.30% |
| cholesky | 0.966× | 0.963× | +0.36% | 0.938× | 0.987× | -4.95% |
| correlation | 0.957× | 0.940× | +1.83% | 0.906× | 0.891× | +1.67% |
| nussinov | 0.909× | 0.903× | +0.72% | 0.857× | 0.850× | +0.78% |
| atax | 0.936× | 0.886× | +5.62% | 1.000× | 1.050× | -4.76% |
| gemm | 0.785× | 0.785× | +0.00% | 0.971× | 0.961× | +1.00% |
| doitgen | 0.774× | 0.726× | +6.57% | 0.732× | 0.747× | -1.92% |
| covariance | 0.633× | 0.649× | -2.44% | 0.869× | 0.911× | -4.62% |
| bicg | 0.612× | 0.600× | +1.93% | 0.631× | 0.603× | +4.58% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.356× | 23.561× | -0.87% | 24.072× | 24.084× | -0.05% |
| adi | 20.200× | 20.148× | +0.26% | 20.491× | 20.449× | +0.21% |
| ludcmp | 20.003× | 19.867× | +0.68% | 22.671× | 22.725× | -0.23% |
| jacobi-2d | 15.577× | 15.839× | -1.65% | 14.660× | 14.359× | +2.10% |
| jacobi-1d | 11.000× | 11.000× | +0.00% | 10.385× | 10.836× | -4.16% |
| heat-3d | 10.018× | 9.966× | +0.52% | 9.964× | 9.962× | +0.02% |
| floyd-warshall | 8.723× | 8.738× | -0.17% | 7.635× | 7.643× | -0.11% |
| fdtd-2d | 7.300× | 7.354× | -0.73% | 7.596× | 7.587× | +0.12% |
| gemver | 3.535× | 3.648× | -3.10% | 3.240× | 3.167× | +2.31% |
| trmm | 2.047× | 2.015× | +1.54% | 1.536× | 1.889× | -18.68% |
| symm | 1.934× | 1.837× | +5.26% | 1.850× | 1.861× | -0.62% |
| syr2k | 1.794× | 1.804× | -0.52% | 1.741× | 1.738× | +0.18% |
| gesummv | 1.776× | 1.738× | +2.18% | 2.237× | 2.273× | -1.59% |
| trisolv | 1.618× | 1.676× | -3.47% | 2.042× | 2.146× | -4.85% |
| syrk | 1.548× | 1.528× | +1.31% | 1.587× | 1.622× | -2.14% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.280× | 1.304× | -1.84% |
| 3mm | 1.233× | 1.192× | +3.47% |
| atax | 0.818× | 0.818× | +0.04% |
| doitgen | 0.658× | 0.671× | -2.02% |
| gemm | 0.626× | 0.670× | -6.63% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.818×), doitgen (0.671×), gemm (0.670×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | 3mm | 0.99985× | 0.940× to 1.064× |
| Complete call | deriche | 0.99429× | 0.979× to 1.004× |
| Complete call | seidel-2d | 0.99426× | 0.991× to 0.997× |
| Complete call | cholesky | 0.96253× | 0.925× to 1.007× |
| Compiled entry | seidel-2d | 0.99091× | 0.987× to 1.014× |
| Compiled entry | deriche | 0.98911× | 0.970× to 1.005× |
| Compiled entry | cholesky | 0.98697× | 0.917× to 1.033× |
| Compiled entry | gemm | 0.96092× | 0.827× to 1.070× |

## Gram–Schmidt follow-up

The eight focused confirmations used for selection measured a compiled-entry speedup of 1.61% with a paired 95% interval of +0.13% to +4.00%. The full optimization run measured 1.315× C for both complete-call arms and 1.218× → 1.248× C at entry (−2.41%, paired 95% interval −6.75% to +4.60%).

All nine comparisons used the same Mech and strict C executable identities at each boundary. Pooling those observations gives 1.252× → 1.245× C for complete calls (+0.56%, paired 95% interval −0.86% to +2.63%) and 1.150× → 1.137× C for compiled entry (+1.16%, −0.19% to +3.46%). Both pooled effects remain inconclusive.
