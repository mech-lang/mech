# Initial copies for private projections

The compiler can prove that a full one-based traversal writes every Q column before publication. The proof uses the selected full-height store and rules out other reads of that private result. The generated entry keeps the original copy on partially covered calls. The tests include a renamed 7×8 matrix, exact inherited values and a nonunit traversal that keeps complete initialization. Checked failures replay from the original inputs.

Both variants reduced reached seed copies from 16,800 to 12,000 bytes in original and decoded Objects. The numerical instruction sequences and three owned results matched exactly.

| Ordinary trial | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| Conditional copy | 1.942× → 1.911× (+1.62%) | 1.570× → 1.688× (-7.01%) |
| Copy size | 2.042× → 1.951× (+4.65%) | 1.563× → 1.573× (-0.60%) |

## Controlled diagnostics

The initial variant shifted the ordinary linked runtime allocator, numerical helper and compiled entry by the same 256 bytes. A diagnostic placed the exact two Objects with all three symbol addresses equal. A second diagnostic toggled touching one byte every 64 bytes of Q within the clock in the same candidate executable.

| Diagnostic | Boundary | Previous / C | Current / C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Common addresses, first | entry | 1.934× | 1.892× | +2.23% | -1.27% to +8.41% |
| Common addresses, first | whole | 2.068× | 1.939× | +6.61% | +0.60% to +11.18% |
| Common addresses, second | entry | 1.969× | 1.815× | +8.50% | +3.71% to +13.94% |
| Common addresses, second | whole | 2.097× | 1.958× | +7.13% | -0.29% to +15.01% |
| Destination touch, first | entry | 1.485× | 1.638× | -9.36% | -16.31% to +5.39% |
| Destination touch, second | entry | 1.469× | 1.518× | -3.21% | -17.03% to +8.33% |

Matching the code addresses reversed the initial compiled-entry loss in both comparisons. The diagnostic touches gave slower point estimates with intervals spanning zero. The hardware cause of the address sensitivity remains unresolved.

The ordinary published compiler keeps its previous initialization.

Run `python3 verify.py` to check the exact executable fingerprints and recompute the matched optimization ratios and intervals.
