# Complete-call and compiled-entry PolyBench timings

The optimization set selected direct use of admitted shape and input values in ordered product row pairs. The fixed holdout ran after PR #1001 commit `881690c48d` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. 2mm runs the ordered row products in its checked ordinary entry. Across both sets, 29 programs keep byte-identical Objects and timing workers in the two compiler arms. All control actors match the previously published worker bytes. The compiler was selected before holdout timing. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The integrated two-product row schedule uses checked input geometry directly. The ordinary entry removes its 12-word numerical packet and the call to the separate arithmetic body. Ordered arithmetic, private scratch and output ownership continue through the existing schedule. The direct-output entry keeps its callable numerical body. Retain the integrated row entry. Across eight paired confirmations, 2mm compiled entry moved from 1.226× to 1.176× C (+4.30%, 95% interval +1.70% to +6.53%) and complete call from 0.957× to 0.959× C (-0.21%, 95% interval -2.15% to +3.47%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-entry-fused-row-products/README.md)

Compiler commit `357431cd03feb2f66ecdd71dc3afb60d277fb052`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.856× | 0.857× | -0.11% | -2.42% to +1.70% |
| Optimization | Compiled entry | 15/15 | 0.922× | 0.933× | -1.20% | -2.53% to +1.05% |
| Holdout | Complete call | 15/15 | 5.533× | 5.518× | +0.29% | -1.66% to +1.36% |
| Holdout | Compiled entry | 15/15 | 5.449× | 5.434× | +0.28% | -1.37% to +1.39% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 12/15 | 13/15 | gramschmidt (0.994×), seidel-2d (0.994×), mvt (0.982×), 2mm (0.972×), correlation (0.912×), nussinov (0.911×), durbin (0.898×), gemm (0.884×), doitgen (0.849×), 3mm (0.793×), atax (0.713×), covariance (0.639×), bicg (0.505×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 13/15 | 13/15 | deriche (0.999×), gemm (0.991×), seidel-2d (0.990×), 3mm (0.984×), gramschmidt (0.977×), correlation (0.950×), mvt (0.908×), cholesky (0.905×), covariance (0.894×), nussinov (0.879×), atax (0.850×), doitgen (0.781×), bicg (0.658×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| cholesky | 1.028× | 1.028× | +0.00% | 0.939× | 0.905× | +3.86% |
| deriche | 1.009× | 1.004× | +0.50% | 0.996× | 0.999× | -0.36% |
| gramschmidt | 1.000× | 0.994× | +0.61% | 0.965× | 0.977× | -1.19% |
| seidel-2d | 0.992× | 0.994× | -0.24% | 0.987× | 0.990× | -0.32% |
| mvt | 0.982× | 0.982× | -0.04% | 0.908× | 0.908× | +0.00% |
| 2mm | 0.991× | 0.972× | +1.97% | 1.312× | 1.275× | +2.94% |
| correlation | 0.908× | 0.912× | -0.46% | 0.960× | 0.950× | +1.05% |
| nussinov | 0.907× | 0.911× | -0.43% | 0.807× | 0.879× | -8.16% |
| durbin | 0.923× | 0.898× | +2.81% | 1.065× | 1.097× | -2.93% |
| gemm | 0.864× | 0.884× | -2.26% | 0.957× | 0.991× | -3.41% |
| doitgen | 0.759× | 0.849× | -10.64% | 0.733× | 0.781× | -6.15% |
| 3mm | 0.774× | 0.793× | -2.31% | 0.976× | 0.984× | -0.81% |
| atax | 0.700× | 0.713× | -1.73% | 0.900× | 0.850× | +5.88% |
| covariance | 0.658× | 0.639× | +3.00% | 0.903× | 0.894× | +1.03% |
| bicg | 0.550× | 0.505× | +8.77% | 0.603× | 0.658× | -8.30% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.469× | 23.207× | +1.13% | 24.062× | 23.703× | +1.52% |
| ludcmp | 20.211× | 20.169× | +0.21% | 23.368× | 23.357× | +0.05% |
| adi | 20.316× | 20.159× | +0.78% | 20.176× | 20.256× | -0.39% |
| jacobi-2d | 15.779× | 15.759× | +0.13% | 14.383× | 14.179× | +1.44% |
| jacobi-1d | 11.740× | 11.891× | -1.27% | 10.440× | 10.541× | -0.96% |
| heat-3d | 9.967× | 9.900× | +0.68% | 10.026× | 9.878× | +1.50% |
| floyd-warshall | 8.719× | 8.745× | -0.30% | 7.698× | 7.700× | -0.02% |
| fdtd-2d | 7.428× | 7.319× | +1.50% | 7.481× | 7.345× | +1.85% |
| gemver | 3.759× | 3.734× | +0.66% | 3.182× | 3.192× | -0.34% |
| trmm | 2.000× | 2.077× | -3.69% | 1.573× | 1.533× | +2.57% |
| symm | 1.888× | 1.971× | -4.19% | 1.800× | 1.840× | -2.17% |
| gesummv | 2.000× | 1.946× | +2.77% | 2.313× | 2.333× | -0.87% |
| syr2k | 1.741× | 1.795× | -2.99% | 1.741× | 1.735× | +0.37% |
| syrk | 1.627× | 1.575× | +3.28% | 1.571× | 1.575× | -0.24% |
| trisolv | 1.507× | 1.420× | +6.10% | 1.978× | 1.978× | +0.00% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.221× | 1.163× | +5.02% |
| 3mm | 1.085× | 1.077× | +0.78% |
| atax | 0.875× | 0.844× | +3.69% |
| gemm | 0.683× | 0.654× | +4.46% |
| doitgen | 0.662× | 0.649× | +2.06% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 10/15 | 11/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.844×), gemm (0.654×), doitgen (0.649×) |
| Holdout | 0/15 | — | — | No direct measurement |
