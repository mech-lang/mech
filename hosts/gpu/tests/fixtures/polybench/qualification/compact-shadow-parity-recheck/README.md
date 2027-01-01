# Complete-call parity recheck

The published compiler measured **14/15** programs below C in the optimization set. The 95% interval was entirely below C for **13/15**. The complete-call geometric mean was **0.848× C**.

Each of four prespecified repeats used 24 balanced triples per program. Both Mech labels ran the same executable from the published report at `5f24b46484`. Each triple also ran the strict C complete-call control. The measured calls include binding, allocation, computation and cleanup under the existing complete-call definitions.

Each repeat pools both Mech labels in its median. The table takes the geometric mean of the four Mech/C ratios and resamples paired blocks within their six-block epochs for the 95% interval.

| Program | Complete call / C | 95% interval |
|---|---:|---:|
| gramschmidt | 1.067× | 1.045× to 1.088× |
| deriche | 0.993× | 0.985× to 0.999× |
| seidel-2d | 0.991× | 0.986× to 0.993× |
| cholesky | 0.973× | 0.953× to 0.994× |
| mvt | 0.967× | 0.917× to 1.012× |
| durbin | 0.951× | 0.932× to 0.980× |
| nussinov | 0.921× | 0.858× to 0.935× |
| 2mm | 0.905× | 0.876× to 0.935× |
| 3mm | 0.888× | 0.863× to 0.918× |
| correlation | 0.877× | 0.863× to 0.897× |
| gemm | 0.796× | 0.783× to 0.812× |
| doitgen | 0.758× | 0.733× to 0.795× |
| atax | 0.686× | 0.664× to 0.707× |
| covariance | 0.651× | 0.632× to 0.670× |
| bicg | 0.518× | 0.499× to 0.548× |

Run `python3 verify.py` in this directory to check the archived actor fingerprints, process outputs and ratios against the linked report.

[Published complete-call and holdout report](../complete-and-inner-compact-shadow-entry/README.md)
