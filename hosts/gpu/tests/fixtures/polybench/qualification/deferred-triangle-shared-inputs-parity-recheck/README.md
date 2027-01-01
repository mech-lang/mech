# Complete-call parity recheck

The published compiler measured **15/15** programs below C in the optimization set. The 95% interval was entirely below C for **14/15**. The complete-call geometric mean was **0.843× C**.

Each of four prespecified repeats used 24 balanced triples per program. Both Mech labels ran the same executable from the published report at `af6c8d6778`. Each triple also ran the strict C complete-call control. The measured calls include binding, allocation, computation and cleanup under the existing complete-call definitions.

Each repeat pools both Mech labels in its median. The table takes the geometric mean of the four Mech/C ratios and resamples paired blocks within their six-block epochs for the 95% interval.

| Program | Complete call / C | 95% interval |
|---|---:|---:|
| seidel-2d | 0.990× | 0.983× to 0.993× |
| gramschmidt | 0.989× | 0.973× to 1.007× |
| deriche | 0.987× | 0.981× to 0.994× |
| cholesky | 0.959× | 0.939× to 0.979× |
| mvt | 0.958× | 0.902× to 0.991× |
| durbin | 0.936× | 0.910× to 0.956× |
| nussinov | 0.915× | 0.848× to 0.939× |
| correlation | 0.901× | 0.883× to 0.921× |
| 3mm | 0.900× | 0.883× to 0.929× |
| 2mm | 0.877× | 0.845× to 0.916× |
| gemm | 0.814× | 0.801× to 0.835× |
| doitgen | 0.810× | 0.780× to 0.846× |
| covariance | 0.642× | 0.631× to 0.662× |
| atax | 0.630× | 0.611× to 0.656× |
| bicg | 0.539× | 0.525× to 0.560× |

Run `python3 verify.py` in this directory to check the archived actor fingerprints, process outputs and ratios against the linked report.

[Published complete-call and holdout report](../complete-and-inner-deferred-triangle-shared-inputs/README.md)
