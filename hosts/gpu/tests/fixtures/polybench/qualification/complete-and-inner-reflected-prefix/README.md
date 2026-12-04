# Complete-call and compiled-entry PolyBench timings

The optimization set selected one checked bound for the ordered dot over a forward and reflected vector prefix. The fixed holdout ran after PR #1001 commit `febd216971` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Durbin is the only changed Object and linked program. The other 29 complete-call and compiled-entry workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The two ordered dot streams share a single bound derived from the exact exclusive range. The phase validates the immutable vector once. Each reached dot starts with four setup instructions, down from 38. Independently verified source examples with seven and eleven elements exercise both original multiplication operand orders. A shifted reflection keeps the existing general ordered fold. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `013a9dc2925e7784673e65a25645c9c6f83f5dd3`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.043× | 1.036× | +0.68% | -1.10% to +3.42% |
| Optimization | Compiled entry | 15/15 | 1.089× | 1.078× | +1.00% | -1.19% to +2.57% |
| Holdout | Complete call | 15/15 | 5.554× | 5.507× | +0.85% | -0.72% to +2.00% |
| Holdout | Compiled entry | 15/15 | 5.446× | 5.498× | -0.94% | -2.61% to +0.61% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 9/15 | 8/15 | deriche (0.999×), seidel-2d (0.991×), correlation (0.913×), nussinov (0.888×), atax (0.860×), gemm (0.794×), covariance (0.775×), doitgen (0.739×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 8/15 | 8/15 | deriche (0.987×), seidel-2d (0.987×), bicg (0.957×), gemm (0.945×), correlation (0.926×), nussinov (0.849×), cholesky (0.847×), doitgen (0.764×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 2.000× | 1.895× | +5.51% | 1.668× | 1.620× | +2.97% |
| 2mm | 1.471× | 1.470× | +0.03% | 1.859× | 1.731× | +7.40% |
| mvt | 1.474× | 1.421× | +3.70% | 1.031× | 1.031× | +0.00% |
| durbin | 1.143× | 1.182× | -3.30% | 1.300× | 1.316× | -1.25% |
| 3mm | 1.081× | 1.087× | -0.56% | 1.725× | 1.742× | -0.94% |
| bicg | 1.012× | 1.035× | -2.26% | 0.929× | 0.957× | -3.01% |
| cholesky | 0.986× | 1.020× | -3.36% | 0.859× | 0.847× | +1.44% |
| deriche | 0.991× | 0.999× | -0.78% | 0.977× | 0.987× | -0.96% |
| seidel-2d | 0.994× | 0.991× | +0.26% | 0.989× | 0.987× | +0.24% |
| correlation | 0.900× | 0.913× | -1.42% | 0.931× | 0.926× | +0.53% |
| nussinov | 0.892× | 0.888× | +0.42% | 0.845× | 0.849× | -0.53% |
| atax | 0.899× | 0.860× | +4.45% | 1.050× | 1.017× | +3.27% |
| gemm | 0.854× | 0.794× | +7.56% | 0.960× | 0.945× | +1.58% |
| covariance | 0.750× | 0.775× | -3.28% | 1.057× | 1.019× | +3.70% |
| doitgen | 0.770× | 0.739× | +4.09% | 0.772× | 0.764× | +0.94% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.563× | 22.404× | +0.71% | 24.064× | 24.196× | -0.54% |
| adi | 20.500× | 20.414× | +0.42% | 20.410× | 20.488× | -0.38% |
| ludcmp | 19.885× | 19.910× | -0.13% | 22.920× | 22.899× | +0.09% |
| jacobi-2d | 15.427× | 15.433× | -0.04% | 14.311× | 14.352× | -0.29% |
| jacobi-1d | 10.552× | 10.508× | +0.43% | 9.967× | 10.059× | -0.91% |
| heat-3d | 9.957× | 9.913× | +0.45% | 10.077× | 10.083× | -0.06% |
| floyd-warshall | 8.659× | 8.692× | -0.38% | 7.590× | 7.645× | -0.73% |
| fdtd-2d | 7.190× | 7.267× | -1.06% | 7.379× | 7.370× | +0.12% |
| gemver | 4.131× | 3.941× | +4.83% | 3.432× | 3.273× | +4.86% |
| gesummv | 2.246× | 2.145× | +4.74% | 2.359× | 2.359× | +0.02% |
| trmm | 2.133× | 2.032× | +5.00% | 1.460× | 1.620× | -9.87% |
| symm | 1.928× | 1.868× | +3.21% | 1.853× | 1.864× | -0.64% |
| syr2k | 1.852× | 1.814× | +2.12% | 1.699× | 1.740× | -2.34% |
| syrk | 1.527× | 1.559× | -2.00% | 1.550× | 1.535× | +1.02% |
| trisolv | 1.474× | 1.551× | -4.96% | 2.104× | 2.188× | -3.84% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.437× | 1.495× | -3.88% |
| 3mm | 1.250× | 1.317× | -5.06% |
| atax | 0.824× | 0.839× | -1.85% |
| doitgen | 0.642× | 0.649× | -1.02% |
| gemm | 0.639× | 0.639× | +0.00% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.839×), doitgen (0.649×), gemm (0.639×) |
| Holdout | 0/15 | — | — | No direct measurement |
