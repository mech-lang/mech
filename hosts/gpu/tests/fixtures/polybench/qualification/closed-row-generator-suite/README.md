# Closed row-wise generator updates

This comparison uses a freshly measured Gram–Schmidt compiler baseline and the compiler that admits closed contiguous row generators. All 30 programs agree across both compilers and source/decoded forms. Only Deriche changed in the optimization set. The decision and actor identities were frozen before holdout measurement.

The timing covers one call to `mech_compact_closed_v2` with bound inputs, output descriptors and a system heap already available. Allocation, output construction and calculation within the entry are charged. Input restoration, cache preparation, output validation and final cleanup fall outside this interval. Each C denominator runs its pinned MINI executable with argument `1`. The worker restores the already allocated arrays from snapshots and flushes the cache before starting the timer. It then times the upstream strict C kernel call and stops the timer before output inspection. Kernel-internal scratch is charged. Each C and Mech process warms its kernel before the measured call. The ordinary complete-call comparison for Deriche has a separate boundary.

| Scope | Previous Mech / C | New Mech / C | Speedup | 95% speedup interval |
| --- | ---: | ---: | ---: | ---: |
| Deriche, screen | 5.762× | 2.892× | +99.25% | +96.67% to +101.24% |
| Deriche, confirmation | 5.776× | 2.881× | +100.46% | +98.27% to +101.89% |
| Optimization 15 | 2.107× | 2.024× | +4.12% | +2.53% to +5.88% |
| Holdout 15 | 6.633× | 6.673× | -0.59% | -1.78% to +0.72% |

The suite aggregate is the equal-weight geometric mean of its 15 Mech/C ratios. Speedup is previous Mech time divided by new Mech time, minus one. Each program in each stage has 24 balanced triples, and the paired 95% interval resamples whole triples within balanced six-block epochs. Run `python3 verify-study.py` in this directory to check the qualifications, preholdout freeze, all raw observations and every reported estimate.

## Optimization set, ordered by candidate Mech/C

| Program | Previous Mech / C | New Mech / C | Speedup |
| --- | ---: | ---: | ---: |
| gramschmidt | 5.590× | 5.578× | +0.21% |
| correlation | 3.014× | 3.084× | -2.27% |
| cholesky | 2.985× | 2.951× | +1.14% |
| 2mm | 2.954× | 2.943× | +0.39% |
| deriche | 5.810× | 2.914× | +99.35% |
| seidel-2d | 2.471× | 2.470× | +0.05% |
| mvt | 2.078× | 1.953× | +6.41% |
| 3mm | 1.858× | 1.953× | -4.85% |
| atax | 1.838× | 1.951× | -5.77% |
| nussinov | 1.839× | 1.860× | -1.15% |
| durbin | 1.788× | 1.788× | +0.00% |
| bicg | 1.507× | 1.547× | -2.61% |
| covariance | 1.253× | 1.253× | +0.00% |
| gemm | 1.029× | 1.005× | +2.40% |
| doitgen | 0.742× | 0.755× | -1.72% |
