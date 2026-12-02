# Full prepared-entry comparison

The optimization milestone and frozen holdout each include 15 programs with equal weight. Each ratio is the geometric mean of the individual Mech times divided by freshly measured strict C times. Every observation times one complete ordinary compact entry with an already prepared system heap. The caller inspects the live outputs and reclaims storage after the timer. Direct-kernel and cleanup-inclusive measurements for the two changed programs are in the parent directory.

| Partition | Previous Mech/C | Reviewed Mech/C | Speedup | Paired 95% speedup interval |
| --- | ---: | ---: | ---: | ---: |
| Optimization 15 | 2.376× | 2.428× | −2.14% | −4.03% to +2.92% |
| Holdout 15 | 6.680× | 6.650× | +0.45% | −1.42% to +2.16% |

Both comparisons are inconclusive. The compiler change was selected using only optimization data. The pre-holdout decision and schedule were published in commit `9537409d55`. The measured compiler commit is `6a7d135609`. The first product-storage results from `0863d11777` used different host feature flags for the previous and new ordinary workers. Those results remain archived. Use the reviewed candidate and matched-host campaign for current estimates.
