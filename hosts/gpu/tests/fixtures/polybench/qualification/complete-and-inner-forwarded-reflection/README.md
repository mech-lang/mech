# Complete-call and compiled-entry PolyBench timings

The optimization set selected ordered reflected-prefix forwarding. The fixed holdout ran after PR #1001 commit `61096f877c` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Reusing the ordered reflected prefix affects durbin. The other 29 Objects and timing workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Durbin reuses each updated low-side pair in its next ordered dot. The measured phase executes 162 fewer vector loads and keeps the checked continuation for the original source fold. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-forwarded-reflection/README.md)

Compiler commit `a10f612a58c1499b80577d23b363fb0e91e7b06c`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.971× | 0.945× | +2.73% | -0.51% to +5.25% |
| Optimization | Compiled entry | 15/15 | 1.002× | 1.005× | -0.33% | -1.90% to +1.40% |
| Holdout | Complete call | 15/15 | 5.518× | 5.568× | -0.91% | -1.78% to +0.29% |
| Holdout | Compiled entry | 15/15 | 5.449× | 5.444× | +0.09% | -1.25% to +1.76% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 10/15 | seidel-2d (0.994×), deriche (0.987×), atax (0.987×), cholesky (0.946×), correlation (0.906×), nussinov (0.891×), gemm (0.787×), doitgen (0.769×), covariance (0.634×), bicg (0.614×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 10/15 | 10/15 | gemm (0.995×), deriche (0.993×), seidel-2d (0.987×), correlation (0.941×), cholesky (0.898×), covariance (0.883×), nussinov (0.839×), mvt (0.794×), doitgen (0.745×), bicg (0.639×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.436× | 1.364× | +5.33% | 1.294× | 1.294× | +0.00% |
| 2mm | 1.458× | 1.266× | +15.16% | 1.737× | 1.850× | -6.08% |
| mvt | 1.269× | 1.212× | +4.72% | 0.809× | 0.794× | +1.97% |
| durbin | 1.246× | 1.169× | +6.64% | 1.350× | 1.316× | +2.55% |
| 3mm | 1.006× | 1.006× | +0.00% | 1.367× | 1.375× | -0.61% |
| seidel-2d | 0.991× | 0.994× | -0.36% | 0.989× | 0.987× | +0.24% |
| deriche | 0.998× | 0.987× | +1.08% | 0.990× | 0.993× | -0.29% |
| atax | 0.948× | 0.987× | -3.92% | 1.035× | 1.086× | -4.69% |
| cholesky | 0.973× | 0.946× | +2.83% | 0.910× | 0.898× | +1.41% |
| correlation | 0.889× | 0.906× | -1.80% | 0.922× | 0.941× | -2.05% |
| nussinov | 0.882× | 0.891× | -1.00% | 0.852× | 0.839× | +1.55% |
| gemm | 0.837× | 0.787× | +6.44% | 0.985× | 0.995× | -1.00% |
| doitgen | 0.861× | 0.769× | +12.04% | 0.752× | 0.745× | +0.93% |
| covariance | 0.631× | 0.634× | -0.49% | 0.897× | 0.883× | +1.59% |
| bicg | 0.591× | 0.614× | -3.73% | 0.639× | 0.639× | +0.00% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.283× | 22.540× | -1.14% | 24.013× | 23.975× | +0.16% |
| adi | 20.405× | 20.372× | +0.16% | 20.579× | 20.601× | -0.10% |
| ludcmp | 20.096× | 20.077× | +0.09% | 22.988× | 22.884× | +0.45% |
| jacobi-2d | 15.714× | 15.674× | +0.26% | 14.508× | 14.332× | +1.22% |
| jacobi-1d | 11.542× | 11.242× | +2.67% | 9.548× | 9.321× | +2.44% |
| heat-3d | 9.769× | 9.894× | -1.25% | 10.024× | 9.927× | +0.97% |
| floyd-warshall | 8.716× | 8.762× | -0.52% | 7.660× | 7.691× | -0.40% |
| fdtd-2d | 7.409× | 7.497× | -1.17% | 7.389× | 7.350× | +0.53% |
| gemver | 3.792× | 3.865× | -1.90% | 3.542× | 3.530× | +0.32% |
| trmm | 1.969× | 2.092× | -5.91% | 1.571× | 1.584× | -0.82% |
| gesummv | 2.056× | 1.958× | +5.02% | 2.051× | 2.136× | -3.98% |
| symm | 1.921× | 1.939× | -0.93% | 1.840× | 1.823× | +0.94% |
| syr2k | 1.800× | 1.800× | +0.00% | 1.750× | 1.737× | +0.73% |
| trisolv | 1.686× | 1.643× | +2.63% | 2.169× | 2.169× | +0.00% |
| syrk | 1.429× | 1.599× | -10.67% | 1.557× | 1.573× | -0.99% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.482× | 1.543× | -3.90% |
| 3mm | 1.132× | 1.124× | +0.68% |
| atax | 0.825× | 0.920× | -10.35% |
| gemm | 0.663× | 0.663× | +0.02% |
| doitgen | 0.674× | 0.653× | +3.13% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.920×), gemm (0.663×), doitgen (0.653×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | 3mm | 1.00575× | 0.939× to 1.159× |
| Complete call | seidel-2d | 0.99446× | 0.989× to 0.997× |
| Complete call | deriche | 0.98720× | 0.978× to 0.999× |
| Complete call | atax | 0.98660× | 0.900× to 1.097× |
| Compiled entry | gemm | 0.99497× | 0.937× to 1.045× |
| Compiled entry | deriche | 0.99273× | 0.980× to 1.022× |
| Compiled entry | seidel-2d | 0.98675× | 0.972× to 1.009× |

## Cutoff transfer check

A renamed 16-element recurrence advances by two. Its next cutoff therefore declines the forwarded prefix. Original and decoded executions match the reference in 144 checks across the ordinary, bounded, and denied allocation policies. [Transfer source and evidence](cutoff-transfer/qualification.log)
