# Shared matrix-vector admission and row residency

These trials use the unchanged MVT source and previous compiler 3e0d46c4f18c462fa83da639ed28cd26d6c1d992. Each confirmation runs a fresh 24-block balanced comparison against strict C at each primary boundary. The complete C control updates its two caller vectors in place. The Mech complete call uses its existing result ownership and borrowed input contract. The separate profiles use marked copies solely for attribution.

The original and decoded outputs, source errors, allocation records and replay match on the checked dynamic cases. These include aliased and owned inputs, distinct NaN payloads, signed zeros, odd extents and bounded allocation. The qualification also exercises a renamed program with swapped result order.

| Trial | Instructions before allocator | Admission branches | Status moves | Packed data loads | Packed data stores | Packed stack loads | Packed stack stores |
|---|---:|---:|---:|---:|---:|---:|---:|
| Published compiler | 195 | 16 | 32 | 1,040 | 140 | 0 | 0 |
| Replay without status | 164 | 16 | 0 | 1,040 | 140 | 0 | 0 |
| Shared column span limit | 161 | 12 | 24 | 1,040 | 140 | 0 | 0 |
| Combined column admission | 194 | 9 | 0 | 1,040 | 140 | 0 | 0 |
| Resident row groups | 197 | 16 | 32 | 960 | 100 | 0 | 0 |
| Resident row groups with two reverse accumulators | 198 | 16 | 32 | 960 | 100 | 0 | 0 |

| Trial | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval |
|---|---|---:|---:|---:|---:|
| Replay without status | Complete call | 1.117× | 1.093× | +2.20% | -3.52% to +8.55% |
| Replay without status | Compiled entry | 0.893× | 0.931× | -4.09% | -8.68% to -0.30% |
| Shared column span limit | Complete call | 1.115× | 1.112× | +0.29% | -5.18% to +6.33% |
| Shared column span limit | Compiled entry | 0.824× | 0.805× | +2.43% | -2.17% to +8.64% |
| Combined column admission | Complete call | 1.150× | 1.164× | -1.16% | -7.61% to +5.05% |
| Combined column admission | Compiled entry | 0.836× | 0.799× | +4.65% | -1.02% to +8.67% |
| Resident row groups | Complete call | 1.054× | 1.318× | -20.05% | -23.92% to -16.23% |
| Resident row groups | Compiled entry | 0.842× | 0.946× | -11.04% | -18.77% to -5.67% |
| Resident row groups with two reverse accumulators | Complete call | 1.085× | 1.348× | -19.49% | -22.91% to -13.95% |
| Resident row groups with two reverse accumulators | Compiled entry | 0.859× | 1.059× | -18.91% | -23.48% to -12.53% |

The first three trials test admission independently of a different numerical schedule. Removing unused replay statuses saved 31 reached instructions. The diagnostic crossover did not resolve a complete-call or numerical effect. The independent shared span limit removed 34 instructions and four branches. The combined preflight cut branches but retired nearly as many instructions as the previous compiler. None of these results confirmed a complete-call gain.

The resident twenty-row schedule reduced packed data loads from 1,040 to 960 and packed stores from 140 to 100. Both forms execute 1,600 packed multiplies and 1,640 packed additions with identical liveouts. The two numerical loops now reach 880 integer adds instead of 640. Their instruction count rises from 5,820 to 5,860. The existing column schedule has five independent reverse accumulators and performs two reverse additions per accumulator per iteration. The row schedule has one reverse accumulator with twenty dependent additions in each iteration. These differences provide specific mechanisms for a slower numerical path. The measurements alone do not assign a cycle cost to either change. The single-pair row schedule is not selected.

The first resident-row build failed to emit MVT because its result block still validated a three-element accumulator array. The corrected emitter uses the chosen row-pair count. The failure, source patch and exact compiler fingerprint are retained.

The four-column row schedule shares its row addresses across two independent reverse accumulators. Its hot loops execute 440 integer adds and 5,380 total instructions, compared with 640 and 5,820 in the published compiler. It retains both memory reductions, exact arithmetic and no vector spills. It still has twenty dependent additions within each reverse accumulator, now with two independent chains instead of five in the published column schedule. The saved addresses did not recover parity. Complete-call speedup is -19.49% and compiled-entry speedup is -18.91%. The published compiler retains its existing column schedule. These measurements do not isolate the cycle cost of dependency length, register placement or code size.

## Individual confirmations

