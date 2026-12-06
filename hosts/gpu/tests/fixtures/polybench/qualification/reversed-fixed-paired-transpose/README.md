# Tile fixed standalone transposes

A materialized transpose with proved even dimensions and admitted typed backing uses two-by-two SIMD tiles. Each tile uses two contiguous loads, two lane permutations, and two contiguous stores. This changes the traversal of the fresh output only. Other layouts and transpose views keep their existing paths.

ADI reaches three 20-by-20 transposes per time step. Across twenty steps the 24,000 scalar cell copies become 6,000 four-cell tiles. The generated Object contains three matching load, permutation, and store loops. Payload work remains 180 requests, 454,400 bytes requested, and 16,160 peak bytes. [Executed work](executed-work.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| ADI, focused | Complete call | 3.094× | 2.937× | +5.37% |
| ADI, confirmation | Complete call | 3.182× | 3.022× | +5.28% |
| ADI, integration | Complete call | 3.150× | 3.008× | +4.75% |
| Optimization geometric mean | Complete call | 1.362× | 1.347× | +1.12% |
| ADI, focused | Compiled entry | 3.098× | 2.983× | +3.87% |
| ADI, confirmation | Compiled entry | 3.169× | 2.990× | +5.97% |
| ADI, integration | Compiled entry | 3.150× | 2.978× | +5.76% |
| Optimization geometric mean | Compiled entry | 1.294× | 1.266× | +2.22% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 8/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

ADI is the sole changed optimization Object. The full-set intervals include zero on both clocks. Deriche is the sole changed parity holdout Object. Its output bits match, and timing remains frozen. [Matched measurements](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

All thirty programs pass strict C qualification and reproduce the preceding compiler's output bits in original and decoded form. Independent linked cases cover even rectangular shapes, an odd shape, a vector, alternate current extents, raw nonfinite bits, signed zero, and four allocation scopes. The ADI phase witness preserves output, continuation, and allocation results. [Qualification](qualification.json) · [Fixed transpose checks](transpose-edges.json) · [ADI phase checks](phase-edges.json)
