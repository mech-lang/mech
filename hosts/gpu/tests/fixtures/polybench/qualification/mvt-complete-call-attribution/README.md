# MVT complete-call attribution

The [selected complete-call worker](../complete-and-inner-grouped-projection/README.md) ran at **1.582× strict C** in this fresh comparison. The 95% interval was 1.420× to 1.667×. This diagnostic used the same compact Object and C complete-call control as the selected report. Mech returns two owned result vectors from one physical backing. The C API updates caller-owned vectors in place.

| Mech phase | Time / C complete call | 95% interval |
|---|---:|---:|
| Argument binding and heap setup | 0.162× | 0.143× to 0.184× |
| Compiled entry and admission | 0.129× | 0.118× to 0.167× |
| Allocation and owner registration | 0.339× | 0.286× to 0.383× |
| Numerical kernel and bias additions | 0.775× | 0.686× to 0.867× |
| Result publication | Below timer resolution | 0.000× to 0.033× |
| Release and cleanup | 0.162× | 0.145× to 0.234× |

The run paired the production worker, strict C, a relinked diagnostic with inactive markers, and the same diagnostic with active markers. All 24 worker orders ran twice. The inactive-marker worker timed at 1.020× the production worker and the active-marker worker timed at 1.132×. The slices are approximate. They exclude unmarked work at entry and exit and use separate medians. Each benchmark output matched its corresponding expected result on both calls.

Allocation and owner registration are the largest measured cost outside the kernel. Mech already uses one physical allocation. Admission includes initializing the full descriptor packet on a 560-byte entry frame. The evidence leaves the portion attributable to descriptor construction unresolved.

Run `python3 verify.py` to verify the four worker hashes and exact Object and recompute the intervals from the recorded observations. The source directory records the probe and markers used for this run.
