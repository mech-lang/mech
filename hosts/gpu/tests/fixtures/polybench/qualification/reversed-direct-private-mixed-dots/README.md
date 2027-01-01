# Emit an ordered dot directly from private matrix views

The ordered dot can use the current row and column views admitted by its enclosing private phase. The emitter sends its F64 result directly to the same scalar slot. It retains the source count, the reached line span checks, the positive-zero seed and the original multiply and add order. A failed check abandons the private phase and uses checked source replay.

LU and LUDCMP share a factorization kernel that reaches 741 nonempty lower dots. Each skips 20 frame initialization stores and the subsequent redundant frame checks. The frame drops from 768 to 112 bytes and native code from 1,864 to 1,108 bytes. The existing grouped dot performs the same ordered arithmetic. [Work census](executed-work.json) · [LU machine code](lu-factorization.s.txt) · [LUDCMP machine code](ludcmp-factorization.s.txt)

| Program | Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---|---:|---:|---:|
| LU | Focused | Complete call | 1.097× | 0.993× | +10.46% |
| LU | Focused | Compiled entry | 1.117× | 1.011× | +10.47% |
| LU | Confirmation | Complete call | 1.160× | 1.007× | +15.20% |
| LU | Confirmation | Compiled entry | 1.076× | 1.011× | +6.39% |
| LU | First full run | Complete call | 1.106× | 0.985× | +12.21% |
| LU | First full run | Compiled entry | 1.121× | 1.004× | +11.70% |
| LU | Full repeat | Complete call | 1.080× | 0.989× | +9.17% |
| LU | Full repeat | Compiled entry | 1.106× | 0.998× | +10.77% |
| LUDCMP | Focused | Complete call | 1.250× | 1.181× | +5.91% |
| LUDCMP | Focused | Compiled entry | 1.391× | 1.306× | +6.50% |
| LUDCMP | Confirmation | Complete call | 1.242× | 1.155× | +7.56% |
| LUDCMP | Confirmation | Compiled entry | 1.407× | 1.368× | +2.87% |
| LUDCMP | First full run | Complete call | 1.268× | 1.175× | +7.95% |
| LUDCMP | First full run | Compiled entry | 1.424× | 1.347× | +5.74% |
| LUDCMP | Full repeat | Complete call | 1.263× | 1.190× | +6.21% |
| LUDCMP | Full repeat | Compiled entry | 1.378× | 1.322× | +4.23% |
| Optimization geometric mean | First full run | Complete call | 1.098× | 1.081× | +1.52% |
| Optimization geometric mean | First full run | Compiled entry | 1.055× | 1.055× | +0.00% |
| Optimization geometric mean | Full repeat | Complete call | 1.115× | 1.122× | -0.63% |
| Optimization geometric mean | Full repeat | Compiled entry | 1.053× | 1.038× | +1.46% |

| Set | Complete-call wins | Compiled-entry wins | Wins on both |
|---|---:|---:|---:|
| Optimization, first full run | 9/15 | 7/15 | 7/15 |
| Optimization, full repeat | 8/15 | 8/15 | 8/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 | 15/15 |

Only LU and LUDCMP changed Objects. All 30 programs passed strict C qualification and matched the previous output bits in original and decoded form. The linked checks cover 42 inputs per form across four heap modes. The default heap still reports one 12,800-byte allocation for LU and three allocations totaling 13,440 bytes for LUDCMP. [Matched measurements](scores.json) · [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)
