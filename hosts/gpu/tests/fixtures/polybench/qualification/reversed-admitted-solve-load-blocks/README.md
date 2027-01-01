# Carry verified solve pairs and load complete ordered dot blocks

The compact solve uses the proved next-state transition to keep the current private solution, right-hand side and coefficient matrix through an admitted run of row pairs. A single bound covers the source limit and reached shapes. Each pair commits both results only after the existing checks pass. A miss after a successful pair reconstructs the last committed source state and re-enters the source latch at that point.

For a long prefix whose row pitch is divisible by 16 bytes, two adjacent product packs share each three-stream load block. Every row retains its positive-zero seed and its original sequence of multiplies and additions. A remaining pair and a scalar term use the original ordered loads. Trisolv goes from twenty attempts at the grouped admission to two, including the final short tail. Packed loads in its paired dots go from 513 instructions to 270. The private phase grows from 1,212 B to 1,384 B and its frame from 160 B to 176 B. [Executed work](executed-work.json) · [Warm profiles before](previous-profile.json) and [after](current-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Trisolv, focused | Complete call | 0.750× | 0.729× | +2.81% |
| Trisolv, confirmation | Complete call | 0.783× | 0.772× | +1.39% |
| Trisolv, full suite | Complete call | 0.743× | 0.756× | -1.80% |
| Optimization geometric mean | Complete call | 1.417× | 1.434× | -1.21% |
| Trisolv, focused | Compiled entry | 1.014× | 0.929× | +9.23% |
| Trisolv, confirmation | Compiled entry | 1.113× | 1.057× | +5.31% |
| Trisolv, full suite | Compiled entry | 1.160× | 1.020× | +13.74% |
| Optimization geometric mean | Compiled entry | 1.374× | 1.350× | +1.81% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 8/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

Trisolv's full-suite compiled-entry improvement is supported by a 95% matched speedup interval of +1.90% to +28.02%. The focused and confirmation intervals include zero, as do the complete-call intervals. The admission-only trial removed repeated checks and its timed entry medians rose in both focused comparisons. The load-block candidate improves the timed entry in all three comparisons. Trisolv is the sole changed Object and timed worker. [Matched measurements](scores.json) · [Admission-only trial](admission-only-trial.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

All thirty original and decoded Objects pass strict C qualification and reproduce the preceding compiler's output bits. The differential checks cover 42 inputs per form with system and three bounded heap configurations, including early and late pair failures, empty and odd prefixes, aliasing, signed zeros, nonfinite inputs and allocation denial. [Qualification](qualification.json) · [Linked edge checks](phase-edges.json)
