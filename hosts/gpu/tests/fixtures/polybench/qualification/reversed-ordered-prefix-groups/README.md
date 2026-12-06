# Combine ordered prefix checks and group contiguous multiply pairs

A literal one-based start and fixed operand extents yield a single positive count bound for the contiguous prefix. When the same endpoint selects an operand row, its row bound also participates. The entry span certificates, other row checks and cold source continuation still apply.

Long admitted prefixes process four SIMD multiply pairs per loop test and use the earlier paired reducer for the remainder. Each product and addition retains its source position. Trisolv's 39 nonempty folds require one prefix admission branch each in place of six. Its 380 paired loop iterations become 80 four-pair groups and 60 remaining pair iterations, with the same 780 ordered terms and 20 scalar tails. The phase grows from 568 B to 648 B with the same 112-byte frame and one 320-byte payload request.

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Trisolv, focused | Complete call | 0.869× | 0.790× | +9.95% |
| Trisolv, integration | Complete call | 1.000× | 0.853× | +17.26% |
| Trisolv, confirmation | Complete call | 0.874× | 0.863× | +1.34% |
| Optimization geometric mean | Complete call | 1.779× | 1.764× | +0.84% |
| Trisolv, focused | Compiled entry | 1.328× | 1.298× | +2.32% |
| Trisolv, integration | Compiled entry | 1.283× | 1.208× | +6.22% |
| Trisolv, confirmation | Compiled entry | 1.148× | 1.148× | +0.00% |
| Optimization geometric mean | Compiled entry | 1.765× | 1.761× | +0.22% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 5/15 | 4/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

The complete-call integration interval reaches +0.08% to +35.73%. The other complete-call intervals and all compiled-entry intervals include zero. Trisolv is the sole changed optimization Object. Cholesky's Object changes and passes qualification as a member of the frozen parity set. Only optimization programs were timed or used for selection.

All thirty original and decoded compacts pass strict C qualification and reproduce the preceding compiler's output bits. Trisolv and Cholesky also match on added checks for empty and partial prefixes, group boundaries, oversized and overflowing limits, aliased inputs, signed zeros, nonfinite values, and bounded allocation. Each timed stage uses 24 balanced observations per program per arm.
