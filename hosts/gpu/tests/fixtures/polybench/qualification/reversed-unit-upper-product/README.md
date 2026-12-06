# Fuse closed unit upper products

The compact compiler proves a one-based rectangle that returns literal positive zero below the diagonal, literal one on the diagonal, and a direct or transposed matrix read above the diagonal. A closed consumer can multiply that triangle by a right matrix and immediately scale the result. Current geometry, ownership, and the declared matrix row constraint gate the transformation. The proof machinery for the enclosing rectangle is shared with selected Gram products.

A finite right operand makes the omitted leading zero terms leave the positive-zero seed intact. The emitted dot retains the diagonal operation, the original accumulation order, and the original order of operands in the final scale. For a guarded output width, finite unscaled first-row dots establish right-operand finiteness. The kernel writes that checked row directly into its private result and shares right loads across pairs of subsequent output rows. If the check fails, the compiler frees the private attempt before running the ordinary checked compact path. Bounded workspaces keep the source allocation sequence. Dynamic widths use a finite-span check.

TRMM removes a 400-cell intermediate and 5,700 of 12,000 ordered dot terms. Allocation requests fall from two to one and peak payload falls from 8,000 to 4,800 bytes. The final implementation removes a separate native call and a 240-byte first-row copy from the scratch-row trial, which won on complete calls and regressed on compiled entry. [Executed work](executed-work.json) · [Scratch-row trial](scratch-row-trial.json) · [Previous warm profile](previous-profile.json) · [Current warm profile](current-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| TRMM, focused | Complete call | 1.733× | 0.882× | +96.55% |
| TRMM, full suite | Complete call | 1.664× | 0.725× | +129.48% |
| TRMM, confirmation | Complete call | 1.676× | 0.820× | +104.38% |
| Optimization geometric mean | Complete call | 1.610× | 1.526× | +5.48% |
| TRMM, focused | Compiled entry | 1.313× | 0.589× | +122.92% |
| TRMM, full suite | Compiled entry | 1.236× | 0.536× | +130.49% |
| TRMM, confirmation | Compiled entry | 1.201× | 0.591× | +103.07% |
| Optimization geometric mean | Compiled entry | 1.560× | 1.510× | +3.30% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 7/15 | 6/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

All three TRMM comparisons and both full-set speedup intervals exclude zero. The other 14 optimization timing workers are byte-identical in the matched comparison. The parity holdout retains its frozen timing reference. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

All 30 programs passed strict C qualification and matched the previous compiler's output bits in original and decoded Objects. Only TRMM changed Objects. Linked checks cover 22 cases per form in four heap modes, including signed zeros, subnormals, NaN payloads, aliases, bad geometry, allocation denial, and overflowing ordered dots. The odd-width witness checks release after a late nonfinite value, and the escaping-triangle witness checks that the compiler keeps the materialization when it is returned. [Qualification](qualification.json) · [TRMM edge checks](phase-edges.json) · [Independent witnesses](independent-witnesses.json)
