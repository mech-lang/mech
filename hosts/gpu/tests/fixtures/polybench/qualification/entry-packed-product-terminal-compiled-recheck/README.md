# Compiled-entry parity recheck

The published compiler measured **13/15** programs below C in the optimization set. The 95% interval was entirely below C for **13/15**. The compiled-entry geometric mean was **0.897× C**.

Each of four prespecified repeats used 24 balanced triples per program. Both Mech labels ran the same executable from the published report at `1648851c54`. Each triple also ran the strict C compiled-entry control. The compiled-entry clock starts with bound descriptors and a prepared heap. Strict C times its upstream kernel with the arrays ready.

Each repeat pools both Mech labels in its median. The table takes the geometric mean of the four Mech/C ratios and resamples paired blocks within their six-block epochs for the 95% interval.

| Program | Compiled entry / C | 95% interval |
|---|---:|---:|
| 2mm | 1.186× | 1.138× to 1.221× |
| durbin | 1.037× | 1.016× to 1.071× |
| seidel-2d | 0.988× | 0.983× to 0.993× |
| deriche | 0.983× | 0.978× to 0.988× |
| 3mm | 0.974× | 0.951× to 0.995× |
| gramschmidt | 0.962× | 0.946× to 0.980× |
| gemm | 0.958× | 0.937× to 0.985× |
| correlation | 0.912× | 0.900× to 0.933× |
| cholesky | 0.902× | 0.877× to 0.927× |
| nussinov | 0.893× | 0.868× to 0.918× |
| covariance | 0.872× | 0.856× to 0.886× |
| mvt | 0.812× | 0.759× to 0.850× |
| atax | 0.792× | 0.768× to 0.828× |
| doitgen | 0.737× | 0.725× to 0.754× |
| bicg | 0.598× | 0.577× to 0.626× |

Run `python3 verify.py` in this directory to check the archived actor fingerprints, process outputs and ratios against the linked report.

[Published full-suite and holdout report](../complete-and-inner-entry-packed-product-terminal/README.md)
