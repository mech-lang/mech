# Complete-call and compiled-entry PolyBench timings

The optimization set selected bounded prefetch for private inherited seed rows. The fixed holdout ran after PR #1001 commit `d4fe1889db` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Gram–Schmidt is the changed program in the optimization set. Across both sets, 29 programs keep byte-identical Objects and timing workers in the two compiler arms. The full and prepared actors change only for Gram–Schmidt. All control actors match the previously published worker bytes. The compiler was selected before holdout timing. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The private shadow entry issues 16 proved inherited-row read hints before result reservation and 16 write hints after successful reservation. The numerical phase bytes match. The cache sweep and both timed boundaries use the published definitions. Retain the compiler prefetch after the optimization-only comparisons. Gram–Schmidt complete calls moved from 1.052× to 1.010× C (+4.08%, 95% interval +1.74% to +6.65%). The compiled-entry estimate moved from 0.997× to 0.989× C (+0.77%, with the interval spanning zero). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-shadow-seed-prefetch/README.md)

Compiler commit `caaa6376264b1053f4b37e30c378798d2dcaec79`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.873× | 0.859× | +1.65% | -0.23% to +3.22% |
| Optimization | Compiled entry | 15/15 | 0.984× | 0.969× | +1.54% | -0.83% to +4.76% |
| Holdout | Complete call | 15/15 | 5.469× | 5.513× | -0.79% | -1.87% to +0.30% |
| Holdout | Compiled entry | 15/15 | 5.430× | 5.493× | -1.15% | -3.73% to +1.08% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 12/15 | 13/15 | seidel-2d (0.997×), deriche (0.981×), cholesky (0.976×), 2mm (0.964×), durbin (0.949×), nussinov (0.906×), correlation (0.887×), 3mm (0.882×), gemm (0.832×), doitgen (0.780×), covariance (0.661×), atax (0.655×), bicg (0.537×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 11/15 | 11/15 | seidel-2d (0.989×), deriche (0.981×), gemm (0.965×), cholesky (0.910×), correlation (0.881×), covariance (0.877×), nussinov (0.870×), mvt (0.842×), atax (0.834×), doitgen (0.718×), bicg (0.634×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.124× | 1.059× | +6.17% | 1.006× | 1.024× | -1.75% |
| mvt | 1.112× | 1.037× | +7.20% | 0.842× | 0.842× | +0.00% |
| seidel-2d | 0.994× | 0.997× | -0.30% | 0.986× | 0.989× | -0.30% |
| deriche | 0.995× | 0.981× | +1.38% | 0.990× | 0.981× | +0.96% |
| cholesky | 1.014× | 0.976× | +3.83% | 0.952× | 0.910× | +4.61% |
| 2mm | 0.972× | 0.964× | +0.91% | 1.329× | 1.268× | +4.82% |
| durbin | 0.962× | 0.949× | +1.33% | 1.051× | 1.085× | -3.08% |
| nussinov | 0.883× | 0.906× | -2.57% | 0.852× | 0.870× | -2.06% |
| correlation | 0.895× | 0.887× | +0.93% | 0.930× | 0.881× | +5.64% |
| 3mm | 0.888× | 0.882× | +0.66% | 2.495× | 2.420× | +3.12% |
| gemm | 0.876× | 0.832× | +5.33% | 0.995× | 0.965× | +3.06% |
| doitgen | 0.774× | 0.780× | -0.79% | 0.711× | 0.718× | -0.96% |
| covariance | 0.636× | 0.661× | -3.87% | 0.873× | 0.877× | -0.54% |
| atax | 0.631× | 0.655× | -3.58% | 0.900× | 0.834× | +7.97% |
| bicg | 0.585× | 0.537× | +9.11% | 0.648× | 0.634× | +2.29% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.931× | 22.895× | +0.16% | 23.619× | 23.583× | +0.15% |
| ludcmp | 20.541× | 20.444× | +0.47% | 23.078× | 22.877× | +0.88% |
| adi | 20.313× | 20.209× | +0.51% | 20.474× | 20.299× | +0.86% |
| jacobi-2d | 15.753× | 15.848× | -0.60% | 14.553× | 14.377× | +1.22% |
| jacobi-1d | 11.342× | 11.740× | -3.39% | 9.512× | 9.831× | -3.24% |
| heat-3d | 9.959× | 9.952× | +0.07% | 9.997× | 9.971× | +0.27% |
| floyd-warshall | 8.850× | 8.849× | +0.01% | 7.637× | 7.734× | -1.26% |
| fdtd-2d | 7.332× | 7.353× | -0.29% | 7.593× | 7.494× | +1.32% |
| gemver | 3.821× | 3.786× | +0.93% | 3.465× | 3.500× | -0.97% |
| gesummv | 1.916× | 2.043× | -6.21% | 2.488× | 2.529× | -1.63% |
| trmm | 2.038× | 2.015× | +1.15% | 1.520× | 1.604× | -5.27% |
| symm | 1.843× | 1.904× | -3.17% | 1.817× | 1.749× | +3.91% |
| syr2k | 1.813× | 1.855× | -2.26% | 1.777× | 1.748× | +1.64% |
| syrk | 1.589× | 1.589× | -0.01% | 1.606× | 1.594× | +0.73% |
| trisolv | 1.338× | 1.324× | +1.07% | 1.729× | 2.020× | -14.40% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.300× | 1.275× | +2.00% |
| 3mm | 1.033× | 1.008× | +2.46% |
| atax | 0.882× | 0.865× | +1.98% |
| doitgen | 0.673× | 0.660× | +2.10% |
| gemm | 0.643× | 0.633× | +1.50% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 9/15 | 10/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.865×), doitgen (0.660×), gemm (0.633×) |
| Holdout | 0/15 | — | — | No direct measurement |
