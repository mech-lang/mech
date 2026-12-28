# Complete-call parity recheck

The published compiler measured **14/15** programs below C in the optimization set. The 95% interval was entirely below C for **13/15**. The complete-call geometric mean was **0.851× C**.

Each of four prespecified repeats used 24 balanced triples per program. Both Mech labels ran the same executable from the published report at `dcffa5a88c`. Each triple also ran the strict C complete-call control. The measured calls include binding, allocation, computation and cleanup under the existing complete-call definitions.

Each repeat pools both Mech labels in its median. The table takes the geometric mean of the four Mech/C ratios and resamples paired blocks within their six-block epochs for the 95% interval.

| Program | Complete call / C | 95% interval |
|---|---:|---:|
| gramschmidt | 1.092× | 1.071× to 1.111× |
| deriche | 0.995× | 0.987× to 1.001× |
| seidel-2d | 0.991× | 0.986× to 0.997× |
| cholesky | 0.980× | 0.965× to 0.998× |
| mvt | 0.945× | 0.919× to 0.981× |
| 2mm | 0.927× | 0.892× to 0.965× |
| nussinov | 0.927× | 0.869× to 0.957× |
| 3mm | 0.926× | 0.898× to 0.955× |
| durbin | 0.902× | 0.879× to 0.933× |
| correlation | 0.889× | 0.873× to 0.912× |
| gemm | 0.821× | 0.799× to 0.839× |
| doitgen | 0.767× | 0.746× to 0.804× |
| atax | 0.677× | 0.645× to 0.706× |
| covariance | 0.634× | 0.622× to 0.650× |
| bicg | 0.514× | 0.485× to 0.531× |

Run `python3 verify.py` in this directory to check the archived actor fingerprints, process outputs and ratios against the linked report.

[Published complete-call and holdout report](../complete-and-inner-direct-terminal-results/README.md)
