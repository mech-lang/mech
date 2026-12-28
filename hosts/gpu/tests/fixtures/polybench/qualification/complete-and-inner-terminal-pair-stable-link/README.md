# Complete-call and compiled-entry PolyBench timings

The optimization set selected complete invocation teardown for an admitted terminal F64 output pair. The fixed holdout ran after PR #1001 commit `53c9141581` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. BiCG and MVT are the changed programs in the optimization set. Across both sets, 28 programs keep byte-identical Objects and timing workers in the two compiler arms. The prepared executables are byte-identical in both arms. Every baseline complete-call worker matches the previously published worker bytes. The two changed complete-call workers were selected before holdout. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The exported lifetime capability lets complete-call consumers reclaim the inline pair together after consuming both results. The executed cleanup replaces two explicit owner releases and two ordinary discard scans. The numerical instructions, physical allocations and logical bookkeeping before cleanup match. Preserve the previously supported BiCG complete-call gain and restore ordinary executable identity. BICG complete call moved from 0.597× to 0.561× C (+6.54%, 95% interval +2.17% to +13.45%). MVT complete call moved from 1.074× to 1.038× C (+3.44%, 95% interval -1.56% to +6.55%). BICG is faster in the repaired comparisons. MVT is inconclusive in the repaired comparisons. Prepared executables are byte-identical. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-terminal-pair-stable-link/README.md)

Compiler commit `6604c9336f4783d95d2693990b0f0773f662b610`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.893× | 0.878× | +1.68% | -0.79% to +3.53% |
| Optimization | Compiled entry | 15/15 | 0.958× | 0.947× | +1.20% | -2.92% to +5.77% |
| Holdout | Complete call | 15/15 | 5.501× | 5.514× | -0.25% | -1.84% to +1.64% |
| Holdout | Compiled entry | 15/15 | 5.459× | 5.387× | +1.33% | -4.38% to +4.01% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 13/15 | deriche (0.996×), seidel-2d (0.995×), durbin (0.987×), cholesky (0.986×), 2mm (0.973×), 3mm (0.893×), nussinov (0.891×), correlation (0.874×), gemm (0.815×), doitgen (0.806×), atax (0.725×), covariance (0.625×), bicg (0.570×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 11/15 | 11/15 | deriche (0.982×), seidel-2d (0.970×), gemm (0.966×), cholesky (0.888×), correlation (0.878×), atax (0.875×), covariance (0.869×), nussinov (0.848×), mvt (0.788×), doitgen (0.704×), bicg (0.597×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.179× | 1.226× | -3.88% | 1.024× | 1.078× | -5.03% |
| mvt | 1.035× | 1.053× | -1.68% | 0.757× | 0.788× | -3.83% |
| deriche | 0.986× | 0.996× | -1.00% | 0.977× | 0.982× | -0.60% |
| seidel-2d | 0.990× | 0.995× | -0.58% | 0.989× | 0.970× | +2.00% |
| durbin | 1.027× | 0.987× | +3.97% | 1.049× | 1.033× | +1.56% |
| cholesky | 1.000× | 0.986× | +1.41% | 0.904× | 0.888× | +1.80% |
| 2mm | 1.009× | 0.973× | +3.75% | 1.195× | 1.272× | -6.10% |
| 3mm | 0.905× | 0.893× | +1.31% | 2.475× | 2.025× | +22.18% |
| nussinov | 0.948× | 0.891× | +6.47% | 0.874× | 0.848× | +3.05% |
| correlation | 0.913× | 0.874× | +4.46% | 0.932× | 0.878× | +6.11% |
| gemm | 0.835× | 0.815× | +2.43% | 0.975× | 0.966× | +1.01% |
| doitgen | 0.824× | 0.806× | +2.26% | 0.704× | 0.704× | +0.00% |
| atax | 0.700× | 0.725× | -3.39% | 0.857× | 0.875× | -2.06% |
| covariance | 0.678× | 0.625× | +8.50% | 0.855× | 0.869× | -1.61% |
| bicg | 0.582× | 0.570× | +2.01% | 0.611× | 0.597× | +2.35% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.953× | 23.321× | -1.58% | 23.531× | 23.422× | +0.46% |
| ludcmp | 20.157× | 20.335× | -0.87% | 23.049× | 23.143× | -0.41% |
| adi | 19.594× | 19.762× | -0.85% | 20.304× | 20.270× | +0.17% |
| jacobi-2d | 15.675× | 15.806× | -0.83% | 14.874× | 14.667× | +1.41% |
| jacobi-1d | 11.691× | 11.692× | -0.01% | 9.675× | 10.083× | -4.05% |
| heat-3d | 9.895× | 9.810× | +0.87% | 9.924× | 9.803× | +1.23% |
| floyd-warshall | 8.632× | 8.747× | -1.32% | 7.654× | 7.599× | +0.73% |
| fdtd-2d | 7.402× | 7.474× | -0.96% | 7.334× | 7.215× | +1.66% |
| gemver | 4.085× | 3.880× | +5.28% | 3.460× | 3.123× | +10.78% |
| trmm | 2.083× | 2.053× | +1.50% | 1.519× | 1.519× | -0.01% |
| symm | 1.988× | 2.006× | -0.90% | 1.917× | 1.944× | -1.43% |
| gesummv | 1.959× | 1.932× | +1.41% | 2.393× | 2.216× | +7.96% |
| syr2k | 1.829× | 1.891× | -3.30% | 1.730× | 1.742× | -0.70% |
| syrk | 1.651× | 1.682× | -1.86% | 1.548× | 1.548× | -0.01% |
| trisolv | 1.215× | 1.215× | +0.00% | 1.999× | 1.939× | +3.09% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.293× | 1.256× | +2.91% |
| 3mm | 1.060× | 1.009× | +5.06% |
| atax | 0.914× | 0.931× | -1.87% |
| doitgen | 0.658× | 0.644× | +2.12% |
| gemm | 0.636× | 0.640× | -0.76% |

### Programs below C on both clocks

| Set | Previous | Current |
| --- | ---: | ---: |
| Optimization | 9/15 | 10/15 |
| Holdout | 0/15 | 0/15 |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.931×), doitgen (0.644×), gemm (0.640×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | deriche | 0.99573× | 0.982× to 1.009× |
| Complete call | seidel-2d | 0.99545× | 0.991× to 1.010× |
| Complete call | durbin | 0.98737× | 0.921× to 1.066× |
| Complete call | cholesky | 0.98618× | 0.966× to 1.024× |
| Complete call | 2mm | 0.97251× | 0.902× to 1.037× |
| Compiled entry | durbin | 1.03301× | 0.984× to 1.153× |
| Compiled entry | deriche | 0.98239× | 0.966× to 1.002× |
| Compiled entry | seidel-2d | 0.96954× | 0.965× to 0.989× |
| Compiled entry | gemm | 0.96563× | 0.878× to 1.034× |
