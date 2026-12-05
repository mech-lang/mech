# Direct publication of terminal shadow results

The checked terminal writes the three fresh matrix descriptors to the final ABI result. The successful return path goes from 61 to 4 stack loads and from 32 to zero temporary stack stores. It publishes exactly one reference per result. All numerical machine bytes match.

Both Object forms passed exact replay and output checks with ordinary storage, a bounded workspace, allocation denial, and an existing live owner. Alternate shapes exercised reordered result lanes and the ordinary route for an aliased result.

| Boundary | Previous / C | Current / C | Speedup | 95% speedup interval |
|---|---:|---:|---:|---:|
| Complete call | 1.123× | 1.074× | +4.52% | +2.09% to +6.65% |
| Compiled entry | 1.050× | 1.029× | +2.06% | -0.40% to +4.25% |

Four fresh 24-block confirmations contribute to each matched estimate. The compiled-entry interval includes zero speedup.
