# Gram–Schmidt cache sweep diagnostic

The published complete-call ratio is **1.067× C**, with a 95% interval of 1.045× to 1.088×. This diagnostic measures the sensitivity of that path to the host cache sweep. It used the published complete-call workers and additional workers that skip the sweep outside the timed call. Each Mech/C ratio uses the strict C worker in the corresponding cache condition. The official parity count uses the published cache policy. [Published parity recheck](../compact-shadow-parity-recheck/README.md)

| Uninstrumented measurement | Standard sweep | Sweep skipped |
|---|---:|---:|
| Complete-call Mech/C | 1.120× | 0.938× |
| C time relative to C with the standard sweep | 1.000× | 0.844× |

Skipping the sweep reduced the Mech/C ratio by 0.182×, with a paired 95% interval of 0.129× to 0.244×. The numerical output matched bit for bit between cache conditions for each language. The diagnostic C worker retained the same 666 numerical instructions. The diagnostic Mech worker returns immediately from the existing host sweep function.

The instrumented workers locate the largest cache-sensitive changes inside Mech. These stage estimates use one denominator, the C complete call with the standard sweep.

| Mech stage | Standard sweep / C | Sweep skipped / C | Paired difference / C |
|---|---:|---:|---:|
| Result allocation | 0.063× | 0.010× | 0.052× |
| Seeding and argument preparation | 0.229× | 0.094× | 0.135× |
| Inherited first residual column | 0.052× | 0.010× | 0.042× |
| Inherited lower triangle | 0.156× | 0.073× | 0.083× |
| Numerical phase | 0.786× | 0.677× | 0.109× |

The paired intervals were 0.124× to 0.143× for seeding and argument preparation, and 0.072× to 0.094× for the inherited lower triangle. Seeding and argument preparation includes both inherited regions. The medians come from separate slices of the marked worker. Uninstrumented workers supply the complete-call ratios.

This run used 48 balanced blocks with one observation from each of six actors per block. Run `python3 verify.py` to check the cold actor identities, recompute the estimates, and verify the paired intervals. [Published complete-call plan](../complete-and-inner-compact-shadow-entry/plan.json)
