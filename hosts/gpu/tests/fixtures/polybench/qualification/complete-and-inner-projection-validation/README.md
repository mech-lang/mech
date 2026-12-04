# Complete-call and compiled-entry PolyBench timings

The optimization set selected reuse of ordered column norm validation at full private projection publication. The fixed holdout ran after PR #1001 commit `9ca7e41828` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed compiled programs are gramschmidt. The other 29 complete-call and compiled-entry workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The complete Gram–Schmidt traversal avoids reading the residual matrix a second time at publication. The exact numerical trace removes 300 paired loads and 300 finite comparisons. Partial traversals retain the checked scan. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-projection-residual-validation/README.md)

Compiler commit `a8bf123d0b5b48f6abc9ff7ee5018be57d334a36`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.975× | 0.997× | -2.16% | -4.39% to +0.11% |
| Optimization | Compiled entry | 15/15 | 1.003× | 0.991× | +1.24% | -1.11% to +3.21% |
| Holdout | Complete call | 15/15 | 5.534× | 5.539× | -0.09% | -1.24% to +1.44% |
| Holdout | Compiled entry | 15/15 | 5.548× | 5.544× | +0.08% | -1.14% to +1.24% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 11/15 | 9/15 | seidel-2d (0.999×), cholesky (0.947×), atax (0.923×), correlation (0.919×), nussinov (0.899×), gemm (0.845×), doitgen (0.818×), bicg (0.703×), covariance (0.642×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 9/15 | 11/15 | atax (<1.000×), gemm (0.990×), seidel-2d (0.988×), deriche (0.982×), cholesky (0.938×), correlation (0.935×), covariance (0.897×), mvt (0.867×), nussinov (0.856×), doitgen (0.754×), bicg (0.628×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| mvt | 1.286× | 1.465× | -12.18% | 0.933× | 0.867× | +7.66% |
| 2mm | 1.372× | 1.452× | -5.50% | 1.586× | 1.529× | +3.77% |
| gramschmidt | 1.314× | 1.349× | -2.61% | 1.301× | 1.277× | +1.88% |
| 3mm | 0.970× | 1.266× | -23.37% | 1.351× | 1.282× | +5.34% |
| durbin | 1.190× | 1.163× | +2.34% | 1.344× | 1.312× | +2.46% |
| deriche | 0.996× | 1.004× | -0.71% | 0.981× | 0.982× | -0.07% |
| seidel-2d | 0.994× | 0.999× | -0.49% | 0.987× | 0.988× | -0.06% |
| cholesky | 0.990× | 0.947× | +4.54% | 0.912× | 0.938× | -2.76% |
| atax | 0.937× | 0.923× | +1.47% | 1.103× | 1.000× | +10.30% |
| correlation | 0.953× | 0.919× | +3.71% | 0.920× | 0.935× | -1.60% |
| nussinov | 0.863× | 0.899× | -4.00% | 0.880× | 0.856× | +2.85% |
| gemm | 0.860× | 0.845× | +1.80% | 1.000× | 0.990× | +1.02% |
| doitgen | 0.909× | 0.818× | +11.13% | 0.753× | 0.754× | -0.02% |
| bicg | 0.655× | 0.703× | -6.79% | 0.586× | 0.628× | -6.71% |
| covariance | 0.664× | 0.642× | +3.34% | 0.859× | 0.897× | -4.20% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.821× | 23.209× | -1.67% | 23.762× | 23.608× | +0.65% |
| adi | 20.101× | 20.305× | -1.00% | 20.408× | 20.496× | -0.43% |
| ludcmp | 19.924× | 19.920× | +0.02% | 22.931× | 22.894× | +0.16% |
| jacobi-2d | 15.766× | 15.918× | -0.95% | 14.497× | 14.542× | -0.31% |
| jacobi-1d | 10.917× | 10.962× | -0.41% | 10.586× | 10.785× | -1.84% |
| heat-3d | 9.939× | 9.932× | +0.07% | 9.849× | 9.917× | -0.69% |
| floyd-warshall | 8.726× | 8.751× | -0.29% | 7.645× | 7.635× | +0.13% |
| fdtd-2d | 7.334× | 7.331× | +0.04% | 7.296× | 7.534× | -3.16% |
| gemver | 3.835× | 3.741× | +2.51% | 3.799× | 3.787× | +0.32% |
| gesummv | 1.866× | 2.055× | -9.21% | 2.603× | 2.374× | +9.64% |
| trmm | 2.000× | 2.031× | -1.52% | 1.613× | 1.653× | -2.41% |
| symm | 1.952× | 1.857× | +5.14% | 1.784× | 1.773× | +0.65% |
| syr2k | 1.812× | 1.777× | +1.97% | 1.699× | 1.699× | -0.00% |
| syrk | 1.609× | 1.637× | -1.72% | 1.512× | 1.571× | -3.76% |
| trisolv | 1.716× | 1.611× | +6.51% | 2.119× | 2.059× | +2.89% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.518× | 1.482× | +2.38% |
| 3mm | 1.125× | 1.133× | -0.74% |
| atax | 0.822× | 0.806× | +2.07% |
| gemm | 0.635× | 0.660× | -3.80% |
| doitgen | 0.639× | 0.639× | +0.00% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.806×), gemm (0.660×), doitgen (0.639×) |
| Holdout | 0/15 | — | — | No direct measurement |
