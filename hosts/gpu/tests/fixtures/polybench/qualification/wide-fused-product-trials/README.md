# Wider ordered tiles for fused matrix products

The selected 2mm Object still has the fingerprint of the exact arithmetic profile that samples about 98% of compiled-entry execution in the product routine. These trials keep positive-zero initialization, original multiplication operands, per-cell addition order and source epilogues. Their fast paths depend on runtime matrix geometry and apply only within the automatically planned ordered product chain. The programs and strict C controls are unchanged.

The first trial passes groups of completed producer terms in registers. The private result bank retains the running sum between groups, and a final pass applies the pointwise epilogue. The second trial uses two rows and eight output columns per wide tile. It buffers the producer's row pair and stores each final output once with its epilogue.

| Reached instructions per 2mm call | Selected | Forwarded groups | Buffered row pairs |
|---|---:|---:|---:|
| Numerical data loads, including combined replicate loads | 8,472 | 5,136 | 5,424 |
| Numerical data stores | 336 | 768 | 336 |
| Integer multiplies | 2,496 | 40 | 392 |
| Integer comparisons | 1,928 | 735 | 324 |
| Combined replicate loads | 6,624 | 0 | 352 |
| Separate SIMD broadcasts | 2 | 1,346 | 1,570 |
| Vector multiplies and additions | 13,776 | 13,776 | 13,776 |
| Arithmetic function bytes | 1,956 | 3,064 | 1,868 |

No trial adds reached vector spills. Both trials preserve exact original and decoded results and error/status receipts for 636 targeted checks each across the affected chain and an unchanged product chain. Checks include full and partial tiles, narrow and oversized geometry, zero and odd reductions, signed zero, distinct signaling and quiet NaN payloads, bounded allocation, and denials. Only the 2mm Objects and workers changed.

### Same-address controls

The diagnostics relink each pair of exact arithmetic bodies at the same address with identical surrounding executable text. Each pair uses the ordinary timing boundaries and matches all observable output bits. The production comparisons remain the selection measurements.

| Candidate | Boundary | Selected body / C | Trial body / C | Speedup | Paired 95% interval |
|---|---|---:|---:|---:|---:|
| Forwarded groups | Complete call | 1.710× | 1.365× | +25.26% | −0.02% to +48.93% |
| Forwarded groups | Compiled entry | 1.667× | 2.115× | −21.18% | −27.62% to −11.90% |
| Buffered row pairs | Complete call | 1.556× | 1.589× | −2.03% | −12.14% to +18.17% |
| Buffered row pairs | Compiled entry | 1.714× | 1.898× | −9.68% | −19.77% to −2.20% |

The confirmed entry losses persist when the caller and arithmetic addresses match. The buffered schedule has a smaller entry deficit in its separate comparison and restores the original store count. The timing evidence supports keeping the selected compiler. Instruction scheduling effects remain unresolved. Timing was limited to the optimization set.

Selected compiler source commit `a8bf123d0b5b48f6abc9ff7ee5018be57d334a36`. Each component uses at least two independent 24-block confirmations with fresh strict C measurements. Targeted edge invocations compared original and decoded forms on variable geometry, exceptional terms, signed zero, bounded storage, and allocation denial. The scope audit qualified all 30 original and decoded programs per arm. Component timing covered changed optimization actors.

| Candidate | Program | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval | Candidate/C 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Forward producer groups through registers | 2mm | Complete call | 1.515× | 1.424× | +6.41% | -4.83% to +21.39% | 1.265× to 1.537× |
| Forward producer groups through registers | 2mm | Compiled entry | 1.719× | 2.086× | -17.56% | -22.57% to -13.09% | 1.989× to 2.218× |
| Buffer two rows and use eight-column dot tiles | 2mm | Complete call | 1.392× | 1.528× | -8.94% | -14.33% to +8.66% | 1.370× to 1.646× |
| Buffer two rows and use eight-column dot tiles | 2mm | Compiled entry | 1.614× | 1.650× | -2.14% | -9.09% to +6.68% | 1.546× to 1.803× |

Run `python3 verify.py` to check the preserved artifacts and recompute the intervals.
