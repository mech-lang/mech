# Complete-call and compiled-entry PolyBench timings

The optimization set selected reuse of the checked projection column during normalization. The fixed holdout ran after PR #1001 commit `aed05b1963` fixed the final compiler, all holdout actors, and every sampling schedule. Earlier rounds exposed the same holdout.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The two builds share the host wrappers and measurement tools. Only gramschmidt has a different Object and different timing workers. The other 29 Objects and timing workers are byte-identical in both artifact forms. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

The ordered square fold supplies the same input cells directly to normalization. The scoped proof removes 600 scalar bank loads and replaces the 930 vector validation instructions with 30 zero-norm comparisons. Each division, ordered reduction and source replay is preserved. Retain the proved reuse of the column consumed by the ordered norm and normalization. Complete calls move from 1.261× to 1.206× C (+4.63%, 95% interval +0.90% to +7.21%). Compiled entry moves from 1.140× to 1.113× C (+2.40%, 95% interval +0.12% to +4.48%). All fifteen programs contribute to each primary geometric mean.

Across the 15 holdout programs, 15 original Objects and 15 decoded Objects were byte-identical across compiler arms. The complete-call executables matched for 15 programs and prepared executables for 15.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.


[Component measurements](../projection-load-and-normalization-trials/README.md)

Compiler commit `3e0d46c4f18c462fa83da639ed28cd26d6c1d992`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 0.937× | 0.939× | -0.25% | -2.53% to +2.86% |
| Optimization | Compiled entry | 15/15 | 1.036× | 1.042× | -0.51% | -3.36% to +1.64% |
| Holdout | Complete call | 15/15 | 5.516× | 5.506× | +0.17% | -0.74% to +1.75% |
| Holdout | Compiled entry | 15/15 | 5.392× | 5.478× | -1.57% | -2.82% to +0.41% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 10/15 | 10/15 | seidel-2d (0.993×), deriche (0.985×), 3mm (0.950×), atax (0.947×), nussinov (0.893×), correlation (0.887×), gemm (0.827×), doitgen (0.759×), bicg (0.662×), covariance (0.651×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 10/15 | 10/15 | seidel-2d (0.987×), deriche (0.977×), correlation (0.960×), gemm (0.916×), nussinov (0.909×), mvt (0.899×), covariance (0.889×), cholesky (0.879×), doitgen (0.737×), bicg (0.619×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 1.329× | 1.293× | +2.78% | 1.167× | 1.113× | +4.81% |
| mvt | 1.052× | 1.193× | -11.82% | 0.881× | 0.899× | -1.95% |
| 2mm | 1.217× | 1.189× | +2.40% | 1.866× | 2.000× | -6.72% |
| durbin | 1.148× | 1.108× | +3.60% | 1.267× | 1.250× | +1.34% |
| cholesky | 1.017× | 1.014× | +0.34% | 0.914× | 0.879× | +4.00% |
| seidel-2d | 0.992× | 0.993× | -0.14% | 0.986× | 0.987× | -0.16% |
| deriche | 0.995× | 0.985× | +1.01% | 0.999× | 0.977× | +2.31% |
| 3mm | 0.907× | 0.950× | -4.58% | 2.513× | 2.478× | +1.41% |
| atax | 0.947× | 0.947× | +0.00% | 1.051× | 1.084× | -3.08% |
| nussinov | 0.901× | 0.893× | +0.87% | 0.881× | 0.909× | -3.15% |
| correlation | 0.933× | 0.887× | +5.17% | 0.965× | 0.960× | +0.51% |
| gemm | 0.808× | 0.827× | -2.39% | 1.000× | 0.916× | +9.14% |
| doitgen | 0.801× | 0.759× | +5.56% | 0.691× | 0.737× | -6.26% |
| bicg | 0.625× | 0.662× | -5.62% | 0.579× | 0.619× | -6.38% |
| covariance | 0.654× | 0.651× | +0.50% | 0.870× | 0.889× | -2.10% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.185× | 23.009× | +0.76% | 23.469× | 23.555× | -0.36% |
| adi | 20.388× | 20.305× | +0.41% | 20.402× | 20.458× | -0.27% |
| ludcmp | 20.062× | 20.184× | -0.60% | 23.195× | 22.986× | +0.91% |
| jacobi-2d | 15.622× | 15.676× | -0.35% | 14.431× | 14.356× | +0.52% |
| jacobi-1d | 11.541× | 11.492× | +0.43% | 9.356× | 9.719× | -3.73% |
| heat-3d | 9.870× | 9.896× | -0.27% | 9.995× | 10.052× | -0.56% |
| floyd-warshall | 8.739× | 8.689× | +0.57% | 7.627× | 7.630× | -0.04% |
| fdtd-2d | 7.286× | 7.205× | +1.12% | 7.317× | 7.323× | -0.08% |
| gemver | 3.630× | 3.731× | -2.71% | 3.277× | 3.222× | +1.72% |
| trmm | 2.032× | 2.071× | -1.89% | 1.490× | 1.693× | -11.96% |
| symm | 1.879× | 1.982× | -5.19% | 1.872× | 1.779× | +5.23% |
| gesummv | 2.081× | 1.867× | +11.43% | 2.255× | 2.372× | -4.94% |
| syr2k | 1.775× | 1.779× | -0.17% | 1.760× | 1.779× | -1.08% |
| trisolv | 1.573× | 1.559× | +0.86% | 1.979× | 2.153× | -8.07% |
| syrk | 1.538× | 1.554× | -1.04% | 1.576× | 1.568× | +0.50% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.150× | 1.092× | +5.28% |
| 3mm | 1.025× | 1.049× | -2.34% |
| atax | 0.897× | 0.828× | +8.35% |
| doitgen | 0.651× | 0.651× | +0.00% |
| gemm | 0.613× | 0.632× | -3.12% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 5/15 | 3/5 | 3/5 | atax (0.828×), doitgen (0.651×), gemm (0.632×) |
| Holdout | 0/15 | — | — | No direct measurement |

## Optimization ratios near parity

For ratios within 5% of parity, the intervals below resample matched blocks in each six-block epoch 20,000 times. The official win count uses the unrounded point estimate.

| Boundary | Program | Mech/C | 95% interval |
| --- | --- | ---: | ---: |
| Complete call | cholesky | 1.01387× | 0.983× to 1.032× |
| Complete call | seidel-2d | 0.99348× | 0.988× to 1.010× |
| Complete call | deriche | 0.98502× | 0.971× to 1.005× |
| Complete call | 3mm | 0.95036× | 0.876× to 1.013× |
| Compiled entry | seidel-2d | 0.98734× | 0.981× to 0.992× |
| Compiled entry | deriche | 0.97673× | 0.958× to 0.992× |
| Compiled entry | correlation | 0.96004× | 0.927× to 1.020× |
