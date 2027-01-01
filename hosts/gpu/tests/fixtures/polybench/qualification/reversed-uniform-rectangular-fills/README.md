# Fill proved uniform rectangles directly

A fixed rectangular map whose complete cell expression is one literal uses a linear vector fill. The existing range admission and allocation supply its private backing. The loop covers eight packed stores per backedge and emits the exact tail from the proved cell count.

ADI reaches forty 20-by-20 scratch initializers. The emitted fill loops write twenty-five 128-byte blocks per initializer. The native entry contains two such loops. The checked phase witnesses agree on allocation behavior and output words. [Executed work](executed-work.json) · [Mech profiles before](previous-profile.json) and [after](current-profile.json) · [Byte-matched strict C kernel profile](strict-c-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| ADI, focused | Complete call | 2.986× | 2.823× | +5.76% |
| ADI, confirmation | Complete call | 2.953× | 2.821× | +4.66% |
| ADI, integration | Complete call | 2.969× | 2.799× | +6.09% |
| Optimization geometric mean | Complete call | 1.318× | 1.296× | +1.71% |
| ADI, focused | Compiled entry | 2.986× | 2.942× | +1.49% |
| ADI, confirmation | Compiled entry | 3.013× | 2.843× | +5.97% |
| ADI, integration | Compiled entry | 2.934× | 2.799× | +4.84% |
| Optimization geometric mean | Compiled entry | 1.250× | 1.225× | +2.05% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 8/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

ADI is the sole changed Object. Both measured full-suite ADI improvements exclude zero. Both full-set intervals include zero. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

All thirty programs pass strict C qualification and reproduce the preceding compiler's output bits in original and decoded form. The linked 3-by-7, 19-by-5 and 12-by-10 witnesses exercise fixed tails, repeated cache-line blocks, raw signed-zero words, and bounded allocation denial. [Qualification](qualification.json) · [Uniform fill checks](uniform-edges.json) · [ADI phase checks](phase-edges.json)
