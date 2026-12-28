# Complete-call and compiled-entry PolyBench timings

The optimization set selected full SIMD output rows for the private right producer of an ordered product chain. The fixed holdout ran after PR #1001 commit `7696482fb7` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed optimization programs are 3mm. The other 29 Objects and timing workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The selected row schedule reads 432 scalar coefficients in place of 2,832. It has 3,432 extra matrix vector loads and 518 extra stack vector loads. It preserves the exact ordered multiplications and additions. Retain the full-row SIMD right producer on the complete-call parity objective. Four matched optimization-only confirmations move 3mm complete calls from 1.019× to 0.913× C (+11.54%, 95% interval +6.37% to +17.30%). They move compiled entry from 1.261× to 2.190× C (-42.42%). This is a supported regression at the separate prepared boundary. Two outlined repairs and an inline spill-forwarding repair gave up the complete-call win. The other 29 Objects and timing executables match in both forms. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-full-width-right-product-confirmations/README.md)

Compiler commit `8fe00f6064901bb076696c1bf9c51b7094954eeb`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.930× | 0.932× | -0.31% | -1.74% to +3.76% |
| Optimization | Compiled entry | 15/15 | 1.003× | 1.022× | -1.85% | -4.70% to +0.14% |
| Holdout | Complete call | 15/15 | 5.577× | 5.550× | +0.48% | -0.99% to +1.70% |
| Holdout | Compiled entry | 15/15 | 5.418× | 5.481× | -1.14% | -2.67% to +1.68% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 10/15 | seidel-2d (0.993×), deriche (0.988×), atax (0.986×), correlation (0.909×), nussinov (0.906×), 3mm (0.882×), doitgen (0.843×), gemm (0.787×), covariance (0.636×), bicg (0.564×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 9/15 | 11/15 | atax (<1.000×), mvt (<1.000×), seidel-2d (0.989×), deriche (0.980×), gemm (0.970×), correlation (0.957×), covariance (0.873×), cholesky (0.873×), nussinov (0.805×), doitgen (0.757×), bicg (0.592×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.298× | 1.340× | -3.14% | 1.212× | 1.194× | +1.52% |
| 2mm | 1.222× | 1.185× | +3.13% | 2.088× | 1.976× | +5.70% |
| durbin | 1.118× | 1.158× | -3.41% | 1.200× | 1.250× | -4.00% |
| mvt | 1.090× | 1.108× | -1.63% | 0.928× | 1.000× | -7.16% |
| cholesky | 0.970× | 1.030× | -5.83% | 0.902× | 0.873× | +3.27% |
| seidel-2d | 0.989× | 0.993× | -0.42% | 0.985× | 0.989× | -0.42% |
| deriche | 0.983× | 0.988× | -0.51% | 1.003× | 0.980× | +2.38% |
| atax | 0.960× | 0.986× | -2.66% | 1.016× | 1.000× | +1.64% |
| correlation | 0.930× | 0.909× | +2.39% | 0.914× | 0.957× | -4.48% |
| nussinov | 0.838× | 0.906× | -7.56% | 0.806× | 0.805× | +0.18% |
| 3mm | 1.053× | 0.882× | +19.47% | 1.319× | 1.905× | -30.76% |
| doitgen | 0.795× | 0.843× | -5.71% | 0.722× | 0.757× | -4.58% |
| gemm | 0.807× | 0.787× | +2.51% | 0.970× | 0.970× | +0.00% |
| covariance | 0.657× | 0.636× | +3.42% | 0.892× | 0.873× | +2.15% |
| bicg | 0.552× | 0.564× | -2.06% | 0.676× | 0.592× | +14.29% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.458× | 22.792× | -1.47% | 23.292× | 23.342× | -0.21% |
| ludcmp | 20.377× | 20.432× | -0.27% | 22.726× | 22.913× | -0.82% |
| adi | 20.156× | 20.372× | -1.06% | 20.529× | 20.340× | +0.93% |
| jacobi-2d | 15.456× | 15.592× | -0.87% | 14.278× | 14.286× | -0.06% |
| jacobi-1d | 11.791× | 12.189× | -3.27% | 10.143× | 9.953× | +1.91% |
| heat-3d | 10.012× | 9.912× | +1.00% | 9.906× | 9.973× | -0.67% |
| floyd-warshall | 8.685× | 8.690× | -0.05% | 7.646× | 7.599× | +0.63% |
| fdtd-2d | 7.420× | 7.279× | +1.93% | 7.417× | 7.533× | -1.54% |
| gemver | 3.806× | 3.727× | +2.13% | 3.341× | 3.557× | -6.07% |
| trmm | 2.015× | 1.947× | +3.50% | 1.465× | 1.535× | -4.56% |
| symm | 1.889× | 1.936× | -2.41% | 1.861× | 1.861× | +0.00% |
| gesummv | 1.905× | 1.919× | -0.73% | 2.333× | 2.370× | -1.56% |
| syr2k | 1.852× | 1.839× | +0.70% | 1.728× | 1.706× | +1.28% |
| syrk | 1.674× | 1.639× | +2.17% | 1.601× | 1.616× | -0.97% |
| trisolv | 1.690× | 1.591× | +6.22% | 1.960× | 2.062× | -4.97% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.351× | 1.288× | +4.89% |
| 3mm | 1.202× | 1.017× | +18.19% |
| atax | 0.873× | 0.778× | +12.19% |
| doitgen | 0.680× | 0.667× | +2.08% |
| gemm | 0.632× | 0.657× | -3.76% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.778×), doitgen (0.667×), gemm (0.657×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | cholesky | 1.03000× | 0.944× to 1.130× |
| Complete call | seidel-2d | 0.99347× | 0.976× to 1.006× |
| Complete call | deriche | 0.98776× | 0.969× to 1.014× |
| Complete call | atax | 0.98624× | 0.881× to 1.053× |
| Compiled entry | atax | 0.99976× | 0.967× to 1.070× |
| Compiled entry | mvt | 0.99962× | 0.892× to 1.057× |
| Compiled entry | seidel-2d | 0.98874× | 0.971× to 0.993× |
| Compiled entry | deriche | 0.97953× | 0.955× to 0.994× |
| Compiled entry | gemm | 0.96996× | 0.914× to 1.020× |
| Compiled entry | correlation | 0.95717× | 0.892× to 0.981× |


## Cholesky repeat

The two Mech slots in this 48-block repeat used the same complete-call executable and path. The combined Mech/C ratio was 1.013× with a paired 95% interval of 1.000× to 1.040×. This diagnostic was scored separately after the full timing run. [Matched observations](cholesky-repeat/observations.jsonl)
