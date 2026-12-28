# Prefetch for private inherited seed rows

The private shadow entry issues 16 proved inherited-row read hints before result reservation and 16 write hints after successful reservation. The numerical phase bytes match. The cache sweep and both timed boundaries use the published definitions.

Both Object forms passed exact replay and output checks with ordinary storage, a bounded workspace, allocation denial, an existing live owner, and nonborrowed input. Alternate shapes exercised reordered result lanes and the ordinary route for an aliased result.

[Cache sweep diagnostic](../gramschmidt-cache-sweep/README.md)

| Boundary | Previous / C | Current / C | Speedup | 95% speedup interval |
|---|---:|---:|---:|---:|
| Complete call | 1.052× | 1.010× | +4.08% | +1.74% to +6.65% |
| Compiled entry | 0.997× | 0.989× | +0.77% | -2.36% to +3.40% |

Four fresh 24-block confirmations contribute to each matched estimate. The compiled-entry interval spans zero speedup.
