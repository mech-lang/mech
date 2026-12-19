# Public results after isolating the direct-result ABI

Both sizes compare the starting CLI against the packet host follow-up. Lower Mech/Clang runtime is faster. See the [original campaign](SUMMARY.md) for the previous host, unchanged numerical workers and external tests.

Each mean weights programs equally. The intervals resample the same matched blocks for the whole cohort, keeping the program list fixed. They describe repeat measurements on this host. The final two columns count revised programs with an upper 95% limit below 1×, first individually and then with a joint band covering both boundaries of that cohort.

| Cohort | Boundary | Previous / C [95%] | Revised / C [95%] | Speedup [95%] | Individual | Joint |
|---|---|---:|---:|---:|---:|---:|
| Public MINI | Entry | 0.870× [0.859, 0.886] | 0.858× [0.846, 0.872] | +1.4% [+0.8, +2.2] | 25/30 | 20/30 |
| Public MINI | Complete | 0.932× [0.921, 0.947] | 0.893× [0.882, 0.906] | +4.4% [+3.9, +5.1] | 20/30 | 17/30 |
| Public SMALL | Entry | 1.101× [1.093, 1.128] | 0.710× [0.704, 0.727] | +55.2% [+54.9, +55.4] | 23/30 | 21/30 |
| Public SMALL | Complete | 1.110× [1.078, 1.121] | 0.714× [0.694, 0.722] | +55.4% [+55.2, +55.6] | 23/30 | 22/30 |

## Regressions with an individual paired interval below zero

These are marginal comparisons across many programs. The group of regressions has no joint significance test. Every other estimate, including unresolved negative estimates, appears in the [complete results](PUBLIC.md). An unchanged numerical object can still have a different executable host.

No marginal paired interval was strictly below zero.
