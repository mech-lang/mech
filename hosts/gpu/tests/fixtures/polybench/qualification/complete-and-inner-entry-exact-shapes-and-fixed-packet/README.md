# Complete-call and compiled-entry PolyBench timings

The optimization set selected reuse of admitted shapes and fixed reflected view metadata. The fixed holdout ran after PR #1001 commit `05f4087e3b` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. 2mm reuses the admitted dense shape at its epilogues. Durbin passes a shorter reflected-phase packet. Across both sets, 28 programs keep byte-identical Objects and timing workers in the two compiler arms. All control actors match the previously published worker bytes. The compiler was selected before holdout timing. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

An ordinary dense row-product entry now uses short exact-shape checks at scalar and exact-matrix epilogues. The compiler reuses the element count from an admitted operand. The reflected phase keeps validated capacity, owner and shape words in its caller. Durbin passes 7 packet words in place of 15 and reserves 4 output words in place of 11. The phase keeps its source-order arithmetic and checked cold exports. Retain the exact epilogue admission and fixed reflected packet on their complete-call evidence. 2mm complete call moved from 0.980× to 0.916× C (+6.95%, 95% interval +3.67% to +11.48%). Compiled entry moved from 1.161× to 1.123× C (+3.38%, 95% interval -0.26% to +7.81%). durbin complete call moved from 0.997× to 0.961× C (+3.75%, 95% interval +0.63% to +7.35%). Compiled entry moved from 1.087× to 1.095× C (-0.75%, 95% interval -3.38% to +3.02%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-entry-exact-shapes-and-fixed-packet/README.md)

Compiler commit `11486e29a4e63d0fa223343659b5ffac354016e2`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.854× | 0.852× | +0.20% | -2.49% to +3.82% |
| Optimization | Compiled entry | 15/15 | 0.921× | 0.915× | +0.69% | -1.65% to +3.31% |
| Holdout | Complete call | 15/15 | 5.495× | 5.485× | +0.17% | -0.88% to +1.66% |
| Holdout | Compiled entry | 15/15 | 5.485× | 5.489× | -0.09% | -2.05% to +2.15% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 13/15 | 13/15 | cholesky (0.993×), seidel-2d (0.988×), 2mm (0.982×), nussinov (0.916×), doitgen (0.912×), mvt (0.889×), durbin (0.886×), gemm (0.854×), correlation (0.852×), 3mm (0.730×), atax (0.666×), covariance (0.638×), bicg (0.593×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 12/15 | 13/15 | 3mm (0.991×), seidel-2d (0.986×), deriche (0.975×), gramschmidt (0.953×), nussinov (0.947×), gemm (0.942×), correlation (0.923×), cholesky (0.910×), covariance (0.881×), mvt (0.857×), atax (0.817×), doitgen (0.738×), bicg (0.662×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.011× | 1.057× | -4.35% | 0.941× | 0.953× | -1.24% |
| deriche | 0.975× | 1.010× | -3.45% | 0.980× | 0.975× | +0.59% |
| cholesky | 0.977× | 0.993× | -1.62% | 0.984× | 0.910× | +8.10% |
| seidel-2d | 0.996× | 0.988× | +0.78% | 0.990× | 0.986× | +0.38% |
| 2mm | 1.000× | 0.982× | +1.83% | 1.155× | 1.167× | -1.05% |
| nussinov | 0.947× | 0.916× | +3.37% | 0.860× | 0.947× | -9.18% |
| doitgen | 0.877× | 0.912× | -3.82% | 0.766× | 0.738× | +3.75% |
| mvt | 0.889× | 0.889× | -0.04% | 0.892× | 0.857× | +4.15% |
| durbin | 0.911× | 0.886× | +2.85% | 1.117× | 1.100× | +1.49% |
| gemm | 0.801× | 0.854× | -6.25% | 0.942× | 0.942× | +0.00% |
| correlation | 0.884× | 0.852× | +3.75% | 0.957× | 0.923× | +3.64% |
| 3mm | 0.782× | 0.730× | +7.07% | 1.009× | 0.991× | +1.74% |
| atax | 0.690× | 0.666× | +3.64% | 0.800× | 0.817× | -2.06% |
| covariance | 0.626× | 0.638× | -1.86% | 0.890× | 0.881× | +1.04% |
| bicg | 0.605× | 0.593× | +2.02% | 0.662× | 0.662× | +0.00% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.009× | 23.246× | -1.02% | 24.431× | 24.565× | -0.55% |
| ludcmp | 20.387× | 20.662× | -1.33% | 23.384× | 22.820× | +2.48% |
| adi | 20.388× | 20.377× | +0.06% | 20.547× | 20.439× | +0.53% |
| jacobi-2d | 15.743× | 15.703× | +0.26% | 14.663× | 14.332× | +2.31% |
| jacobi-1d | 10.598× | 10.416× | +1.75% | 9.866× | 9.775× | +0.93% |
| heat-3d | 9.843× | 9.812× | +0.31% | 9.924× | 10.087× | -1.61% |
| floyd-warshall | 8.734× | 8.682× | +0.59% | 7.650× | 7.559× | +1.20% |
| fdtd-2d | 7.335× | 7.320× | +0.20% | 7.526× | 7.538× | -0.16% |
| gemver | 3.786× | 3.857× | -1.84% | 3.533× | 3.304× | +6.92% |
| trmm | 2.008× | 1.977× | +1.57% | 1.582× | 1.693× | -6.56% |
| symm | 1.951× | 1.951× | +0.00% | 1.820× | 1.878× | -3.10% |
| gesummv | 1.986× | 1.903× | +4.34% | 2.181× | 2.199× | -0.83% |
| syr2k | 1.789× | 1.770× | +1.07% | 1.702× | 1.751× | -2.84% |
| syrk | 1.595× | 1.631× | -2.18% | 1.599× | 1.623× | -1.47% |
| trisolv | 1.486× | 1.500× | -0.99% | 2.088× | 2.044× | +2.15% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.265× | 1.265× | -0.02% |
| 3mm | 1.127× | 1.017× | +10.84% |
| atax | 0.897× | 0.896× | +0.05% |
| gemm | 0.616× | 0.641× | -3.80% |
| doitgen | 0.622× | 0.628× | -1.06% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 11/15 | 11/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.896×), gemm (0.641×), doitgen (0.628×) |
| Holdout | 0/15 | — | — | No direct measurement |
