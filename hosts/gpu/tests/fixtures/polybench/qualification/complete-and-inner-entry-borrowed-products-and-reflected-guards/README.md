# Complete-call and compiled-entry PolyBench timings

The optimization set selected existing F64 input loans and paired SIMD coefficient loads and an inherited reflected cutoff and borrowed-input admission. The fixed holdout ran after PR #1001 commit `024e9c3923` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The 2mm compact entry reuses its existing F64 input loans and pairs adjacent coefficient loads. Durbin reuses an admitted cutoff through its private update. Across both sets, 28 programs keep byte-identical Objects and timing workers in the two compiler arms. Both compiler arms use the same host source and frozen C controls. The previous compiler was relinked with the current host before comparison. The compiler was selected before holdout timing. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The guarded row-product entry reuses the shared F64 input loans supplied by the compact caller. It keeps checked shape, conformance, storage capacity and ordinary source replay. The AArch64 row tile uses one paired load for two adjacent coefficient vectors, preserving order. The complete-call clock includes argument binding and reclamation. Retain the checked F64 loan entry and paired SIMD loads on their complete-call evidence. 2mm complete call moved from 0.876× to 0.825× C (+6.11%, 95% interval +2.09% to +10.12%). Compiled entry moved from 1.171× to 1.135× C (+3.21%, 95% interval -1.27% to +9.17%). The ordinary caller checks borrowed input owners once before running the specialized source entry. The private reflected phase shares one checked cutoff with the subsequent captured read, same-bank update and increment. The source keeps its original ordered dot, term forwarding, exceptional values and cold continuation. Retain the checked reflected bounds and the borrowed-input route on their complete-call evidence. durbin complete call moved from 0.956× to 0.902× C (+5.91%, 95% interval +2.37% to +8.87%). Compiled entry moved from 1.037× to 1.049× C (-1.18%, 95% interval -3.53% to +1.55%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[2mm measurements](../component-entry-proved-borrowed-product-packet/README.md) · [Durbin measurements](../component-entry-reflected-prefix-shared-bounds/README.md)

Compiler commit `6a3e3077dcc4d5ed1e76a1746e8cb0d42b2b07b9`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.845× | 0.831× | +1.69% | -0.54% to +3.49% |
| Optimization | Compiled entry | 15/15 | 0.896× | 0.903× | -0.76% | -2.42% to +1.20% |
| Holdout | Complete call | 15/15 | 5.440× | 5.467× | -0.48% | -1.55% to +1.14% |
| Holdout | Compiled entry | 15/15 | 5.481× | 5.484× | -0.06% | -1.30% to +1.47% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 12/15 | 14/15 | deriche (0.997×), seidel-2d (0.997×), gramschmidt (0.982×), mvt (0.944×), correlation (0.928×), durbin (0.921×), nussinov (0.856×), 2mm (0.853×), gemm (0.795×), doitgen (0.771×), 3mm (0.741×), atax (0.711×), covariance (0.633×), bicg (0.529×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 12/15 | 13/15 | 3mm (<1.000×), seidel-2d (0.989×), gramschmidt (0.988×), deriche (0.985×), gemm (0.941×), correlation (0.925×), covariance (0.910×), cholesky (0.897×), nussinov (0.839×), mvt (0.800×), atax (0.766×), doitgen (0.731×), bicg (0.681×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| cholesky | 0.960× | 1.007× | -4.63% | 0.922× | 0.897× | +2.87% |
| deriche | 1.005× | 0.997× | +0.79% | 0.985× | 0.985× | +0.07% |
| seidel-2d | 0.998× | 0.997× | +0.08% | 0.976× | 0.989× | -1.32% |
| gramschmidt | 1.054× | 0.982× | +7.24% | 0.958× | 0.988× | -3.05% |
| mvt | 1.000× | 0.944× | +5.88% | 0.767× | 0.800× | -4.15% |
| correlation | 0.923× | 0.928× | -0.45% | 0.935× | 0.925× | +1.10% |
| durbin | 0.908× | 0.921× | -1.41% | 1.050× | 1.033× | +1.63% |
| nussinov | 0.894× | 0.856× | +4.41% | 0.828× | 0.839× | -1.39% |
| 2mm | 0.881× | 0.853× | +3.23% | 1.111× | 1.197× | -7.20% |
| gemm | 0.775× | 0.795× | -2.55% | 0.965× | 0.941× | +2.61% |
| doitgen | 0.807× | 0.771× | +4.71% | 0.704× | 0.731× | -3.76% |
| 3mm | 0.735× | 0.741× | -0.80% | 1.025× | 1.000× | +2.54% |
| atax | 0.697× | 0.711× | -1.91% | 0.750× | 0.766× | -2.14% |
| covariance | 0.639× | 0.633× | +0.97% | 0.886× | 0.910× | -2.61% |
| bicg | 0.588× | 0.529× | +11.04% | 0.710× | 0.681× | +4.19% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.745× | 22.688× | +0.25% | 23.424× | 23.368× | +0.24% |
| ludcmp | 20.637× | 20.808× | -0.82% | 23.747× | 23.872× | -0.53% |
| adi | 20.109× | 20.342× | -1.14% | 20.516× | 20.444× | +0.35% |
| jacobi-2d | 15.533× | 15.717× | -1.17% | 14.377× | 14.416× | -0.27% |
| jacobi-1d | 11.143× | 11.144× | -0.01% | 10.048× | 9.905× | +1.44% |
| heat-3d | 9.943× | 9.919× | +0.24% | 9.914× | 9.902× | +0.12% |
| floyd-warshall | 8.682× | 8.659× | +0.27% | 7.708× | 7.664× | +0.58% |
| fdtd-2d | 7.399× | 7.297× | +1.39% | 7.481× | 7.430× | +0.70% |
| gemver | 3.674× | 3.674× | -0.01% | 3.536× | 3.750× | -5.72% |
| trmm | 1.977× | 2.046× | -3.37% | 1.693× | 1.634× | +3.60% |
| symm | 1.886× | 1.886× | -0.00% | 1.787× | 1.798× | -0.62% |
| gesummv | 1.825× | 1.811× | +0.77% | 2.189× | 2.302× | -4.90% |
| syr2k | 1.767× | 1.754× | +0.73% | 1.704× | 1.717× | -0.73% |
| syrk | 1.518× | 1.601× | -5.21% | 1.575× | 1.625× | -3.08% |
| trisolv | 1.546× | 1.530× | +1.08% | 2.041× | 1.878× | +8.66% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.197× | 1.279× | -6.37% |
| 3mm | 1.026× | 1.068× | -3.98% |
| atax | 0.834× | 0.917× | -9.08% |
| doitgen | 0.667× | 0.673× | -0.99% |
| gemm | 0.657× | 0.642× | +2.26% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 9/15 | 12/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.917×), doitgen (0.673×), gemm (0.642×) |
| Holdout | 0/15 | — | — | No direct measurement |
