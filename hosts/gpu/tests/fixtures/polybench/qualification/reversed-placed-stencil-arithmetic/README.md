# Keep independent stencil arithmetic grouped

The split-lane emitter computes groups of four packs in the proved finite window. Each producer group reads its old neighbors before the consumer group advances the private register bank. The next group starts at the first untouched input pack. Each output retains its source arithmetic and the two banks retain their own boundary values.

The compiler uses the existing Cranelift placement hook to keep independent arithmetic operations together. Emitting cells in groups without that placement produced byte-identical Objects and workers. With placement, adjacent arithmetic instructions that read the preceding instruction's result fell from 59 to 5. The selected body retains 56 paired additions, 28 paired multiplies, no spills and a 240-byte phase frame. [Executed work](executed-work.json) · [Previous code](previous-phase.s.txt) · [Current code](current-phase.s.txt) · [Previous profile](previous-profile.json) · [Current profile](current-profile.json)

| Run | Boundary | Previous / C | Current / C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 2.2257× | 2.0905× | +6.47% |
| Focused | Compiled entry | 1.7496× | 1.6676× | +4.92% |
| Confirmation | Complete call | 2.1660× | 1.8750× | +15.52% |
| Confirmation | Compiled entry | 1.4073× | 1.5894× | -11.45% |
| Precision 1 | Complete call | 2.0840× | 1.7500× | +19.09% |
| Precision 1 | Compiled entry | 1.6781× | 1.4527× | +15.52% |
| Precision 2 | Complete call | 2.0817× | 1.9222× | +8.30% |
| Precision 2 | Compiled entry | 1.5447× | 1.7725× | -12.85% |
| Precision 3 | Complete call | 2.2070× | 1.9990× | +10.41% |
| Precision 3 | Compiled entry | 1.8179× | 1.5451× | +17.66% |
| Precision 4 | Complete call | 2.2596× | 2.0407× | +10.73% |
| Precision 4 | Compiled entry | 1.5003× | 1.5844× | -5.30% |
| Integration | Complete call | 2.0995× | 2.2962× | -8.56% |
| Integration | Compiled entry | 1.4496× | 1.6990× | -14.68% |
| Integration repeat | Complete call | 3.3328× | 3.0000× | +11.09% |
| Integration repeat | Compiled entry | 1.5488× | 1.5992× | -3.15% |
| Pooled | Complete call | 2.2798× | 2.0946× | +8.84% |
| Pooled | Compiled entry | 1.5813× | 1.6111× | -1.85% |

Each fresh match measures both compilers and strict C. Pooled ratios give all eight matches equal weight. The 95% matched-triple intervals are +0.61% to +15.66% for complete calls and -6.73% to +4.42% for compiled entry. [Pooled ratios](pooled-jacobi.json) · [Matched results](scores.json)

The complete-call median improved in 7 of eight matches. The cold compiled-entry effect remains inconclusive. A separate diagnostic measured the same Objects with warm prepared inputs and many invocations per actor. Its previous/current ratio was 1.0115× across 24 counterbalanced pairs. The suite table uses the ordinary cold actor. [Warm-entry diagnostic](warm-entry-diagnostic.json)

| Suite | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 0.9917× | 0.9252× | 10/15 | 10/15 | 8/15 |
| Optimization, full repeat | 1.0154× | 0.9159× | 11/15 | 10/15 | 9/15 |
| Parity holdout, frozen baseline | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

Only the Jacobi 1D Object and workers change in the full comparisons. [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 3.0000× | 1.5992× |
| gemver | 1.5477× | 0.9999× |
| adi | 1.3817× | 1.4112× |
| jacobi-2d | 1.1176× | 1.0109× |
| fdtd-2d | 0.9970× | 0.9611× |
| floyd-warshall | 0.9451× | 0.9436× |
| ludcmp | 0.9297× | 1.0018× |
| heat-3d | 0.9245× | 0.8670× |
| symm | 0.9092× | 0.8482× |
| syr2k | 0.9018× | 0.8264× |
| trisolv | 0.8616× | 1.0417× |
| syrk | 0.8300× | 0.5384× |
| trmm | 0.7971× | 0.6000× |
| lu | 0.6947× | 0.6895× |
| gesummv | 0.6669× | 0.9163× |

All 30 programs match strict C and the previous output bits in original and decoded form. Linked checks cover zero and multiple sweeps, signed zeros, NaNs, overflow, aliases, shape mismatch and bounded denial. Ten independent row and column stencil programs cover different coefficients, lengths, counter strides, repeated consumers and the magnitude limit. [Full qualification](qualification.json) · [Phase checks](phase-edges.json) · [Alternate stencils](alternate-stencils.json)
