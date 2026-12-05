# Compact entry for proved shadow phases

The compact entry binds the proved borrowed views without building the checked source frame. Its frame is 352 bytes, down from 30,576 bytes. Stack loads and stores before the numerical phase go from 158 to 22. The exact numerical machine bytes match.

Both Object forms passed exact replay and output checks with ordinary storage, a bounded workspace, allocation denial, an existing live owner, and nonborrowed input. Alternate shapes exercised reordered result lanes and the ordinary route for an aliased result.

| Boundary | Previous / C | Current / C | Speedup | 95% speedup interval |
|---|---:|---:|---:|---:|
| Complete call | 1.068× | 1.031× | +3.56% | -0.00% to +5.89% |
| Compiled entry | 1.024× | 0.960× | +6.62% | +3.94% to +9.42% |

Four fresh 24-block confirmations contribute to each matched estimate. The complete-call interval touches zero speedup.
