# Select already evaluated cell values

The compiler can turn a closed F64 cell branch into a select when both arms return values already computed before the comparison. The proof also checks every later arithmetic operation and array read against the same ordered expression and checked read in the shared prefix. The select preserves the source comparison, including ties and unordered operands. Independent cells use the existing paired-vector path.

Floyd–Warshall is the only changed Object across all thirty programs. The AArch64 cell loop contains a packed add, packed comparison and bit selection (`fadd.2d`, `fcmgt.2d`, `bsl.16b`). The alternating banks still make one 28,800-byte payload request with zero runtime zero-fill and zero runtime copies on the recorded input.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Floyd–Warshall, focused | Complete call | 7.621× | 0.946× | +706.03% |
| Floyd–Warshall, focused | Compiled entry | 7.492× | 0.948× | +690.41% |
| Floyd–Warshall, confirmation | Complete call | 7.259× | 0.945× | +668.53% |
| Floyd–Warshall, confirmation | Compiled entry | 7.358× | 0.937× | +685.60% |
| Floyd–Warshall, all 15 | Complete call | 7.348× | 0.944× | +678.03% |
| Floyd–Warshall, all 15 | Compiled entry | 7.375× | 0.957× | +671.00% |
| Optimization geometric mean | Complete call | 4.818× | 4.161× | +15.80% |
| Optimization geometric mean | Compiled entry | 4.886× | 4.294× | +13.78% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 3/15 | 2/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

A win requires an unrounded Mech/C ratio below 1.0. Trisolv (0.99965×), Floyd–Warshall (0.944×) and GESUMMV (0.582×) win on complete calls. Floyd–Warshall (0.957×) and GESUMMV (0.981×) win on compiled entry. The parity holdout has no new timing samples.

Both forms of all thirty programs match the preceding compiler bit for bit and pass the strict C output checks. The focused checks compare output bits, status, error origin, input immutability and bounded storage behavior for varied trip counts, aliases and special F64 inputs. Timing stages use 24 balanced observations for each of the previous compiler, current compiler and strict C. Decompress observations in their stage directories to recompute ratios with `rows` from `scripts/report-polybench-boundaries.py`.
