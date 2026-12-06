# Carry returned vector pairs through a private stencil phase

The compiler recognizes a pair of fixed vector-window maps with complementary reads and a proved tagged route. Both maps retain their source arithmetic and boundary cells. The producer supplies a sliding window of adjacent SIMD pairs to its sole consumer. The returned pairs stay in SSA across steps and are written to the admitted result bank at the terminal.

Admission establishes the required shapes, stable selector, disjoint private banks, magnitude bound and producer-before-consumer route. Source branches and resource accounting continue along the tagged phase. The ordinary checked path covers declined admission and unsupported routes.

On the twenty-step Jacobi 1D input, the reached stencil arithmetic, register binding and final publication execute 94 payload load instructions and 14 payload store instructions, down from 620 and 280. Four boundary loads remain per step. Entry magnitude checks and caller staging are outside this count. The generated numerical phase is 5,504 bytes with a 256-byte frame. [Executed work](executed-work.json) · [Numerical phase](current-phase.s.txt) · [Samples](current-profile.json)

| Jacobi 1D run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 2.519× | 2.521× | -0.08% |
| Focused | Compiled entry | 1.956× | 1.651× | +18.45% |
| Confirmation | Complete call | 2.500× | 2.500× | +0.00% |
| Confirmation | Compiled entry | 1.822× | 1.683× | +8.24% |
| First full run | Complete call | 3.103× | 2.605× | +19.15% |
| First full run | Compiled entry | 1.728× | 1.638× | +5.53% |
| Full repeat | Complete call | 2.762× | 2.571× | +7.42% |
| Full repeat | Compiled entry | 1.899× | 1.899× | +0.00% |
| Pooled | Complete call | 2.711× | 2.549× | +6.34% |
| Pooled | Compiled entry | 1.849× | 1.715× | +7.85% |

The pooled estimate equally weights the four ratios of medians and verifies executable identity across runs for each arm and boundary. The matched-triple bootstrap gives a 95% speedup interval of +1.30% to +17.34% for compiled entry and −3.36% to +14.18% for complete calls. [Pooled results](pooled-jacobi.json)

| Suite | Complete-call geometric mean | Compiled-entry geometric mean | Complete-call wins | Compiled-entry wins | Wins on both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 1.024× | 1.005× | 10/15 | 9/15 | 9/15 |
| Optimization, full repeat | 1.033× | 0.997× | 10/15 | 8/15 | 8/15 |
| Parity holdout, frozen reference | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

Jacobi 1D is the only changed Object. The compiler passed strict C qualification and matched the previous liveout bits for all 30 programs in original and decoded form. The linked checks cover signed zero, nonfinite values, shape mismatches, borrowed aliases and tight heaps. Alternate programs exercise a row vector, a column vector, an odd interior and a repeated consumer. The default Jacobi 1D host reports one 240-byte allocation. [Matched measurements](scores.json) · [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Alternate stencils](alternate-stencils.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)
