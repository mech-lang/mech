# Complete-call and compiled-entry PolyBench timings

The optimization set selected rolling row pairs and combined coefficient loads for private ordered product chains. The fixed holdout ran after PR #1001 commit `e80601c880` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Only 2mm has a different Object and different timing workers. The other 29 Objects and timing workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Two row-major intermediate rows feed the final dot products immediately. The measured 2mm call writes 288 distinct bytes of numerical stack scratch in place of 1,280, with no vector spills. An explicitly placed loaded broadcast serves all its consumers. The call uses 640 combined loads in place of separate loads and duplications. It keeps the original zero seed, multiply and addition order, epilogues and source checks. Retain the rolling row pairs and combined coefficient loads on the complete-call objective. Repeat the complete-call timing across the full optimization set. Four matched confirmations move 2mm from 1.241× to 1.123× C on complete calls (+10.53%, 95% interval +3.20% to +17.56%). Compiled entry moves from 1.959× to 1.930× C (+1.48%, 95% interval -2.02% to +6.05%). Direct comparisons with the first rolling kernel preserve its compiled-entry advantage in the trial evidence. The other 29 Objects and both timing workers match in both forms. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../fused-product-row-schedule-trials/README.md)

Compiler commit `d4bbe89ede84837beea4cac87e8afb85b6226077`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.919× | 0.940× | -2.25% | -3.94% to -0.10% |
| Optimization | Compiled entry | 15/15 | 1.044× | 1.004× | +4.04% | +1.61% to +5.51% |
| Holdout | Complete call | 15/15 | 5.510× | 5.496× | +0.25% | -1.09% to +1.87% |
| Holdout | Compiled entry | 15/15 | 5.485× | 5.503× | -0.32% | -1.40% to +1.37% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 11/15 | 10/15 | seidel-2d (0.991×), deriche (0.976×), atax (0.949×), correlation (0.921×), 3mm (0.885×), nussinov (0.877×), gemm (0.875×), doitgen (0.862×), covariance (0.658×), bicg (0.579×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 10/15 | 10/15 | seidel-2d (0.989×), deriche (0.982×), gemm (0.960×), correlation (0.922×), covariance (0.910×), cholesky (0.906×), mvt (0.812×), nussinov (0.796×), doitgen (0.769×), bicg (0.617×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.280× | 1.292× | -0.93% | 1.192× | 1.186× | +0.50% |
| mvt | 1.074× | 1.186× | -9.41% | 0.813× | 0.812× | +0.09% |
| durbin | 1.118× | 1.170× | -4.48% | 1.230× | 1.262× | -2.56% |
| 2mm | 1.261× | 1.135× | +11.10% | 2.038× | 1.976× | +3.13% |
| cholesky | 0.976× | 1.027× | -4.93% | 0.906× | 0.906× | +0.01% |
| seidel-2d | 0.992× | 0.991× | +0.14% | 0.986× | 0.989× | -0.38% |
| deriche | 0.976× | 0.976× | -0.08% | 0.976× | 0.982× | -0.59% |
| atax | 0.898× | 0.949× | -5.35% | 1.068× | 1.033× | +3.31% |
| correlation | 0.921× | 0.921× | +0.03% | 0.922× | 0.922× | +0.00% |
| 3mm | 0.940× | 0.885× | +6.14% | 2.573× | 1.590× | +61.83% |
| nussinov | 0.842× | 0.877× | -3.94% | 0.815× | 0.796× | +2.37% |
| gemm | 0.850× | 0.875× | -2.85% | 0.990× | 0.960× | +3.16% |
| doitgen | 0.759× | 0.862× | -11.88% | 0.727× | 0.769× | -5.48% |
| covariance | 0.636× | 0.658× | -3.30% | 0.881× | 0.910× | -3.15% |
| bicg | 0.568× | 0.579× | -1.88% | 0.691× | 0.617× | +11.94% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.075× | 22.957× | +0.51% | 23.936× | 23.775× | +0.68% |
| ludcmp | 20.304× | 20.478× | -0.85% | 22.959× | 23.235× | -1.19% |
| adi | 20.318× | 20.231× | +0.43% | 20.345× | 20.577× | -1.13% |
| jacobi-2d | 15.568× | 15.653× | -0.54% | 14.257× | 14.303× | -0.32% |
| jacobi-1d | 10.644× | 10.369× | +2.65% | 10.391× | 10.442× | -0.49% |
| heat-3d | 10.034× | 9.924× | +1.12% | 10.040× | 9.964× | +0.76% |
| floyd-warshall | 8.733× | 8.738× | -0.06% | 7.790× | 7.670× | +1.56% |
| fdtd-2d | 7.312× | 7.286× | +0.37% | 7.193× | 7.232× | -0.54% |
| gemver | 3.754× | 3.801× | -1.23% | 3.237× | 3.140× | +3.07% |
| trmm | 2.008× | 2.023× | -0.76% | 1.599× | 1.658× | -3.56% |
| gesummv | 1.988× | 1.974× | +0.71% | 2.543× | 2.376× | +7.03% |
| symm | 1.927× | 1.915× | +0.63% | 1.824× | 1.784× | +2.23% |
| syr2k | 1.794× | 1.794× | +0.00% | 1.714× | 1.736× | -1.28% |
| trisolv | 1.567× | 1.595× | -1.73% | 2.000× | 2.255× | -11.30% |
| syrk | 1.597× | 1.557× | +2.59% | 1.596× | 1.585× | +0.72% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.329× | 1.268× | +4.82% |
| 3mm | 1.033× | 1.000× | +3.29% |
| atax | 0.887× | 0.919× | -3.45% |
| doitgen | 0.664× | 0.671× | -0.98% |
| gemm | 0.651× | 0.631× | +3.10% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 4/5 | 3mm (1.000×), atax (0.919×), doitgen (0.671×), gemm (0.631×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | cholesky | 1.02692× | 0.984× to 1.095× |
| Complete call | seidel-2d | 0.99071× | 0.970× to 0.996× |
| Complete call | deriche | 0.97650× | 0.963× to 0.990× |
| Compiled entry | atax | 1.03348× | 0.967× to 1.134× |
| Compiled entry | seidel-2d | 0.98933× | 0.987× to 1.002× |
| Compiled entry | deriche | 0.98182× | 0.967× to 1.002× |
| Compiled entry | gemm | 0.95956× | 0.929× to 1.025× |
