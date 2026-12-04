# Private projection load reuse and finite normalization

These trials use the unchanged Gram–Schmidt source. Each confirmation retimes the compiler at d4bbe89ede84837beea4cac87e8afb85b6226077, the candidate and strict C in 24 balanced blocks at each ordinary timing boundary.

The scored original and decoded Objects match the full output and exercised replay, including allocation refusal, signed zeros, and nonfinite values. The normalization and local-zero variants also match on the checked 7×10, 7×11, and 21×10 rectangles. Only Gram–Schmidt changes in the focused scope.

| Schedule | Scalar matrix reads | Vector matrix reads | Vector stack stores | Vector stack reloads | Validation instructions | Phase bytes |
|---|---:|---:|---:|---:|---:|---:|
| Published compiler | 1,800 | 8,400 | 0 | 0 | 930 | 3,520 |
| Retained column pair | 1,800 | 4,200 | 29 | 210 | — | 2,288 |
| Retained pair with local zero | 1,800 | 4,200 | 0 | 0 | — | 2,280 |
| Proved finite normalization | 1,800 | 8,400 | 0 | 0 | 30 | 3,388 |
| Reused normalization column | 1,200 | 8,400 | 0 | 0 | 30 | 3,308 |

The validation count includes the reached mask operations and the replacement scalar comparison where measured.

| Schedule | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval |
|---|---|---:|---:|---:|---:|
| Retained column pair | Complete call | 1.246× | 1.266× | -1.52% | -4.71% to +0.81% |
| Retained column pair | Compiled entry | 1.172× | 1.187× | -1.25% | -4.43% to +2.13% |
| Retained pair with local zero | Complete call | 1.260× | 1.262× | -0.11% | -2.98% to +2.31% |
| Retained pair with local zero | Compiled entry | 1.149× | 1.172× | -1.94% | -3.62% to +0.25% |
| Proved finite normalization | Complete call | 1.230× | 1.247× | -1.32% | -3.31% to +2.01% |
| Proved finite normalization | Compiled entry | 1.154× | 1.155× | -0.08% | -2.15% to +2.43% |
| Reused normalization column | Complete call | 1.261× | 1.206× | +4.63% | +0.90% to +7.21% |
| Reused normalization column | Compiled entry | 1.140× | 1.113× | +2.40% | +0.12% to +4.48% |

The first retained pair removed 4,200 matrix reads and spilled the loop-invariant zero. A seed materialized within the tile removed the spill. Both estimates were near the previous compiler on complete calls. At the compiled entry, both point estimates were slower.

The bound from the same column's checked sum of squares removes 300 vector exponent masks, 300 vector comparisons, 300 vector merges and 30 horizontal tests. A zero-norm comparison per pivot retains source replay. The measured timing effects were inconclusive.

Carrying the input column from the ordered square fold to normalization also removes 600 scalar matrix reads. It keeps all source-ordered arithmetic and adds no vector spills. The scaled-norm alternate source retains byte-identical Objects, confirming that the optimization requires provenance from the same checked column.

Select the shared column values. Four matched confirmations put complete calls at 1.261× to 1.206× C, a 4.63% speedup with a 95% interval of +0.90% to +7.21%. Compiled entry moves from 1.140× to 1.113× C, a 2.40% speedup with a 95% interval of +0.12% to +4.48%.

## Individual confirmations

| Schedule | Confirmation | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval |
|---|---:|---|---:|---:|---:|---:|
| Retained column pair | 1 | Complete call | 1.281× | 1.293× | -0.91% | -6.83% to +4.94% |
| Retained column pair | 1 | Compiled entry | 1.174× | 1.229× | -4.42% | -8.70% to +1.49% |
| Retained column pair | 2 | Complete call | 1.241× | 1.271× | -2.38% | -6.88% to +2.85% |
| Retained column pair | 2 | Compiled entry | 1.134× | 1.147× | -1.06% | -4.74% to +4.39% |
| Retained column pair | 3 | Complete call | 1.237× | 1.284× | -3.69% | -10.82% to +0.00% |
| Retained column pair | 3 | Compiled entry | 1.183× | 1.208× | -2.02% | -9.31% to +8.86% |
| Retained column pair | 4 | Complete call | 1.227× | 1.215× | +0.96% | -5.61% to +6.73% |
| Retained column pair | 4 | Compiled entry | 1.197× | 1.167× | +2.63% | -6.19% to +6.93% |
| Retained pair with local zero | 1 | Complete call | 1.286× | 1.285× | +0.02% | -3.15% to +3.73% |
| Retained pair with local zero | 1 | Compiled entry | 1.169× | 1.187× | -1.51% | -4.94% to +3.16% |
| Retained pair with local zero | 2 | Complete call | 1.288× | 1.276× | +0.96% | -7.01% to +5.26% |
| Retained pair with local zero | 2 | Compiled entry | 1.139× | 1.175× | -3.08% | -6.06% to +1.55% |
| Retained pair with local zero | 3 | Complete call | 1.245× | 1.216× | +2.46% | -1.98% to +8.78% |
| Retained pair with local zero | 3 | Compiled entry | 1.147× | 1.166× | -1.57% | -5.16% to +3.70% |
| Retained pair with local zero | 4 | Complete call | 1.223× | 1.271× | -3.79% | -9.18% to +1.96% |
| Retained pair with local zero | 4 | Compiled entry | 1.141× | 1.159× | -1.59% | -5.23% to +1.10% |
| Proved finite normalization | 1 | Complete call | 1.232× | 1.238× | -0.48% | -4.78% to +4.63% |
| Proved finite normalization | 1 | Compiled entry | 1.165× | 1.134× | +2.70% | -1.07% to +7.79% |
| Proved finite normalization | 2 | Complete call | 1.210× | 1.245× | -2.87% | -4.31% to +4.80% |
| Proved finite normalization | 2 | Compiled entry | 1.145× | 1.145× | -0.01% | -4.08% to +4.32% |
| Proved finite normalization | 3 | Complete call | 1.232× | 1.244× | -0.96% | -6.35% to +5.03% |
| Proved finite normalization | 3 | Compiled entry | 1.157× | 1.132× | +2.15% | -0.53% to +4.28% |
| Proved finite normalization | 4 | Complete call | 1.247× | 1.259× | -0.94% | -5.61% to +6.10% |
| Proved finite normalization | 4 | Compiled entry | 1.150× | 1.210× | -4.97% | -9.89% to +3.19% |
| Reused normalization column | 1 | Complete call | 1.293× | 1.268× | +1.93% | -0.96% to +7.49% |
| Reused normalization column | 1 | Compiled entry | 1.143× | 1.101× | +3.79% | -0.53% to +7.87% |
| Reused normalization column | 2 | Complete call | 1.218× | 1.153× | +5.61% | -0.99% to +10.63% |
| Reused normalization column | 2 | Compiled entry | 1.188× | 1.146× | +3.71% | -1.04% to +8.15% |
| Reused normalization column | 3 | Complete call | 1.265× | 1.205× | +4.99% | -4.56% to +13.26% |
| Reused normalization column | 3 | Compiled entry | 1.127× | 1.097× | +2.73% | -1.09% to +5.61% |
| Reused normalization column | 4 | Complete call | 1.271× | 1.199× | +6.04% | -1.91% to +10.20% |
| Reused normalization column | 4 | Compiled entry | 1.103× | 1.109× | -0.55% | -5.26% to +4.97% |

Run each comparison's verifier to check the timing and actor evidence from the archived process outputs.
