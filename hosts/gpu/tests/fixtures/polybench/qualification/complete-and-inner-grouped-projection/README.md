# Complete-call and compiled-entry PolyBench timings

The optimization set selected one shared backing for independently owned private result matrices. The fixed holdout ran after PR #1001 commit `b5dcf4d3ee` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed compiled programs are gramschmidt. The other 29 complete-call and compiled-entry workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Gram–Schmidt makes one physical allocation and one final free for three owned results, down from six each. It preserves three logical payload requests and 16,800 bytes of payload, including the original initialized copies. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `d775fba697d8b65ae57dbb5ae7f506f72cf83e4d`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.026× | 1.010× | +1.54% | -1.44% to +4.70% |
| Optimization | Compiled entry | 15/15 | 1.076× | 1.073× | +0.23% | -1.34% to +2.41% |
| Holdout | Complete call | 15/15 | 5.524× | 5.521× | +0.06% | -1.85% to +1.79% |
| Holdout | Compiled entry | 15/15 | 5.451× | 5.400× | +0.96% | -0.54% to +2.80% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 9/15 | seidel-2d (0.991×), cholesky (0.977×), correlation (0.906×), atax (0.900×), bicg (0.870×), doitgen (0.842×), nussinov (0.835×), gemm (0.802×), covariance (0.638×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 8/15 | 9/15 | deriche (0.996×), seidel-2d (0.984×), correlation (0.976×), gemm (0.975×), cholesky (0.919×), covariance (0.914×), nussinov (0.845×), bicg (0.786×), doitgen (0.726×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| mvt | 1.556× | 1.629× | -4.50% | 1.134× | 1.150× | -1.43% |
| gramschmidt | 1.835× | 1.565× | +17.30% | 1.670× | 1.449× | +15.28% |
| 2mm | 1.366× | 1.455× | -6.11% | 1.581× | 1.663× | -4.90% |
| durbin | 1.176× | 1.149× | +2.37% | 1.344× | 1.345× | -0.03% |
| 3mm | 1.089× | 1.102× | -1.15% | 1.758× | 1.767× | -0.48% |
| deriche | 0.981× | 1.001× | -1.94% | 1.006× | 0.996× | +0.95% |
| seidel-2d | 0.995× | 0.991× | +0.34% | 0.988× | 0.984× | +0.40% |
| cholesky | 0.977× | 0.977× | -0.01% | 0.919× | 0.919× | +0.00% |
| correlation | 0.889× | 0.906× | -1.87% | 0.985× | 0.976× | +1.00% |
| atax | 0.852× | 0.900× | -5.43% | 1.088× | 1.158× | -6.04% |
| bicg | 0.929× | 0.870× | +6.78% | 0.786× | 0.786× | -0.04% |
| doitgen | 0.902× | 0.842× | +7.23% | 0.740× | 0.726× | +1.88% |
| nussinov | 0.882× | 0.835× | +5.70% | 0.870× | 0.845× | +2.97% |
| gemm | 0.837× | 0.802× | +4.31% | 0.955× | 0.975× | -2.06% |
| covariance | 0.654× | 0.638× | +2.46% | 0.890× | 0.914× | -2.61% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.850× | 23.635× | +0.91% | 23.043× | 23.138× | -0.41% |
| adi | 20.274× | 20.449× | -0.85% | 20.664× | 20.614× | +0.24% |
| ludcmp | 20.177× | 20.386× | -1.03% | 22.915× | 22.870× | +0.19% |
| jacobi-2d | 16.031× | 15.615× | +2.66% | 14.502× | 14.477× | +0.17% |
| jacobi-1d | 11.790× | 11.789× | +0.01% | 9.375× | 9.422× | -0.50% |
| heat-3d | 9.940× | 9.877× | +0.64% | 9.999× | 10.028× | -0.29% |
| floyd-warshall | 8.691× | 8.653× | +0.44% | 7.665× | 7.686× | -0.28% |
| fdtd-2d | 7.420× | 7.243× | +2.45% | 7.286× | 7.353× | -0.91% |
| gemver | 3.798× | 3.893× | -2.44% | 3.407× | 3.341× | +1.97% |
| trmm | 2.007× | 1.977× | +1.52% | 1.553× | 1.520× | +2.19% |
| gesummv | 1.892× | 1.946× | -2.80% | 2.400× | 2.361× | +1.67% |
| symm | 1.872× | 1.936× | -3.30% | 1.793× | 1.748× | +2.56% |
| syr2k | 1.860× | 1.812× | +2.69% | 1.720× | 1.723× | -0.18% |
| syrk | 1.599× | 1.539× | +3.85% | 1.585× | 1.538× | +3.00% |
| trisolv | 1.434× | 1.486× | -3.48% | 2.169× | 2.063× | +5.17% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.482× | 1.494× | -0.81% |
| 3mm | 1.166× | 1.150× | +1.43% |
| atax | 0.827× | 0.914× | -9.46% |
| doitgen | 0.651× | 0.637× | +2.17% |
| gemm | 0.623× | 0.627× | -0.77% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.914×), doitgen (0.637×), gemm (0.627×) |
| Holdout | 0/15 | — | — | No direct measurement |
