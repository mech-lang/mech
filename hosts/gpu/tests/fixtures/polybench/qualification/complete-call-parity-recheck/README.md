# Complete-call parity recheck

The published compiler measured **14/15** programs below C in the optimization set. The 95% interval was entirely below C for **13/15**. The complete-call geometric mean was **0.850× C**.

Each of four prespecified repeats used 24 balanced triples per program. Both Mech labels ran the same executable from the published report at `e765e7e019`. Each triple also ran the strict C complete-call control. The measured calls include binding, allocation, computation and cleanup under the existing complete-call definitions.

Each repeat pools both Mech labels in its median. The table takes the geometric mean of the four Mech/C ratios and resamples paired blocks within their six-block epochs for the 95% interval.

| Program | Complete call / C | 95% interval |
|---|---:|---:|
| gramschmidt | 1.095× | 1.081× to 1.120× |
| seidel-2d | 0.992× | 0.988× to 0.996× |
| cholesky | 0.990× | 0.965× to 1.011× |
| deriche | 0.979× | 0.971× to 0.989× |
| 2mm | 0.944× | 0.906× to 0.965× |
| durbin | 0.944× | 0.920× to 0.970× |
| mvt | 0.933× | 0.901× to 0.971× |
| nussinov | 0.927× | 0.884× to 0.945× |
| correlation | 0.900× | 0.882× to 0.918× |
| 3mm | 0.881× | 0.867× to 0.921× |
| gemm | 0.808× | 0.793× to 0.828× |
| doitgen | 0.775× | 0.751× to 0.817× |
| covariance | 0.639× | 0.625× to 0.664× |
| atax | 0.637× | 0.620× to 0.670× |
| bicg | 0.532× | 0.506× to 0.552× |

Run `python3 verify.py` in this directory to check the archived actor fingerprints, process outputs and ratios against the linked report.

[Published complete-call and holdout report](../complete-and-inner-terminal-f64-group-cleanup/README.md)
