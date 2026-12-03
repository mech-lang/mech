# Complete-call and compiled-entry PolyBench timings

The compiler reuses a generator's private state-seed bank when it has a single consumer. The independent holdout ran after PR #1001 commit `3b1abe0caf` fixed the final compiler, all holdout actors, and every sampling schedule.

The complete-call clock starts with source data available and includes argument binding, output and temporary preparation, numerical work, and cleanup. It excludes validation on both sides. The prepared Mech clock includes one compiled compact function with descriptors and heap already bound. Its strict C control runs the original numerical kernel with arrays ready. Direct measures an explicitly emitted numerical entry only where both compiler arms support it.

Deriche was the only optimization program whose end-to-end executable changed. All 15 measured programs contribute to the official geometric mean.

All 15 holdout programs produced byte-identical Objects in both source forms. Their end-to-end and compiled-entry executables were also identical across compiler arms. The measured holdout differences reflect timing variation.

Each measured program used 24 fresh, balanced triples at each boundary. Aggregate ratios are equal-weight geometric means. Run `python3 verify.py` to recompute all ratios and paired intervals from raw output and verify the actor fingerprints.

Compiler commit `b6c9249f2132a906209daa40d804e7046355cea7`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.385× | 1.354× | +2.26% | -0.60% to +4.50% |
| Optimization | Compiled entry | 15/15 | 1.448× | 1.447× | +0.07% | -2.17% to +2.32% |
| Holdout | Complete call | 15/15 | 5.425× | 5.400× | +0.47% | -0.81% to +1.91% |
| Holdout | Compiled entry | 15/15 | 5.380× | 5.442× | -1.14% | -2.17% to +1.06% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 4/15 | 4/15 | nussinov (0.894×), gemm (0.814×), doitgen (0.810×), covariance (0.767×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 3/15 | 3/15 | gemm (0.927×), nussinov (0.880×), doitgen (0.764×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 4.083× | 4.101× | -0.43% | 4.084× | 4.078× | +0.15% |
| mvt | 2.437× | 2.364× | +3.10% | 1.590× | 1.447× | +9.90% |
| deriche | 2.241× | 2.112× | +6.06% | 2.245× | 2.138× | +4.99% |
| 3mm | 2.067× | 1.652× | +25.11% | 1.808× | 1.809× | -0.01% |
| cholesky | 1.522× | 1.565× | -2.78% | 1.437× | 1.459× | -1.52% |
| durbin | 1.493× | 1.451× | +2.94% | 1.633× | 1.584× | +3.11% |
| correlation | 1.384× | 1.337× | +3.51% | 1.459× | 1.497× | -2.55% |
| atax | 1.409× | 1.326× | +6.33% | 1.806× | 1.771× | +1.97% |
| 2mm | 1.228× | 1.255× | -2.10% | 2.207× | 2.317× | -4.74% |
| bicg | 1.229× | 1.181× | +4.06% | 1.203× | 1.217× | -1.20% |
| seidel-2d | 1.032× | 1.033× | -0.12% | 1.030× | 1.027× | +0.31% |
| nussinov | 0.870× | 0.894× | -2.70% | 0.885× | 0.880× | +0.52% |
| gemm | 0.809× | 0.814× | -0.62% | 0.912× | 0.927× | -1.59% |
| doitgen | 0.767× | 0.810× | -5.29% | 0.715× | 0.764× | -6.35% |
| covariance | 0.767× | 0.767× | +0.00% | 1.005× | 1.014× | -0.93% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| lu | 23.087× | 22.863× | +0.98% | 23.997× | 23.899× | +0.41% |
| ludcmp | 20.295× | 20.312× | -0.09% | 23.635× | 23.376× | +1.11% |
| adi | 20.118× | 20.051× | +0.33% | 20.530× | 20.649× | -0.58% |
| jacobi-2d | 15.694× | 15.683× | +0.07% | 14.619× | 14.470× | +1.03% |
| jacobi-1d | 11.692× | 11.692× | +0.00% | 10.492× | 10.742× | -2.33% |
| heat-3d | 10.049× | 9.991× | +0.59% | 9.951× | 9.959× | -0.08% |
| floyd-warshall | 8.690× | 8.711× | -0.24% | 7.636× | 7.501× | +1.81% |
| fdtd-2d | 7.574× | 7.345× | +3.13% | 7.163× | 7.237× | -1.03% |
| gemver | 3.611× | 3.456× | +4.51% | 3.414× | 3.449× | -1.00% |
| symm | 1.941× | 2.065× | -6.04% | 1.780× | 1.838× | -3.14% |
| gesummv | 1.841× | 1.895× | -2.80% | 2.133× | 2.364× | -9.76% |
| syr2k | 1.802× | 1.830× | -1.55% | 1.747× | 1.706× | +2.41% |
| trmm | 1.553× | 1.545× | +0.48% | 1.509× | 1.626× | -7.17% |
| syrk | 1.541× | 1.537× | +0.24% | 1.363× | 1.336× | +2.05% |
| trisolv | 1.630× | 1.507× | +8.20% | 2.020× | 2.019× | +0.02% |

Ordinary complete Mech and strict C calls including required setup, kernel and reclamation, pausing for output inspection.

Prepared compact entry versus the original strict C kernel, with binding, outer preparation, inspections and release excluded.

## Direct-output measurements

Only measured mech_compact_f64_into_v1 leaf versus strict C kernel; caller inputs/visible destination ready. No extrapolation.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 2mm | 1.570× | 1.620× | -3.11% |
| 3mm | 1.307× | 1.274× | +2.54% |
| gemm | 0.657× | 0.652× | +0.74% |
| doitgen | 0.664× | 0.651× | +2.07% |

### Direct entries below C

| Set | Coverage | Previous wins | Current wins | Current winners (Mech/C) |
| --- | ---: | ---: | ---: | --- |
| Optimization | 4/15 | 2/4 | 2/4 | gemm (0.652×), doitgen (0.651×) |
| Holdout | 0/15 | — | — | No direct measurement |