| Trial | Confirmation | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval |
|---|---:|---|---:|---:|---:|---:|
| Replay without status | 1 | Complete call | 1.121× | 1.076× | +4.22% | -11.17% to +13.31% |
| Replay without status | 1 | Compiled entry | 0.867× | 0.934× | -7.20% | -15.79% to +1.83% |
| Replay without status | 2 | Complete call | 1.194× | 1.227× | -2.62% | -13.19% to +2.80% |
| Replay without status | 2 | Compiled entry | 0.900× | 0.867× | +3.78% | -5.81% to +12.50% |
| Replay without status | 3 | Complete call | 1.143× | 1.000× | +14.29% | -3.05% to +27.55% |
| Replay without status | 3 | Compiled entry | 0.909× | 0.945× | -3.88% | -12.93% to +4.03% |
| Replay without status | 4 | Complete call | 1.016× | 1.080× | -5.96% | -13.53% to +12.44% |
| Replay without status | 4 | Compiled entry | 0.898× | 0.983× | -8.61% | -14.79% to -1.71% |
| Shared column span limit | 1 | Complete call | 1.102× | 1.119× | -1.53% | -11.72% to +5.79% |
| Shared column span limit | 1 | Compiled entry | 0.794× | 0.824× | -3.60% | -15.82% to +8.87% |
| Shared column span limit | 2 | Complete call | 1.134× | 1.084× | +4.61% | -6.11% to +17.21% |
| Shared column span limit | 2 | Compiled entry | 0.828× | 0.875× | -5.36% | -11.68% to +11.44% |
| Shared column span limit | 3 | Complete call | 1.180× | 1.148× | +2.81% | -6.54% to +22.73% |
| Shared column span limit | 3 | Compiled entry | 0.823× | 0.720× | +14.31% | +3.64% to +23.38% |
| Shared column span limit | 4 | Complete call | 1.049× | 1.098× | -4.48% | -16.61% to +4.69% |
| Shared column span limit | 4 | Compiled entry | 0.853× | 0.809× | +5.54% | -3.28% to +15.42% |
| Combined column admission | 1 | Complete call | 1.103× | 1.259× | -12.39% | -17.38% to +0.00% |
| Combined column admission | 1 | Compiled entry | 0.869× | 0.836× | +3.95% | -2.02% to +15.93% |
| Combined column admission | 2 | Complete call | 1.138× | 1.092× | +4.22% | -5.35% to +10.12% |
| Combined column admission | 2 | Compiled entry | 0.769× | 0.769× | -0.05% | -9.29% to +10.40% |
| Combined column admission | 3 | Complete call | 1.170× | 1.136× | +2.97% | -12.47% to +25.51% |
| Combined column admission | 3 | Compiled entry | 0.847× | 0.780× | +8.60% | -7.42% to +10.96% |
| Combined column admission | 4 | Complete call | 1.193× | 1.175× | +1.50% | -12.83% to +11.16% |
| Combined column admission | 4 | Compiled entry | 0.861× | 0.811× | +6.28% | -3.94% to +15.17% |
| Resident row groups | 1 | Complete call | 1.064× | 1.274× | -16.46% | -23.83% to -6.87% |
| Resident row groups | 1 | Compiled entry | 0.800× | 0.862× | -7.16% | -25.34% to +0.00% |
| Resident row groups | 2 | Complete call | 1.049× | 1.377× | -23.85% | -30.17% to -15.45% |
| Resident row groups | 2 | Compiled entry | 0.931× | 1.104× | -15.67% | -24.22% to +1.86% |
| Resident row groups | 3 | Complete call | 1.036× | 1.200× | -13.67% | -22.84% to -6.58% |
| Resident row groups | 3 | Compiled entry | 0.803× | 0.954× | -15.85% | -31.41% to -1.73% |
| Resident row groups | 4 | Complete call | 1.066× | 1.433× | -25.59% | -32.98% to -17.52% |
| Resident row groups | 4 | Compiled entry | 0.838× | 0.882× | -4.96% | -18.18% to +3.36% |
| Resident row groups with two reverse accumulators | 1 | Complete call | 1.143× | 1.393× | -17.96% | -22.50% to -5.30% |
| Resident row groups with two reverse accumulators | 1 | Compiled entry | 0.837× | 1.115× | -24.98% | -30.91% to -8.91% |
| Resident row groups with two reverse accumulators | 2 | Complete call | 1.103× | 1.378× | -20.01% | -27.96% to -8.33% |
| Resident row groups with two reverse accumulators | 2 | Compiled entry | 0.900× | 1.016× | -11.45% | -27.04% to -0.04% |
| Resident row groups with two reverse accumulators | 3 | Complete call | 1.015× | 1.318× | -22.96% | -28.04% to -14.64% |
| Resident row groups with two reverse accumulators | 3 | Compiled entry | 0.836× | 0.950× | -12.04% | -22.60% to +0.00% |
| Resident row groups with two reverse accumulators | 4 | Complete call | 1.085× | 1.305× | -16.89% | -24.71% to -4.19% |
| Resident row groups with two reverse accumulators | 4 | Compiled entry | 0.864× | 1.167× | -25.99% | -33.33% to -14.32% |

Run each comparison's verifier to reproduce the timing and actor checks from the archived outputs.
