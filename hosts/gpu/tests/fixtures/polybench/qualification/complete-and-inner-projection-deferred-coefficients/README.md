# Complete-call and compiled-entry PolyBench timings

The optimization set selected the fixed-column norm fold, selected column copy, and shared residual validation. The fixed holdout ran after PR #1001 commit `687f16ccd1` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. Both Mech arms are linked against the same compact runtime. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Optimization programs with changed whole-call binaries were gramschmidt. All 15 measured programs contribute to the official geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `3bc4f07994c755c130bfd1667603bd5ea35c93c5`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.121× | 1.094× | +2.44% | -0.98% to +4.08% |
| Optimization | Compiled entry | 15/15 | 1.164× | 1.169× | -0.40% | -2.27% to +1.47% |
| Holdout | Complete call | 15/15 | 5.537× | 5.529× | +0.15% | -1.27% to +1.68% |
| Holdout | Compiled entry | 15/15 | 5.471× | 5.445× | +0.49% | -0.95% to +2.06% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 9/15 | 9/15 | deriche (0.996×), seidel-2d (0.992×), correlation (0.988×), cholesky (0.970×), atax (0.927×), nussinov (0.830×), gemm (0.804×), doitgen (0.795×), covariance (0.755×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 6/15 | 7/15 | seidel-2d (0.989×), correlation (0.986×), deriche (0.977×), gemm (0.960×), cholesky (0.939×), nussinov (0.927×), doitgen (0.712×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 2.628× | 2.157× | +21.84% | 2.397× | 2.156× | +11.16% |
| mvt | 1.815× | 1.852× | -2.02% | 1.322× | 1.354× | -2.40% |
| 3mm | 2.060× | 1.667× | +23.58% | 1.758× | 1.875× | -6.22% |
| 2mm | 1.237× | 1.245× | -0.67% | 2.420× | 2.407× | +0.55% |
| durbin | 1.163× | 1.163× | +0.00% | 1.226× | 1.306× | -6.14% |
| bicg | 1.203× | 1.143× | +5.17% | 1.057× | 1.028× | +2.77% |
| deriche | 0.993× | 0.996× | -0.29% | 1.000× | 0.977× | +2.31% |
| seidel-2d | 0.993× | 0.992× | +0.10% | 0.992× | 0.989× | +0.34% |
| correlation | 0.963× | 0.988× | -2.52% | 0.967× | 0.986× | -1.93% |
| cholesky | 0.997× | 0.970× | +2.77% | 0.929× | 0.939× | -1.04% |
| atax | 0.805× | 0.927× | -13.20% | 1.033× | 1.033× | +0.00% |
| nussinov | 0.823× | 0.830× | -0.85% | 0.865× | 0.927× | -6.61% |
| gemm | 0.828× | 0.804× | +3.01% | 0.940× | 0.960× | -2.06% |
| doitgen | 0.789× | 0.795× | -0.76% | 0.738× | 0.712× | +3.73% |
| covariance | 0.799× | 0.755× | +5.90% | 1.014× | 1.005× | +0.92% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 22.174× | 22.177× | -0.02% | 24.193× | 23.963× | +0.96% |
| ludcmp | 20.439× | 20.535× | -0.47% | 22.562× | 22.392× | +0.76% |
| adi | 20.165× | 20.347× | -0.89% | 20.648× | 20.359× | +1.42% |
| jacobi-2d | 15.517× | 15.455× | +0.40% | 14.337× | 14.702× | -2.48% |
| jacobi-1d | 11.791× | 11.541× | +2.17% | 9.953× | 10.048× | -0.94% |
| heat-3d | 9.984× | 10.012× | -0.29% | 10.096× | 9.948× | +1.49% |
| floyd-warshall | 8.732× | 8.657× | +0.87% | 7.659× | 7.670× | -0.15% |
| fdtd-2d | 7.213× | 7.181× | +0.45% | 7.450× | 7.444× | +0.08% |
| gemver | 3.845× | 3.631× | +5.91% | 3.290× | 3.356× | -1.98% |
| gesummv | 1.888× | 2.027× | -6.84% | 2.365× | 2.153× | +9.81% |
| symm | 1.952× | 1.970× | -0.92% | 1.780× | 1.850× | -3.74% |
| trmm | 2.046× | 1.946× | +5.12% | 1.523× | 1.516× | +0.43% |
| syr2k | 1.797× | 1.825× | -1.56% | 1.732× | 1.732× | +0.00% |
| trisolv | 1.623× | 1.666× | -2.61% | 2.199× | 2.154× | +2.08% |
| syrk | 1.585× | 1.562× | +1.49% | 1.583× | 1.579× | +0.25% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.462× | 1.525× | -4.07% |
| 3mm | 1.407× | 1.345× | +4.59% |
| atax | 0.857× | 0.893× | -4.03% |
| doitgen | 0.639× | 0.667× | -4.15% |
| gemm | 0.627× | 0.657× | -4.55% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.893×), doitgen (0.667×), gemm (0.657×) |
| Holdout | 0/15 | — | — | No direct measurement |
