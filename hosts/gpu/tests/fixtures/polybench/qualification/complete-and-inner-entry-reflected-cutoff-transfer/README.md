# Complete-call and compiled-entry PolyBench timings

The optimization set selected the proved unit cutoff transfer. The fixed holdout ran after PR #1001 commit `be163a8e0f` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The compiler proves which state transitions can forward the ordered Durbin prefix without a new comparison. Across both sets, 29 programs keep byte-identical Objects and timing workers in the two compiler arms. Both compiler arms use the same host source and frozen C controls. The previous compiler was relinked with the current host before comparison. The compiler was selected before holdout timing. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The compiler proves that each continuing constructor follows the reflected update and increments the same cutoff by one. The ordered dot reuses the carried prefix immediately. The source variant that advances by two retains its dynamic check. Retain the proved unit cutoff transfer. Eight matched comparisons put the compiled-entry point estimate below C, with the absolute interval spanning parity. durbin complete call moved from 0.941× to 0.937× C (+0.52%, 95% interval -2.26% to +3.48%). Compiled entry moved from 1.011× to 0.994× C (+1.77%, 95% interval -0.79% to +4.26%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Durbin confirmations](../component-entry-reflected-cutoff-transfer/README.md)

Compiler commit `3fabdbadb2d26f1e0a96fdcbdea85ca0ce59af60`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.837× | 0.855× | -2.19% | -3.71% to +0.47% |
| Optimization | Compiled entry | 15/15 | 0.905× | 0.911× | -0.56% | -2.32% to +1.14% |
| Holdout | Complete call | 15/15 | 5.504× | 5.518× | -0.25% | -1.46% to +1.04% |
| Holdout | Compiled entry | 15/15 | 5.478× | 5.477× | +0.01% | -0.77% to +1.20% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 13/15 | 14/15 | seidel-2d (0.993×), deriche (0.986×), correlation (0.983×), cholesky (0.970×), mvt (0.966×), nussinov (0.941×), 2mm (0.887×), durbin (0.885×), doitgen (0.843×), gemm (0.837×), 3mm (0.741×), atax (0.674×), covariance (0.641×), bicg (0.605×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 12/15 | 13/15 | seidel-2d (<1.000×), deriche (0.994×), durbin (0.985×), gramschmidt (0.970×), 3mm (0.958×), correlation (0.937×), atax (0.912×), cholesky (0.898×), covariance (0.869×), nussinov (0.863×), mvt (0.800×), doitgen (0.747×), bicg (0.671×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.000× | 1.053× | -5.06% | 0.941× | 0.970× | -3.03% |
| seidel-2d | 0.993× | 0.993× | +0.02% | 0.991× | 1.000× | -0.81% |
| deriche | 0.999× | 0.986× | +1.24% | 0.992× | 0.994× | -0.22% |
| correlation | 0.926× | 0.983× | -5.77% | 0.961× | 0.937× | +2.56% |
| cholesky | 1.013× | 0.970× | +4.47% | 0.886× | 0.898× | -1.37% |
| mvt | 0.967× | 0.966× | +0.08% | 0.800× | 0.800× | +0.00% |
| nussinov | 0.881× | 0.941× | -6.36% | 0.932× | 0.863× | +8.09% |
| 2mm | 0.897× | 0.887× | +1.06% | 1.125× | 1.163× | -3.20% |
| durbin | 0.923× | 0.885× | +4.35% | 1.032× | 0.985× | +4.76% |
| doitgen | 0.735× | 0.843× | -12.86% | 0.761× | 0.747× | +1.88% |
| gemm | 0.812× | 0.837× | -2.95% | 1.000× | 1.005× | -0.47% |
| 3mm | 0.712× | 0.741× | -3.96% | 1.000× | 0.958× | +4.36% |
| atax | 0.663× | 0.674× | -1.70% | 0.808× | 0.912× | -11.49% |
| covariance | 0.654× | 0.641× | +1.96% | 0.892× | 0.869× | +2.70% |
| bicg | 0.570× | 0.605× | -5.72% | 0.603× | 0.671× | -10.14% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.685× | 22.933× | -1.08% | 23.537× | 24.013× | -1.98% |
| adi | 20.337× | 20.327× | +0.05% | 20.494× | 20.407× | +0.43% |
| ludcmp | 20.306× | 20.077× | +1.14% | 23.263× | 23.022× | +1.05% |
| jacobi-2d | 15.729× | 16.035× | -1.91% | 14.489× | 14.497× | -0.06% |
| jacobi-1d | 11.492× | 11.990× | -4.16% | 10.429× | 10.095× | +3.31% |
| heat-3d | 10.072× | 9.968× | +1.05% | 9.912× | 9.914× | -0.02% |
| floyd-warshall | 8.672× | 8.667× | +0.06% | 7.730× | 7.672× | +0.75% |
| fdtd-2d | 7.374× | 7.429× | -0.73% | 7.503× | 7.448× | +0.74% |
| gemver | 3.709× | 3.790× | -2.14% | 3.522× | 3.511× | +0.33% |
| trmm | 1.946× | 2.069× | -5.95% | 1.406× | 1.568× | -10.28% |
| gesummv | 2.014× | 2.028× | -0.68% | 2.605× | 2.480× | +5.02% |
| symm | 1.897× | 1.915× | -0.94% | 1.875× | 1.823× | +2.83% |
| syr2k | 1.772× | 1.801× | -1.60% | 1.727× | 1.749× | -1.24% |
| syrk | 1.566× | 1.562× | +0.26% | 1.572× | 1.552× | +1.25% |
| trisolv | 1.543× | 1.353× | +14.08% | 1.875× | 1.896× | -1.11% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.398× | 1.265× | +10.47% |
| 3mm | 1.023× | 0.984× | +3.93% |
| atax | 0.917× | 0.900× | +1.87% |
| doitgen | 0.648× | 0.669× | -3.09% |
| gemm | 0.617× | 0.631× | -2.22% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 10/15 | 12/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 4/5 | 3mm (0.984×), atax (0.900×), doitgen (0.669×), gemm (0.631×) |
| Holdout | 0/15 | — | — | No direct measurement |
