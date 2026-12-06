# Derive staged stencil windows from literal boundaries

The compiler resolves literal coordinate conditions for a fixed private rectangle and coalesces equal affine paths into windows. It enters those windows directly after the existing shape and owner proofs. Guarded captured boundaries retain their runtime comparison. Failed window or arithmetic checks retain the existing private phase replay.

Two FDTD 2D updates now use this path. The first field updates a 20 by 29 window, and the magnetic field updates a 19 by 29 window. These windows retain the original term order, result checks and stores. Hoisting address and constant setup reduces the first field's paired body from 22 to 15 instructions through the result mask update, before the backedge. Its 5,600 pairs execute on the recorded input. The phase shrinks from 2,784 to 2,352 bytes. Both builds use an 832-byte private frame and three payload requests totaling 14,400 bytes. [Ordinary Object evidence](executed-work.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| FDTD 2D, focused | Complete call | 3.154× | 2.686× | +17.44% |
| FDTD 2D, full suite | Complete call | 3.130× | 2.627× | +19.15% |
| FDTD 2D, confirmation | Complete call | 3.151× | 2.676× | +17.78% |
| Optimization geometric mean | Complete call | 1.773× | 1.739× | +1.95% |
| FDTD 2D, focused | Compiled entry | 3.173× | 2.663× | +19.12% |
| FDTD 2D, full suite | Compiled entry | 3.159× | 2.729× | +15.76% |
| FDTD 2D, confirmation | Compiled entry | 3.169× | 2.631× | +20.43% |
| Optimization geometric mean | Compiled entry | 1.766× | 1.747× | +1.10% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, fresh full suite | 4/15 | 4/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 |

FDTD 2D is the only changed Object. All six measured FDTD 2D speedup intervals exclude zero. Aggregate intervals include zero. SYRK's identically linked complete-call workers measured 1.024× and 1.020× in this comparison, following its 0.992× in the preceding published run. The parity holdout stayed frozen. [Full timing scores](scores.json) · [Frozen reference](../complete-and-compiled-entry-parity/README.md)

All 30 programs pass strict C qualification in original and decoded form and match the preceding compiler's output bits. FDTD 2D linked checks cover zero, single and odd step counts, boundary-index failure, signed zeros, quiet and signaling NaNs, cancellation, aliases, changed geometry and allocation limits. Each timed stage uses 24 balanced observations per program per arm. [All-program qualification](qualification.json) · [Linked edge checks](phase-edges.json)
