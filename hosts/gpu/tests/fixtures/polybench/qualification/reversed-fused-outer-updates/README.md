# Fuse connected outer-product updates

Consecutive single-term products and exact elementwise additions or subtractions can share one row-major SIMD pass. The compiler proves sole use, checks the current matrix and vector spans, and validates the original result shapes. A consumed transpose of a column vector keeps its physical order. Each product still adds its rounded term to positive zero, and the following update keeps its original operand order. Other product ranks and bounded workspaces execute the source allocation sequence.

GEMVER's two products and two combinations become one matrix pass. Over the recorded 40 by 40 rectangle, this removes 4,800 intermediate cell stores and their 4,800 matching reads. Payload requests fall from four to three, requested bytes from 26,240 to 13,440, and peak payload from 25,600 to 13,440 bytes. The entry grows from 19,752 to 21,744 bytes and its frame grows from 800 to 880 bytes. [Allocation and emitted work](executed-work.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| GEMVER, focused | Complete call | 3.660× | 2.750× | +33.10% |
| GEMVER, full suite | Complete call | 3.482× | 2.621× | +32.88% |
| GEMVER, confirmation | Complete call | 3.590× | 2.737× | +31.15% |
| Optimization geometric mean | Complete call | 1.746× | 1.734× | +0.72% |
| GEMVER, focused | Compiled entry | 3.420× | 2.355× | +45.24% |
| GEMVER, full suite | Compiled entry | 3.065× | 2.245× | +36.50% |
| GEMVER, confirmation | Compiled entry | 2.955× | 2.037× | +45.05% |
| Optimization geometric mean | Compiled entry | 1.743× | 1.686× | +3.38% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 4/15 | 4/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

GEMVER is the only changed Object. Its six measured speedup intervals and the aggregate compiled-entry speedup interval exclude zero. The complete-call aggregate interval includes zero. Every stage uses 24 balanced observations per program per arm. [Matched scores](scores.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

All 30 programs pass strict C qualification on original and decoded source and match the preceding compiler's recorded bits. Linked GEMVER checks cover empty and rectangular results, a sole row and column, valid alternate and mixed ranks, bad geometry in the second product, signed zeros, distinct NaNs, infinities, aliasing, cancellation and bounded denial. A three-product witness separately checks subtraction in both operand orders and transposed and already row-oriented right operands. [Program qualification](qualification.json) · [GEMVER edge checks](phase-edges.json) · [Three-product witness](subtraction-and-direct-row-witness.json)
