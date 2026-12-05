# Complete-call parity recheck

The published compiler measured **14/15** programs below C in the optimization set. The 95% interval was entirely below C for **13/15**. The complete-call geometric mean was **0.848× C**.

Each of four prespecified repeats used 24 balanced triples per program. Both Mech labels ran the same executable from the published report at `998c21bf80`. Each triple also ran the strict C complete-call control. The measured calls include binding, allocation, computation and cleanup under the existing complete-call definitions.

Each repeat pools both Mech labels in its median. The table takes the geometric mean of the four Mech/C ratios and resamples paired blocks within their six-block epochs for the 95% interval.

| Program | Complete call / C | 95% interval |
|---|---:|---:|
| gramschmidt | 1.050× | 1.028× to 1.063× |
| mvt | 1.000× | 0.964× to 1.046× |
| deriche | 0.988× | 0.984× to 0.995× |
| seidel-2d | 0.988× | 0.983× to 0.992× |
| cholesky | 0.967× | 0.948× to 0.987× |
| nussinov | 0.933× | 0.899× to 0.951× |
| durbin | 0.924× | 0.912× to 0.963× |
| 2mm | 0.886× | 0.858× to 0.912× |
| 3mm | 0.883× | 0.854× to 0.907× |
| correlation | 0.879× | 0.864× to 0.903× |
| gemm | 0.811× | 0.795× to 0.826× |
| doitgen | 0.808× | 0.774× to 0.845× |
| atax | 0.675× | 0.649× to 0.701× |
| covariance | 0.625× | 0.609× to 0.650× |
| bicg | 0.523× | 0.508× to 0.551× |

Run `python3 verify.py` in this directory to check the archived actor fingerprints, process outputs and ratios against the linked report.

[Published complete-call and holdout report](../complete-and-inner-shadow-seed-prefetch/README.md)
