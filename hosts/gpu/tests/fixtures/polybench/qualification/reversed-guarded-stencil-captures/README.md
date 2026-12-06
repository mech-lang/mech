# Admit read-only stencil captures into fixed rows

Fixed rectangular maps can use a read-only capture in a boundary path. The compiler validates the capture's current geometry and checks its span against the unpublished destination before selecting the fixed-window schedule. A dynamic boundary index retains the source bounds check.

FDTD 2D's first field update now emits straight-line SIMD for each of its 380 interior rows. The generated loop removes the 5,700 packed-pair dispatches in that map. Its phase shrinks from 4,008 B to 3,656 B and its frame from 832 B to 128 B. The strict C tile uses paired loads and stores with the same ordered arithmetic. [Executed work](executed-work.json) · [Previous profile](previous-profile.json) · [Current profile](current-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| FDTD 2D, focused | Complete call | 2.145× | 1.575× | +36.13% |
| FDTD 2D, confirmation | Complete call | 2.167× | 1.608× | +34.74% |
| FDTD 2D, first full suite | Complete call | 2.176× | 1.629× | +33.58% |
| FDTD 2D, full repeat | Complete call | 2.200× | 1.633× | +34.70% |
| Optimization geometric mean, full repeat | Complete call | 1.219× | 1.200× | +1.55% |
| FDTD 2D, focused | Compiled entry | 2.152× | 1.610× | +33.66% |
| FDTD 2D, confirmation | Compiled entry | 2.118× | 1.567× | +35.20% |
| FDTD 2D, first full suite | Compiled entry | 2.145× | 1.598× | +34.22% |
| FDTD 2D, full repeat | Compiled entry | 2.144× | 1.631× | +31.49% |
| Optimization geometric mean, full repeat | Compiled entry | 1.163× | 1.133× | +2.60% |

All four FDTD 2D speedup intervals exclude zero on both clocks. FDTD 2D is the sole changed Object in the full suite. [Matched measurements](scores.json)

| Set | Complete-call wins | Compiled-entry wins | Wins on both |
|---|---:|---:|---:|
| Optimization, first full suite | 8/15 | 7/15 | 7/15 |
| Optimization, full repeat | 8/15 | 7/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 | 15/15 |

All 30 programs pass strict C qualification and match the preceding compiler's output bits in both source forms. Linked checks cover entering and skipping the phase, refused geometry, boundary-index failure, quiet and signaling NaNs, signed zeros and allocation limits. A separate 6-by-7 grid uses a 9-cell capture and exercises the same fixed-row proof in both forms. [Qualification](qualification.json) · [FDTD 2D phase checks](phase-edges.json) · [Alternate captured grid](alternate-captures.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)
