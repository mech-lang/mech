# Complete-call and compiled-entry PolyBench timings

The optimization set selected direct packet binding in the separately emitted shared matrix-vector entry. The fixed holdout ran after PR #1001 commit `855e24f17e` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. The changed optimization programs are mvt. The other 29 Objects and timing workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The MVT entry uses a 128-byte frame in place of 560 bytes. Each successful call removes 23 stack integer stores and nine stack integer loads, with equal numerical work and output ownership. BiCG retains the same executables. All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../component-shared-matrix-vector-entry/README.md)

Compiler commit `ebef6f546fc553a4675a81f4ec802306227d1a41`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.935× | 0.940× | -0.58% | -2.56% to +2.31% |
| Optimization | Compiled entry | 15/15 | 0.987× | 0.992× | -0.53% | -2.06% to +1.92% |
| Holdout | Complete call | 15/15 | 5.578× | 5.618× | -0.71% | -1.87% to +0.83% |
| Holdout | Compiled entry | 15/15 | 5.477× | 5.456× | +0.37% | -1.50% to +1.92% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 9/15 | 10/15 | seidel-2d (0.993×), deriche (0.991×), cholesky (0.986×), correlation (0.930×), doitgen (0.901×), nussinov (0.885×), atax (0.857×), gemm (0.829×), covariance (0.649×), bicg (0.596×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 10/15 | 10/15 | deriche (0.996×), seidel-2d (0.988×), gemm (0.930×), correlation (0.914×), cholesky (0.908×), covariance (0.902×), nussinov (0.861×), mvt (0.816×), doitgen (0.764×), bicg (0.657×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| 2mm | 1.173× | 1.300× | -9.77% | 1.918× | 1.918× | +0.01% |
| gramschmidt | 1.309× | 1.274× | +2.79% | 1.123× | 1.181× | -4.95% |
| durbin | 1.103× | 1.091× | +1.14% | 1.193× | 1.225× | -2.59% |
| mvt | 1.167× | 1.074× | +8.65% | 0.785× | 0.816× | -3.80% |
| 3mm | 1.037× | 1.037× | -0.03% | 1.242× | 1.233× | +0.70% |
| seidel-2d | 0.986× | 0.993× | -0.72% | 0.986× | 0.988× | -0.24% |
| deriche | 0.999× | 0.991× | +0.80% | 0.998× | 0.996× | +0.15% |
| cholesky | 1.037× | 0.986× | +5.14% | 0.882× | 0.908× | -2.80% |
| correlation | 0.908× | 0.930× | -2.34% | 0.914× | 0.914× | -0.01% |
| doitgen | 0.802× | 0.901× | -10.96% | 0.750× | 0.764× | -1.83% |
| nussinov | 0.895× | 0.885× | +1.18% | 0.911× | 0.861× | +5.78% |
| atax | 0.834× | 0.857× | -2.73% | 1.102× | 1.068× | +3.20% |
| gemm | 0.805× | 0.829× | -2.92% | 0.940× | 0.930× | +1.08% |
| covariance | 0.696× | 0.649× | +7.23% | 0.884× | 0.902× | -2.07% |
| bicg | 0.572× | 0.596× | -4.03% | 0.657× | 0.657× | +0.00% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.413× | 23.540× | -0.54% | 24.150× | 24.634× | -1.96% |
| ludcmp | 20.193× | 20.329× | -0.67% | 22.768× | 22.777× | -0.04% |
| adi | 20.112× | 20.240× | -0.63% | 20.525× | 20.263× | +1.29% |
| jacobi-2d | 15.602× | 15.630× | -0.18% | 14.280× | 14.204× | +0.53% |
| jacobi-1d | 10.551× | 10.917× | -3.35% | 9.956× | 9.912× | +0.44% |
| heat-3d | 9.877× | 9.988× | -1.11% | 9.956× | 10.150× | -1.91% |
| floyd-warshall | 8.772× | 8.686× | +1.00% | 7.689× | 7.527× | +2.15% |
| fdtd-2d | 7.295× | 7.388× | -1.25% | 7.400× | 7.349× | +0.70% |
| gemver | 4.152× | 4.027× | +3.10% | 3.631× | 3.488× | +4.10% |
| gesummv | 1.986× | 2.083× | -4.64% | 2.240× | 2.222× | +0.82% |
| trmm | 2.039× | 2.054× | -0.76% | 1.550× | 1.576× | -1.68% |
| symm | 1.871× | 1.941× | -3.63% | 1.733× | 1.728× | +0.32% |
| syr2k | 1.806× | 1.874× | -3.63% | 1.722× | 1.751× | -1.62% |
| trisolv | 1.734× | 1.720× | +0.82% | 2.208× | 2.125× | +3.93% |
| syrk | 1.617× | 1.535× | +5.34% | 1.583× | 1.602× | -1.23% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.309× | 1.202× | +8.89% |
| 3mm | 1.140× | 1.140× | +0.00% |
| atax | 0.880× | 0.862× | +2.07% |
| doitgen | 0.667× | 0.660× | +1.04% |
| gemm | 0.604× | 0.628× | -3.86% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.862×), doitgen (0.660×), gemm (0.628×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | 3mm | 1.03749× | 0.982× to 1.099× |
| Complete call | seidel-2d | 0.99307× | 0.990× to 1.016× |
| Complete call | deriche | 0.99067× | 0.982× to 1.001× |
| Complete call | cholesky | 0.98646× | 0.943× to 1.074× |
| Compiled entry | deriche | 0.99634× | 0.963× to 1.016× |
| Compiled entry | seidel-2d | 0.98814× | 0.976× to 1.011× |
