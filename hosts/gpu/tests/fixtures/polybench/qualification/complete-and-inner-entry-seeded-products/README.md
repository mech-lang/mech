# Complete-call and compiled-entry PolyBench timings

The optimization set selected ordered first-term initialization and borrowed terminal products. The fixed holdout ran after PR #1001 commit `f68360d827` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Across both sets, 28 programs keep byte-identical Objects and timing workers in the two compiler arms. Both compiler arms use the same host source and frozen C controls. The compiler was selected before holdout timing. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The two-row kernel computes its first ordered term before entering the steady loop. Each accumulator starts with the original addition to +0. The generated compiled entry has no copies from the shared zero vector into the initial accumulators. The compiler routes a terminal product with a complete pointwise epilogue through the existing borrowed F64 ABI. The exclusive heap reuses its inline result backing when it fits. The original numerical body and checked compact replay are retained. A separate product-chain witness adds a matrix to the producer epilogue at a different shape. The preceding fixed-layout entry read bias rows from the first band on later bands. The correction rebases the producer's matrix leaves at each band. The witness goes from 80 different output words to zero in both source forms. The two benchmark timing actors are byte-identical before and after the correction. 2mm compiled entry moved from 1.024× to 0.988× C (+3.67%, 95% interval -0.54% to +7.18%). Complete calls moved from 0.831× to 0.803× C (+3.43%, 95% interval -1.15% to +6.62%). gemm compiled entry moved from 0.976× to 0.627× C (+55.71%, 95% interval +50.00% to +61.83%). Complete calls moved from 0.796× to 0.681× C (+16.91%, 95% interval +13.85% to +21.97%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[2mm and GEMM matched comparisons](../component-entry-seeded-products/README.md)

Compiler commit `2160a20b261509a7066fe7c321e8901f378259e5`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.844× | 0.834× | +1.20% | -0.90% to +3.00% |
| Optimization | Compiled entry | 15/15 | 0.887× | 0.859× | +3.17% | +1.45% to +4.75% |
| Holdout | Complete call | 15/15 | 5.540× | 5.548× | -0.15% | -0.92% to +1.35% |
| Holdout | Compiled entry | 15/15 | 5.475× | 5.499× | -0.44% | -2.24% to +1.07% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The optimization set reached 15 of 15 below C on compiled entry. A win at either boundary means the unrounded Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run. Durbin had the smallest compiled-entry margin, with a 95% interval of 0.969× to 1.034× C.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 12/15 | 13/15 | mvt (0.9996×), seidel-2d (0.993×), cholesky (0.963×), durbin (0.945×), nussinov (0.879×), correlation (0.872×), 3mm (0.805×), doitgen (0.776×), 2mm (0.772×), atax (0.756×), gemm (0.686×), covariance (0.623×), bicg (0.589×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 14/15 | 15/15 | durbin (0.9998×), deriche (0.988×), seidel-2d (0.986×), 3mm (0.967×), correlation (0.937×), gramschmidt (0.928×), 2mm (0.917×), cholesky (0.914×), covariance (0.912×), nussinov (0.892×), atax (0.827×), mvt (0.800×), doitgen (0.729×), bicg (0.625×), gemm (0.611×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.006× | 1.024× | -1.72% | 0.952× | 0.928× | +2.59% |
| deriche | 1.007× | 1.004× | +0.29% | 0.993× | 0.988× | +0.44% |
| mvt | 1.071× | 0.9996× | +7.16% | 0.783× | 0.800× | -2.10% |
| seidel-2d | 0.992× | 0.993× | -0.06% | 0.988× | 0.986× | +0.16% |
| cholesky | 0.973× | 0.963× | +1.04% | 0.866× | 0.914× | -5.23% |
| durbin | 0.959× | 0.945× | +1.43% | 1.032× | 0.9998× | +3.17% |
| nussinov | 0.893× | 0.879× | +1.61% | 0.959× | 0.892× | +7.47% |
| correlation | 0.889× | 0.872× | +1.96% | 0.957× | 0.937× | +2.07% |
| 3mm | 0.792× | 0.805× | -1.58% | 0.967× | 0.967× | +0.00% |
| doitgen | 0.788× | 0.776× | +1.56% | 0.715× | 0.729× | -1.90% |
| 2mm | 0.772× | 0.772× | -0.03% | 0.941× | 0.917× | +2.59% |
| atax | 0.744× | 0.756× | -1.67% | 0.759× | 0.827× | -8.30% |
| gemm | 0.806× | 0.686× | +17.39% | 0.995× | 0.611× | +62.84% |
| covariance | 0.611× | 0.623× | -1.90% | 0.874× | 0.912× | -4.09% |
| bicg | 0.556× | 0.589× | -5.70% | 0.639× | 0.625× | +2.29% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.487× | 23.342× | +0.62% | 23.791× | 23.797× | -0.02% |
| ludcmp | 20.954× | 20.908× | +0.22% | 23.593× | 23.438× | +0.66% |
| adi | 20.342× | 20.628× | -1.38% | 20.609× | 20.471× | +0.67% |
| jacobi-2d | 15.808× | 15.716× | +0.58% | 14.256× | 14.318× | -0.44% |
| jacobi-1d | 10.814× | 10.631× | +1.71% | 10.584× | 10.386× | +1.90% |
| heat-3d | 9.970× | 9.996× | -0.26% | 9.934× | 9.971× | -0.37% |
| floyd-warshall | 8.741× | 8.764× | -0.26% | 7.631× | 7.620× | +0.14% |
| fdtd-2d | 7.363× | 7.363× | -0.00% | 7.392× | 7.478× | -1.15% |
| gemver | 3.889× | 3.889× | -0.01% | 3.391× | 3.437× | -1.34% |
| gesummv | 1.916× | 2.083× | -8.00% | 2.540× | 2.480× | +2.42% |
| trmm | 2.007× | 2.015× | -0.38% | 1.507× | 1.684× | -10.54% |
| symm | 1.905× | 1.911× | -0.32% | 1.856× | 1.780× | +4.22% |
| syr2k | 1.802× | 1.764× | +2.14% | 1.751× | 1.704× | +2.80% |
| syrk | 1.607× | 1.599× | +0.51% | 1.559× | 1.617× | -3.56% |
| trisolv | 1.570× | 1.523× | +3.08% | 1.851× | 1.872× | -1.12% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.193× | 1.205× | -0.98% |
| 3mm | 1.000× | 1.017× | -1.65% |
| atax | 1.036× | 0.947× | +9.46% |
| gemm | 0.639× | 0.683× | -6.52% |
| doitgen | 0.651× | 0.658× | -1.02% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 11/15 | 13/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 2/5 | 3/5 | atax (0.947×), gemm (0.683×), doitgen (0.658×) |
| Holdout | 0/15 | — | — | No direct measurement |
