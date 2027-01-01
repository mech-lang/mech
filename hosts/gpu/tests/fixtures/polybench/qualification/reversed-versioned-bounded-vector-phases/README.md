# Version private vector maps on a proved magnitude bound

The compiler derives an invariant for closed private F64 vector phases. It proves that all map reads refer to initialized private banks and that every reached map preserves the input magnitude bound. It checks the staged values once at entry and selects the ordered fixed-window body before arithmetic. Values outside the bound continue through the existing checked body. The operations and their order stay the same.

Jacobi 1D scans 30 packed pairs once. Across 40 half-steps it skips 1,680 packed exponent-mask, compare, and combine instructions. Both guarded bodies retain their per-result validation. The versioned phase keeps the 160-byte frame and has no vector stack accesses. [Executed work](executed-work.json) · [Previous entry profile](previous-profile.json) · [Current entry profile](current-profile.json) · [Byte-matched strict C diagnostic](strict-c-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Jacobi 1D, focused | Complete call | 3.762× | 3.525× | +6.74% |
| Jacobi 1D, confirmation | Complete call | 3.180× | 2.726× | +16.64% |
| Jacobi 1D, first full suite | Complete call | 3.139× | 2.865× | +9.57% |
| Jacobi 1D, full repeat | Complete call | 3.094× | 2.728× | +13.41% |
| Optimization geometric mean, full repeat | Complete call | 1.249× | 1.236× | +1.03% |
| Jacobi 1D, focused | Compiled entry | 2.318× | 2.045× | +13.33% |
| Jacobi 1D, confirmation | Compiled entry | 2.125× | 2.209× | −3.80% |
| Jacobi 1D, first full suite | Compiled entry | 2.185× | 2.094× | +4.33% |
| Jacobi 1D, full repeat | Compiled entry | 2.223× | 1.996× | +11.35% |
| Optimization geometric mean, full repeat | Compiled entry | 1.168× | 1.149× | +1.60% |

The confirmation and full-repeat complete-call speedup intervals exclude zero. The compiled-entry intervals and both aggregate intervals in the repeat include zero. Jacobi 1D is the sole changed Object. GEMVER's byte-identical compiled entry crossed below strict C in the repeat. [Matched measurements](scores.json)

| Set | Complete-call wins | Compiled-entry wins | Wins on both |
|---|---:|---:|---:|
| Optimization, first full suite | 8/15 | 7/15 | 7/15 |
| Optimization, full repeat | 8/15 | 8/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 | 15/15 |

All 30 programs qualify against strict C and match the preceding output bits in original and decoded form. Independent odd and even vector examples exercise the threshold, inputs beyond the threshold, actual overflow, NaN payloads, signed zero, and heap limits. [Qualification](qualification.json) · [Vector checks](bounded-vector-edges.json) · [Phase checks](phase-edges.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)
