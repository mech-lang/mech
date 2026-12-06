# Borrow the vector stencil seeds

The compiler recognizes two alternating F64 stencil maps with unchanged endpoints and an interior that reads only the preceding map. Exact geometry, immutable selectors and the existing closed-phase magnitude proof admit the streamed SIMD body. The first map reads the original returned vector and needs only the two endpoints of the other seed. The original tagged traversal still determines the number and order of sweeps.

The only owned result is empty until successful completion. Its interior is written directly from the SIMD bank and its endpoint bits come from the original vector, including the zero-step exit. A missed shape, selector or magnitude guard leaves the input loans intact and uses the existing checked compact replay. A miss after allocation releases the provisional result before replay. Bounded storage retains the source allocation and failure path.

| Jacobi 1D work | Previous | Current |
|---|---:|---:|
| Copied seed bytes | 480 | 0 |
| Seed copy vector loads | 30 | 0 |
| Seed copy vector stores | 30 | 0 |
| Entry code bytes | 928 | 680 |
| Entry stack bytes | 464 | 240 |
| Numerical phase code bytes | 5,352 | 976 |
| Numerical phase stack bytes | 256 | 128 |
| Logical payload requests | 1 | 1 |

The strict C kernel updates its two existing banks. This change removes Mech's extra seed stores and sends rejected inputs to the independently emitted replay. [Object evidence](stencil-work.json)

## Fresh matched Jacobi 1D comparisons

| Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval |
|---|---:|---:|---:|---:|
| Complete call | 1.8107× | 1.5073× | +20.13% | +9.37% to +30.09% |
| Compiled entry | 0.9727× | 1.0237× | -4.98% | -11.24% to +6.94% |

The pooled estimate gives equal weight to each fresh matched comparison. Complete calls improved in all four comparisons. The interval for compiled entry includes both a speedup and a slowdown, and the repeat ratio was 1.000048× C before rounding. [Pooled timings](pooled-jacobi.json) · [Matched results](scores.json)

| Full optimization run | Arm | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---|---:|---:|---:|---:|---:|
| First | Previous | 0.9262× | 0.8554× | 12/15 | 14/15 | 12/15 |
| First | Current | 0.9261× | 0.8639× | 12/15 | 12/15 | 11/15 |
| Repeat | Previous | 0.9167× | 0.8428× | 12/15 | 13/15 | 11/15 |
| Repeat | Current | 0.9205× | 0.8651× | 11/15 | 12/15 | 10/15 |

Jacobi 1D is the sole changed Object and timing worker. The frozen December 5 parity holdout remains the reference, with 15/15 on both clocks. [Frozen holdout](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

### Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 1.4502× | 1.00005× |
| adi | 1.2864× | 1.2929× |
| gemver | 1.1254× | 0.7864× |
| fdtd-2d | 1.0183× | 0.9878× |
| jacobi-2d | 0.9554× | 0.8965× |
| floyd-warshall | 0.9539× | 0.9540× |
| syr2k | 0.9362× | 0.8328× |
| symm | 0.8989× | 0.9316× |
| ludcmp | 0.8930× | 1.0201× |
| trmm | 0.8771× | 0.6000× |
| heat-3d | 0.8729× | 0.8658× |
| syrk | 0.7890× | 0.6142× |
| trisolv | 0.7713× | 0.9616× |
| lu | 0.6956× | 0.6787× |
| gesummv | 0.6078× | 0.8038× |

All 30 programs pass strict-C qualification and reproduce the previous Mech bits in original and decoded form. Linked checks cover an empty traversal, signed zeros, nonfinite inputs, changed bounds, aliases and allocation denial. Independent row and column shapes also use the borrowed path. Their unused temporary seed interiors can contain nonfinite bits, while a repeated-consumer schedule stays on the ordinary path. [Qualification](qualification.json) · [Linked checks](phase-edges.json) · [Independent vectors](alternate-vectors.json)
