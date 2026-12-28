# Frozen results by cohort

A lower Mech/Clang ratio is faster. These are the first frozen CLI comparisons. See [the public follow-up](PUBLIC-SUMMARY.md) for the corrected host. The worker, larger-size sample and application rows use separate matched campaigns. The final two rows isolate two- versus four-output schedules with the earlier narrow control.

Each mean weights programs equally. The intervals resample the same matched blocks for the whole cohort, keeping the program list fixed. They describe repeat measurements on this host. The final two columns count revised programs with an upper 95% limit below 1×, first individually and then with a joint band covering both boundaries of that cohort.

| Cohort | Boundary | Previous / C [95%] | Revised / C [95%] | Speedup [95%] | Individual | Joint |
|---|---|---:|---:|---:|---:|---:|
| Public MINI | Entry | 0.873× [0.866, 0.886] | 0.861× [0.853, 0.874] | +1.4% [+0.1, +2.8] | 25/30 | 20/30 |
| Public MINI | Complete | 0.921× [0.913, 0.932] | 0.880× [0.875, 0.892] | +4.6% [+3.4, +5.3] | 21/30 | 18/30 |
| Public SMALL | Entry | 1.099× [1.094, 1.110] | 0.706× [0.703, 0.714] | +55.7% [+55.3, +56.0] | 23/30 | 23/30 |
| Public SMALL | Complete | 1.081× [1.072, 1.117] | 0.695× [0.689, 0.718] | +55.6% [+55.0, +56.3] | 23/30 | 23/30 |
| Worker MINI | Entry | 0.833× [0.824, 0.848] | 0.829× [0.821, 0.845] | +0.4% [+0.4, +0.5] | 21/30 | 18/30 |
| Worker MINI | Complete | 0.825× [0.815, 0.836] | 0.821× [0.812, 0.832] | +0.4% [+0.4, +0.4] | 23/30 | 19/30 |
| Worker SMALL | Entry | 1.093× [1.085, 1.127] | 0.703× [0.699, 0.726] | +55.3% [+55.1, +55.6] | 23/30 | 21/30 |
| Worker SMALL | Complete | 1.118× [1.081, 1.125] | 0.719× [0.695, 0.724] | +55.5% [+55.2, +55.6] | 23/30 | 22/30 |
| MEDIUM sample | Entry | 6.679× [6.664, 6.752] | 0.842× [0.840, 0.851] | +693.0% [+692.3, +693.6] | 2/6 | 2/6 |
| MEDIUM sample | Complete | 6.741× [6.716, 6.783] | 0.852× [0.849, 0.857] | +691.2% [+691.0, +691.7] | 2/6 | 2/6 |
| LARGE sample | Entry | 1.387× [1.366, 1.394] | 1.387× [1.366, 1.394] | +0.0% [+0.0, +0.0] | 1/2 | 1/2 |
| LARGE sample | Complete | 1.392× [1.369, 1.399] | 1.392× [1.369, 1.399] | +0.0% [+0.0, +0.0] | 1/2 | 1/2 |
| Livermore ports | Entry | 6.090× [5.680, 6.486] | 6.090× [5.680, 6.486] | +0.0% [+0.0, +0.0] | 0/6 | 0/6 |
| Livermore ports | Complete | 3.747× [3.498, 3.949] | 3.747× [3.498, 3.949] | +0.0% [+0.0, +0.0] | 0/6 | 0/6 |
| Product widths | Entry | 0.870× [0.853, 0.884] | 0.638× [0.623, 0.709] | +36.3% [+23.1, +39.8] | 2/2 | 2/2 |
| Product widths | Complete | 0.907× [0.829, 0.929] | 0.625× [0.613, 0.653] | +45.1% [+33.3, +48.3] | 2/2 | 2/2 |

## Regressions with an individual paired interval below zero

These are marginal comparisons across many programs. The group of regressions has no joint significance test. Every other estimate, including unresolved negative estimates, appears in the [complete results](RESULTS.md). An unchanged numerical object can still have a different executable host.

| Cohort | Boundary | Program | Numerical object | Previous / C | Revised / C | Speedup [95%] |
|---|---|---|---|---:|---:|---:|
| Public MINI | Entry | doitgen | unchanged | 0.667× | 0.972× | -31.4% [-37.0, -28.2] |
| Public MINI | Entry | syr2k | unchanged | 0.709× | 0.794× | -10.6% [-24.3, -4.3] |
| Public MINI | Entry | seidel-2d | unchanged | 0.911× | 0.929× | -1.9% [-3.5, -0.1] |
| Public MINI | Complete | doitgen | unchanged | 0.646× | 0.964× | -32.9% [-36.1, -27.9] |
| Public MINI | Complete | syr2k | unchanged | 0.762× | 0.794× | -3.9% [-10.9, -0.4] |
| Public SMALL | Complete | seidel-2d | unchanged | 0.789× | 0.791× | -0.2% [-0.4, -0.0] |
| Product widths | Entry | syr2k | changed | 0.665× | 0.772× | -13.9% [-30.0, -10.6] |
