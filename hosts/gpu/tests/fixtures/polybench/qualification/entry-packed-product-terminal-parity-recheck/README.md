# Complete-call parity recheck

The published compiler measured **15/15** programs below C in the optimization set. The 95% interval was entirely below C for **13/15**. The complete-call geometric mean was **0.838× C**.

Each of four prespecified repeats used 24 balanced triples per program. Both Mech labels ran the same executable from the published report at `1648851c54`. Each triple also ran the strict C complete-call control. The measured calls include binding, allocation, computation and cleanup under the existing complete-call definitions.

Each repeat pools both Mech labels in its median. The table takes the geometric mean of the four Mech/C ratios and resamples paired blocks within their six-block epochs for the 95% interval.

| Program | Complete call / C | 95% interval |
|---|---:|---:|
| gramschmidt | 0.997× | 0.975× to 1.015× |
| deriche | 0.996× | 0.986× to 1.000× |
| seidel-2d | 0.992× | 0.987× to 0.995× |
| cholesky | 0.976× | 0.956× to 0.995× |
| mvt | 0.950× | 0.911× to 0.982× |
| durbin | 0.946× | 0.915× to 0.973× |
| 2mm | 0.927× | 0.900× to 0.967× |
| nussinov | 0.923× | 0.872× to 0.954× |
| correlation | 0.902× | 0.875× to 0.921× |
| gemm | 0.819× | 0.797× to 0.843× |
| doitgen | 0.774× | 0.747× to 0.802× |
| 3mm | 0.732× | 0.718× to 0.750× |
| atax | 0.684× | 0.663× to 0.712× |
| covariance | 0.638× | 0.629× to 0.662× |
| bicg | 0.525× | 0.511× to 0.544× |

Run `python3 verify.py` in this directory to check the archived actor fingerprints, process outputs and ratios against the linked report.

[Published complete-call and holdout report](../complete-and-inner-entry-packed-product-terminal/README.md)
