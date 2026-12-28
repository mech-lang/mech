# Group checked row-and-column dot terms

The existing affine span checks admit both input streams before a mixed row-and-column dot begins. The AArch64 emitter expands four terms at a time and advances the two addresses once per group. It handles one to three remaining terms in their original order. Each dot still starts at positive zero, with separate rounded multiplies and adds.

LU and LUDCMP share the factorization code. A continuing four-term group contains 20 instructions, down from 32 across four original iterations. The factorization reaches 4,560 complete groups and 2,300 tail terms. The steady loop removes 54,720 instructions across those groups, including 13,680 loop-branch instructions. [Executed work](executed-work.json) · [LU profile](current-lu-profile.json) · [LUDCMP profile](current-ludcmp-profile.json)

| Program | Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---|---:|---:|---:|
| LU | Focused | Complete call | 1.907× | 1.749× | +9.02% |
| LU | Focused | Compiled entry | 1.968× | 1.849× | +6.46% |
| LU | Confirmation | Complete call | 1.937× | 1.762× | +9.93% |
| LU | Confirmation | Compiled entry | 1.943× | 1.813× | +7.20% |
| LU | First full run | Complete call | 1.937× | 1.776× | +9.11% |
| LU | First full run | Compiled entry | 1.966× | 1.861× | +5.66% |
| LU | Full repeat | Complete call | 1.872× | 1.733× | +8.02% |
| LU | Full repeat | Compiled entry | 1.953× | 1.810× | +7.89% |
| LUDCMP | Focused | Complete call | 1.912× | 1.793× | +6.65% |
| LUDCMP | Focused | Compiled entry | 2.228× | 2.067× | +7.77% |
| LUDCMP | Confirmation | Complete call | 1.909× | 1.799× | +6.13% |
| LUDCMP | Confirmation | Compiled entry | 2.188× | 2.115× | +3.43% |
| LUDCMP | First full run | Complete call | 1.985× | 1.857× | +6.88% |
| LUDCMP | First full run | Compiled entry | 2.168× | 2.075× | +4.48% |
| LUDCMP | Full repeat | Complete call | 1.947× | 1.814× | +7.35% |
| LUDCMP | Full repeat | Compiled entry | 2.236× | 2.089× | +7.01% |
| Optimization geometric mean | Full repeat | Complete call | 1.169× | 1.157× | +1.07% |
| Optimization geometric mean | Full repeat | Compiled entry | 1.124× | 1.121× | +0.24% |


Only LU and LUDCMP Objects changed. The linked checks cover zero and partial prefixes, incorrect shapes, nonfinite values, positive and negative zero, cancellation and heap limits. [Matched measurements](scores.json) · [Phase checks](phase-edges.json) · [Full qualification](qualification.json)

| Set | Complete-call wins | Compiled-entry wins | Wins on both |
|---|---:|---:|---:|
| Optimization, first full run | 8/15 | 7/15 | 7/15 |
| Optimization, full repeat | 8/15 | 7/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 | 15/15 |

All thirty programs passed strict C qualification in original and decoded form and matched the preceding compiler's output bits. The timed comparisons cover the current optimization set. [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)
