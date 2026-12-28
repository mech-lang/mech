# Complete-call and compiled-entry PolyBench timings

The optimization set selected storing scaled coefficients directly from the ordered reduction. The independent holdout ran after PR #1001 commit `312bc960c8` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were correlation. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `b8ca336449d3ceadcc7b0b46b3a586683d0642f5`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.326× | 1.330× | -0.27% | -2.17% to +2.97% |
| Optimization | Compiled entry | 15/15 | 1.378× | 1.388× | -0.72% | -2.09% to +1.59% |
| Holdout | Complete call | 15/15 | 5.441× | 5.402× | +0.71% | -1.08% to +2.20% |
| Holdout | Compiled entry | 15/15 | 5.413× | 5.503× | -1.63% | -3.17% to +1.18% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 5/15 | 5/15 | seidel-2d (0.994×), doitgen (0.952×), nussinov (0.938×), gemm (0.849×), covariance (0.778×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 4/15 | 4/15 | seidel-2d (0.986×), gemm (0.961×), nussinov (0.835×), doitgen (0.715×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 3.375× | 3.131× | +7.80% | 3.121× | 3.217× | -2.99% |
| deriche | 2.077× | 2.086× | -0.44% | 2.123× | 2.136× | -0.62% |
| mvt | 2.102× | 2.016× | +4.29% | 1.434× | 1.367× | +4.92% |
| 3mm | 2.275× | 1.949× | +16.72% | 1.783× | 1.908× | -6.54% |
| cholesky | 1.578× | 1.606× | -1.70% | 1.490× | 1.477× | +0.88% |
| durbin | 1.500× | 1.448× | +3.64% | 1.584× | 1.700× | -6.83% |
| atax | 1.379× | 1.403× | -1.73% | 1.734× | 1.634× | +6.12% |
| 2mm | 1.194× | 1.242× | -3.90% | 2.191× | 2.417× | -9.35% |
| bicg | 1.189× | 1.094× | +8.62% | 1.041× | 1.108× | -6.06% |
| correlation | 1.103× | 1.078× | +2.28% | 1.198× | 1.159× | +3.34% |
| seidel-2d | 0.993× | 0.994× | -0.08% | 0.990× | 0.986× | +0.36% |
| doitgen | 0.783× | 0.952× | -17.70% | 0.750× | 0.715× | +4.87% |
| nussinov | 0.879× | 0.938× | -6.34% | 0.853× | 0.835× | +2.15% |
| gemm | 0.794× | 0.849× | -6.50% | 0.966× | 0.961× | +0.50% |
| covariance | 0.744× | 0.778× | -4.46% | 1.056× | 1.056× | +0.01% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.229× | 23.388× | -0.68% | 23.148× | 23.137× | +0.05% |
| ludcmp | 20.587× | 20.659× | -0.35% | 23.059× | 22.993× | +0.29% |
| adi | 20.326× | 20.385× | -0.29% | 20.534× | 20.673× | -0.67% |
| jacobi-2d | 15.779× | 15.853× | -0.47% | 14.815× | 14.842× | -0.18% |
| jacobi-1d | 10.857× | 11.189× | -2.96% | 10.603× | 10.854× | -2.31% |
| heat-3d | 9.854× | 9.772× | +0.84% | 9.942× | 9.939× | +0.04% |
| floyd-warshall | 8.636× | 8.730× | -1.08% | 7.695× | 7.669× | +0.34% |
| fdtd-2d | 7.408× | 7.299× | +1.49% | 7.336× | 7.448× | -1.51% |
| gemver | 3.589× | 3.672× | -2.25% | 3.187× | 3.198× | -0.32% |
| symm | 2.307× | 2.030× | +13.66% | 1.843× | 1.832× | +0.63% |
| syr2k | 1.868× | 1.848× | +1.05% | 1.696× | 1.779× | -4.63% |
| gesummv | 1.842× | 1.815× | +1.48% | 2.033× | 1.947× | +4.42% |
| syrk | 1.508× | 1.551× | -2.79% | 1.349× | 1.360× | -0.85% |
| trisolv | 1.543× | 1.528× | +0.94% | 2.262× | 2.371× | -4.60% |
| trmm | 1.557× | 1.511× | +3.03% | 1.682× | 1.954× | -13.95% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.545× | 1.544× | +0.02% |
| 3mm | 1.319× | 1.362× | -3.10% |
| doitgen | 0.667× | 0.667× | +0.00% |
| gemm | 0.649× | 0.634× | +2.34% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | doitgen (0.667×), gemm (0.634×) |
| Holdout | 0/15 | — | — | No direct measurement |
