# Reuse loaded stencil seeds for magnitude admission

Previous compiler `aad5ecc6c2d09b396566fc5da78c8f6c860c475e`. Bounded alternating vector phases with split SIMD lanes check magnitudes using the actual loaded register seeds and the two packed boundary pairs. Admission uses the existing inclusive bound and checked compact replay. The two source buffers stay borrowed and immutable throughout the recurrence. The generated code retains their boundary pairs through every sweep.

For the recorded Jacobi 1D input, the reached entry executes 113 → 20 payload loads across seed admission, the 20 sweeps and final publication. The 15-iteration admission scan and all four endpoint packing instructions per sweep disappear. Each sweep still executes 56 ordered packed additions and 28 packed multiplies. The entry grows from 1,420 to 1,528 code bytes and uses the same 304-byte stack frame. [Machine work](stencil-machine-work.json)

| Jacobi 1D | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.2676× | 1.1112× | +14.08% | +1.19% to +21.33% |
| Compiled entry | 0.8933× | 0.8891× | +0.47% | -11.77% to +4.35% |

The pooled estimate weights four fresh matched sweeps equally. Jacobi 1D improved on complete calls in all four sweeps and stayed below C on compiled entry in each. Its complete-call ratio crossed parity in one focused sweep. [Pooled comparisons](pooled.json)

| Optimization set | Previous complete / C | Current complete / C | Previous entry / C | Current entry / C | Complete-call wins, previous → current | Entry wins, previous → current |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| First full match | 0.8862× | 0.8924× | 0.8528× | 0.8363× | 11/15 → 11/15 | 14/15 → 14/15 |
| Second full match | 0.8902× | 0.9039× | 0.8448× | 0.8551× | 11/15 → 11/15 | 12/15 → 13/15 |

Jacobi 1D is the only program with a changed Object or linked timing worker. The other programs' timing differences came from fresh observations of byte-identical workers. [Timing plans](integration-repeat/plan.json) · [Full scores](scores.json)

| Latest full match | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| jacobi-1d | 1.2986× | 0.8993× |
| gemver | 1.0726× | 0.7009× |
| adi | 1.0422× | 1.0219× |
| jacobi-2d | 1.0001× | 0.8780× |
| fdtd-2d | 0.9940× | 0.9821× |
| syr2k | 0.9525× | 0.8277× |
| floyd-warshall | 0.9449× | 0.9508× |
| symm | 0.9356× | 0.8978× |
| ludcmp | 0.9192× | 1.0161× |
| heat-3d | 0.8825× | 0.8544× |
| syrk | 0.8785× | 0.6730× |
| trmm | 0.8243× | 0.6581× |
| trisolv | 0.7637× | 0.9608× |
| lu | 0.6685× | 0.7026× |
| gesummv | 0.6029× | 0.9388× |

All 30 programs pass strict C and match the prior output bits in original and decoded form. Linked witnesses cover fixed and changed selectors, varied sweep counts, aliases, allocation denial, signed zero, NaNs, overflow, and the exact magnitude bound and its next representable value. Alternate row and column geometries check the same arithmetic against an independent reference. [Qualification](qualification.json) · [Boundary checks](phase-edges.json) · [Independent stencils](alternate-vectors.json)

The frozen December 5 parity holdout reference is 15/15 below C at each boundary. [Frozen result](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)
