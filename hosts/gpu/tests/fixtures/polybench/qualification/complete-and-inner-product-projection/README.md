# Complete calls and inner numerical work

The holdout ran after the common freeze was pushed to PR #1001 in commit `5ac02bb5cf`. That commit fixed the integrated compiler, both primary timing boundaries, the available direct entries, and all holdout actor hashes and schedules. Each measured case used 24 fresh, balanced baseline/candidate/strict-C triples at its boundary.

All 15 holdout Objects matched byte-for-byte across compiler arms in both original and decoded form. All 15 complete-call Mech timing executables and all 15 prepared-entry Mech timing executables also matched across arms. Three optimization programs had measured direct numerical entries in both arms. Neither arm supplied a matched direct pair for a holdout program.

Whole measures the ordinary call with data already available, including binding, internal storage setup and cleanup. The complete C control uses its published mutable input arrays and pays for its owned results and temporaries. Both clocks exclude live-out validation. Entry measures the compact function with bound input/output descriptors and heap ready against upstream strict C with arrays ready. Direct includes only cases with qualified numerical entries on both compilers. Its C denominator is the same pinned upstream kernel.

Run `python3 verify.py` to reproduce the optimization and holdout results and verify actor identities, complete raw process logs and stratified paired intervals.

## Programs faster than C

The headline count uses complete end-to-end calls. At each boundary a win means the unrounded median Mech/C ratio is strictly below 1.0. Each program counts once. The previous compiler was timed in this same run.

| Boundary | Set | Previous wins | Current wins | Current winners (Mech/C) |
|---|---|---:|---:|---|
| Complete call | Optimization | 3/15 | 3/15 | gemm (0.863×), covariance (0.789×), doitgen (0.744×) |
| Complete call | Holdout | 0/15 | 0/15 | None |
| Compiled entry | Optimization | 2/15 | 1/15 | doitgen (0.733×) |
| Compiled entry | Holdout | 0/15 | 0/15 | None |

## Released measurements

| Partition | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Optimization 15 | Whole | 1.939× | 1.771× | +9.51% | +7.27% to +12.31% |
| Optimization 15 | Entry | 2.006× | 1.912× | +4.87% | +3.14% to +7.06% |
| Holdout 15 | Whole | 6.588× | 6.599× | -0.18% | -1.26% to +0.86% |
| Holdout 15 | Entry | 6.595× | 6.661× | -0.99% | -1.94% to +0.49% |

Both holdout intervals include zero change.

### Measured results

Each row compares fresh Mech/C ratios at a single boundary. Speedup equals previous Mech time divided by current Mech time, minus one.

### Optimization set

| Program | Whole previous/C | Whole current/C | Speedup | Entry previous/C | Entry current/C | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Geometric mean | 1.939× | 1.771× | +9.51% | 2.006× | 1.912× | +4.87% |
| gramschmidt | 5.546× | 4.070× | +36.29% | 5.500× | 4.167× | +32.00% |
| cholesky | 3.259× | 3.269× | -0.31% | 3.031× | 3.118× | -2.78% |
| deriche | 2.921× | 2.914× | +0.26% | 2.884× | 2.907× | -0.79% |
| mvt | 2.779× | 2.525× | +10.07% | 2.034× | 2.018× | +0.81% |
| seidel-2d | 2.481× | 2.445× | +1.47% | 2.477× | 2.477× | +0.00% |
| correlation | 2.547× | 2.415× | +5.49% | 3.014× | 2.770× | +8.80% |
| 3mm | 2.360× | 2.192× | +7.65% | 1.918× | 1.836× | +4.46% |
| nussinov | 1.851× | 1.824× | +1.51% | 1.782× | 1.747× | +2.00% |
| durbin | 1.520× | 1.480× | +2.72% | 1.873× | 1.778× | +5.36% |
| bicg | 1.500× | 1.477× | +1.61% | 1.410× | 1.474× | -4.32% |
| 2mm | 2.651× | 1.443× | +83.68% | 3.036× | 2.357× | +28.78% |
| atax | 1.519× | 1.431× | +6.20% | 1.875× | 1.964× | -4.54% |
| gemm | 0.799× | 0.863× | -7.38% | 0.991× | 1.005× | -1.42% |
| covariance | 0.904× | 0.789× | +14.54% | 1.266× | 1.117× | +13.31% |
| doitgen | 0.768× | 0.744× | +3.19% | 0.727× | 0.733× | -0.92% |

### Holdout set

| Program | Whole previous/C | Whole current/C | Speedup | Entry previous/C | Entry current/C | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Geometric mean | 6.588× | 6.599× | -0.18% | 6.595× | 6.661× | -0.99% |
| jacobi-2d | 29.066× | 28.934× | +0.46% | 27.049× | 26.901× | +0.55% |
| lu | 27.380× | 27.674× | -1.06% | 29.063× | 28.812× | +0.87% |
| ludcmp | 24.114× | 24.008× | +0.44% | 27.852× | 28.124× | -0.97% |
| adi | 20.276× | 20.270× | +0.03% | 20.468× | 20.519× | -0.25% |
| jacobi-1d | 12.460× | 12.929× | -3.63% | 9.672× | 9.528× | +1.51% |
| heat-3d | 10.441× | 10.421× | +0.20% | 10.324× | 10.526× | -1.92% |
| floyd-warshall | 7.577× | 7.572× | +0.06% | 8.108× | 8.094× | +0.17% |
| fdtd-2d | 7.370× | 7.463× | -1.25% | 7.390× | 7.299× | +1.24% |
| gemver | 3.730× | 3.812× | -2.16% | 3.322× | 3.378× | -1.64% |
| trmm | 3.383× | 3.367× | +0.47% | 2.773× | 2.720× | +1.96% |
| symm | 3.031× | 2.964× | +2.26% | 2.787× | 2.820× | -1.20% |
| syrk | 2.615× | 2.603× | +0.46% | 2.364× | 2.465× | -4.09% |
| syr2k | 2.522× | 2.529× | -0.25% | 2.403× | 2.388× | +0.66% |
| gesummv | 1.841× | 1.881× | -2.11% | 2.384× | 2.461× | -3.13% |
| trisolv | 1.454× | 1.403× | +3.69% | 2.082× | 2.266× | -8.13% |

### Direct numerical entries

| Set | Program | Previous direct/C | Current direct/C | Speedup |
| --- | --- | ---: | ---: | ---: |
| optimization | 3mm | 1.336× | 1.328× | +0.61% |
| optimization | doitgen | 0.651× | 0.657× | -1.02% |
| optimization | gemm | 0.635× | 0.640× | -0.73% |
