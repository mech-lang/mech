# Current optimization boundary diagnostics

## Cholesky confirmation

Both Mech labels use the same exact compiled and linked workers from the published call. Each of the four repeats compares 24 matched triples against fresh strict C. These are diagnostic results for one program.

| Boundary | Mech label A / C | Mech label B / C |
|---|---:|---:|
| Complete call | 0.918× | 0.934× |
| Compiled entry | 0.832× | 0.852× |

All eight complete-call point estimates are below parity. Both confidence intervals for the difference between labels include zero. The fresh full-suite report gives the official set count.

## MVT complete-call work

Each of 72 blocks runs the exact published worker, an unmarked relink, a relink with phase timers, and a fresh strict C call. The phase figures divide the median diagnostic measurement by the C complete-call median. The marked worker includes the timestamp cost.

| Measured span | Ratio to C complete call |
|---|---:|
| Published complete call | 1.121× |
| Unmarked relink | 1.152× |
| Marked relink | 1.333× |
| Argument binding | 0.121× |
| Heap setup | 0.031× |
| Release both results | 0.031× |
| Heap teardown | 0.031× |

Phase medians are calculated separately and are unsuitable for reconstructing the complete-call median. The relink comparison quantifies the perturbation from the added timers.

Run `python3 verify.py` to check the stored actor fingerprints, schedules, and median ratios.
