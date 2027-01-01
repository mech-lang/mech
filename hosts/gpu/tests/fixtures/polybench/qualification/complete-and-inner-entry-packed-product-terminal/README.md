# Complete-call and compiled-entry PolyBench timings

The optimization set selected compiler-owned terminal storage for packed product graphs. The fixed holdout ran after PR #1001 commit `a3ac836eaf` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. 3mm has a new ordinary entry for its packed product chain. Across both sets, 29 programs keep byte-identical Objects and timing workers in the two compiler arms. All control actors match the previously published worker bytes. The compiler was selected before holdout timing. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The ordinary entry of an eligible packed product graph reserves its terminal result in the existing compiler-selected owner storage. The normal 3mm call now performs zero system allocations, down from one 2,816-byte allocation. Both forms have the same logical request and identical generic and packed numerical function bytes. The direct-output entry is identical. Retain the packed result reservation. Four matched confirmations move 3mm compiled entry from 2.009× to 0.996× C (+101.68%, 95% interval +79.30% to +142.07%) and complete call from 0.907× to 0.746× C (+21.46%, 95% interval +16.24% to +25.06%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-entry-packed-product-terminal/README.md)

Compiler commit `70670cdbc9533409b1218bb3044f190776a1f6de`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.870× | 0.865× | +0.64% | -1.87% to +3.38% |
| Optimization | Compiled entry | 15/15 | 0.969× | 0.925× | +4.71% | +2.14% to +6.75% |
| Holdout | Complete call | 15/15 | 5.506× | 5.524× | -0.33% | -1.41% to +0.66% |
| Holdout | Compiled entry | 15/15 | 5.451× | 5.472× | -0.40% | -1.39% to +1.24% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 12/15 | 12/15 | deriche (<1.000×), seidel-2d (0.999×), 2mm (0.991×), durbin (0.961×), correlation (0.915×), nussinov (0.883×), gemm (0.828×), doitgen (0.750×), 3mm (0.740×), atax (0.716×), covariance (0.634×), bicg (0.590×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 11/15 | 12/15 | deriche (0.987×), seidel-2d (0.982×), gemm (0.960×), gramschmidt (0.952×), correlation (0.940×), covariance (0.901×), nussinov (0.895×), mvt (0.878×), cholesky (0.875×), atax (0.866×), doitgen (0.726×), bicg (0.639×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| mvt | 1.037× | 1.094× | -5.21% | 0.842× | 0.878× | -4.03% |
| gramschmidt | 1.042× | 1.079× | -3.37% | 0.952× | 0.952× | +0.00% |
| cholesky | 0.980× | 1.017× | -3.64% | 0.872× | 0.875× | -0.37% |
| deriche | 0.994× | 1.000× | -0.64% | 0.983× | 0.987× | -0.37% |
| seidel-2d | 0.993× | 0.999× | -0.55% | 0.989× | 0.982× | +0.62% |
| 2mm | 1.019× | 0.991× | +2.81% | 1.375× | 1.337× | +2.78% |
| durbin | 0.960× | 0.961× | -0.03% | 1.097× | 1.081× | +1.50% |
| correlation | 0.902× | 0.915× | -1.38% | 0.911× | 0.940× | -3.16% |
| nussinov | 0.876× | 0.883× | -0.77% | 0.851× | 0.895× | -4.96% |
| gemm | 0.828× | 0.828× | -0.01% | 1.020× | 0.960× | +6.28% |
| doitgen | 0.785× | 0.750× | +4.63% | 0.753× | 0.726× | +3.78% |
| 3mm | 0.850× | 0.740× | +14.87% | 2.025× | 1.043× | +94.22% |
| atax | 0.729× | 0.716× | +1.74% | 0.883× | 0.866× | +1.94% |
| covariance | 0.638× | 0.634× | +0.51% | 0.934× | 0.901× | +3.64% |
| bicg | 0.603× | 0.590× | +2.06% | 0.611× | 0.639× | -4.28% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.083× | 23.102× | -0.08% | 24.269× | 23.881× | +1.62% |
| adi | 20.254× | 20.332× | -0.38% | 20.426× | 20.516× | -0.44% |
| ludcmp | 20.001× | 20.036× | -0.17% | 24.069× | 23.992× | +0.32% |
| jacobi-2d | 15.746× | 15.630× | +0.75% | 14.287× | 14.366× | -0.55% |
| jacobi-1d | 11.440× | 11.692× | -2.15% | 9.240× | 9.558× | -3.33% |
| heat-3d | 9.939× | 9.975× | -0.36% | 9.973× | 9.953× | +0.19% |
| floyd-warshall | 8.688× | 8.653× | +0.40% | 7.693× | 7.695× | -0.02% |
| fdtd-2d | 7.306× | 7.378× | -0.98% | 7.458× | 7.320× | +1.88% |
| gemver | 3.614× | 3.490× | +3.57% | 3.314× | 3.572× | -7.23% |
| gesummv | 2.028× | 2.043× | -0.71% | 2.417× | 2.458× | -1.69% |
| trmm | 2.023× | 2.001× | +1.14% | 1.559× | 1.579× | -1.23% |
| symm | 1.875× | 1.899× | -1.26% | 1.795× | 1.835× | -2.18% |
| syr2k | 1.761× | 1.805× | -2.44% | 1.703× | 1.703× | -0.00% |
| trisolv | 1.569× | 1.599× | -1.89% | 2.110× | 1.936× | +9.01% |
| syrk | 1.585× | 1.589× | -0.26% | 1.535× | 1.558× | -1.49% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.294× | 1.235× | +4.78% |
| 3mm | 1.093× | 1.025× | +6.63% |
| atax | 0.852× | 0.853× | -0.09% |
| gemm | 0.621× | 0.665× | -6.60% |
| doitgen | 0.638× | 0.645× | -1.03% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 9/15 | 9/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.853×), gemm (0.665×), doitgen (0.645×) |
| Holdout | 0/15 | — | — | No direct measurement |
