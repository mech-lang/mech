# Complete-call and compiled-entry PolyBench timings

The optimization set selected publication-time triangular copying and early shared matrix-vector read hints. The fixed holdout ran after PR #1001 commit `297a8b625d` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Gram–Schmidt, MVT, and BiCG have new native entries. Across both sets, 27 programs keep byte-identical Objects and timing workers in the two compiler arms. All control actors match the previously published worker bytes. The compiler was selected before holdout timing. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The complete private projection copies the inherited lower triangle after successful numerical execution. Both original and decoded native entries perform the same 210 packed stores in the triangle copy. The measured numerical phase has identical bytes. Each paired matrix-vector path issues three admitted input read hints before the output-pair reservation. Retain both compiler changes after independent optimization-only comparisons. Gram–Schmidt complete calls moved from 1.065× to 0.99997× C (+6.46%, 95% interval +2.86% to +9.23%). The Gram–Schmidt compiled entry moved from 1.002× to 0.971× C (+3.18%, 95% interval +1.07% to +6.15%). MVT's compiled entry moved from 0.777× to 0.736× C (+5.57%, 95% interval +0.17% to +10.46%). The paired complete-call intervals for MVT and BiCG span zero. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-deferred-triangle-shared-inputs/README.md)

Compiler commit `d84c33c68fefbada7288d7450be56e51208d6d28`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.869× | 0.873× | -0.43% | -2.86% to +2.11% |
| Optimization | Compiled entry | 15/15 | 0.958× | 0.955× | +0.28% | -2.33% to +5.04% |
| Holdout | Complete call | 15/15 | 5.538× | 5.526× | +0.23% | -1.31% to +2.06% |
| Holdout | Compiled entry | 15/15 | 5.466× | 5.446× | +0.37% | -1.07% to +1.61% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 14/15 | 13/15 | mvt (0.999×), seidel-2d (0.992×), durbin (0.974×), cholesky (0.964×), correlation (0.920×), 3mm (0.918×), 2mm (0.888×), nussinov (0.872×), doitgen (0.852×), gemm (0.837×), bicg (0.687×), covariance (0.682×), atax (0.596×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 11/15 | 12/15 | deriche (0.980×), gramschmidt (0.969×), seidel-2d (0.969×), gemm (0.945×), correlation (0.925×), cholesky (0.921×), covariance (0.888×), atax (0.857×), nussinov (0.855×), doitgen (0.789×), mvt (0.774×), bicg (0.611×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.095× | 1.047× | +4.52% | 1.079× | 0.969× | +11.32% |
| deriche | 0.989× | 1.031× | -4.16% | 0.995× | 0.980× | +1.56% |
| mvt | 0.982× | 0.999× | -1.76% | 0.774× | 0.774× | +0.00% |
| seidel-2d | 0.988× | 0.992× | -0.38% | 0.986× | 0.969× | +1.76% |
| durbin | 0.973× | 0.974× | -0.03% | 1.100× | 1.084× | +1.51% |
| cholesky | 0.987× | 0.964× | +2.39% | 0.938× | 0.921× | +1.78% |
| correlation | 0.903× | 0.920× | -1.84% | 0.921× | 0.925× | -0.53% |
| 3mm | 0.974× | 0.918× | +6.21% | 1.839× | 2.000× | -8.04% |
| 2mm | 0.871× | 0.888× | -1.93% | 1.287× | 1.287× | +0.00% |
| nussinov | 0.928× | 0.872× | +6.42% | 0.858× | 0.855× | +0.26% |
| doitgen | 0.781× | 0.852× | -8.35% | 0.721× | 0.789× | -8.59% |
| gemm | 0.828× | 0.837× | -1.17% | 0.970× | 0.945× | +2.64% |
| bicg | 0.602× | 0.687× | -12.33% | 0.653× | 0.611× | +6.82% |
| covariance | 0.662× | 0.682× | -2.85% | 0.883× | 0.888× | -0.52% |
| atax | 0.663× | 0.596× | +11.32% | 0.822× | 0.857× | -4.10% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.163× | 22.985× | +0.78% | 24.469× | 24.551× | -0.33% |
| ludcmp | 21.293× | 21.155× | +0.65% | 23.418× | 23.762× | -1.45% |
| adi | 20.240× | 20.162× | +0.38% | 20.302× | 20.177× | +0.62% |
| jacobi-2d | 15.311× | 15.494× | -1.18% | 14.160× | 14.272× | -0.78% |
| jacobi-1d | 10.916× | 10.735× | +1.69% | 10.536× | 10.287× | +2.42% |
| heat-3d | 9.913× | 9.877× | +0.36% | 10.019× | 10.018× | +0.01% |
| floyd-warshall | 8.760× | 8.665× | +1.09% | 7.740× | 7.681× | +0.77% |
| fdtd-2d | 7.439× | 7.509× | -0.93% | 7.387× | 7.541× | -2.04% |
| gemver | 4.077× | 4.077× | +0.00% | 3.612× | 3.554× | +1.64% |
| gesummv | 2.084× | 2.155× | -3.28% | 2.440× | 2.201× | +10.89% |
| trmm | 2.015× | 1.970× | +2.32% | 1.494× | 1.462× | +2.20% |
| symm | 1.846× | 1.911× | -3.40% | 1.716× | 1.761× | -2.59% |
| syr2k | 1.826× | 1.804× | +1.24% | 1.696× | 1.746× | -2.87% |
| syrk | 1.500× | 1.500× | -0.01% | 1.612× | 1.543× | +4.52% |
| trisolv | 1.515× | 1.457× | +3.93% | 1.892× | 2.022× | -6.43% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.100× | 1.155× | -4.80% |
| 3mm | 0.919× | 1.032× | -10.95% |
| atax | 0.862× | 0.880× | -2.02% |
| doitgen | 0.653× | 0.674× | -3.09% |
| gemm | 0.662× | 0.642× | +3.04% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 11/15 | 10/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 4/5 | 3/5 | atax (0.880×), doitgen (0.674×), gemm (0.642×) |
| Holdout | 0/15 | — | — | No direct measurement |
