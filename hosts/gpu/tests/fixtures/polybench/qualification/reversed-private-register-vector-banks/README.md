# Keep private fixed vector ranges in registers

A finite private phase can keep one unreturned vector range in SIMD registers through its writer and reader. The compiler requires one writer for that range, an exact fixed window in each map, and confines payload reads to those maps. It checks the immutable selector values at phase entry. The register homes start from the staged input values, and skipped identity cells retain their staged memory. The checked body handles declined inputs and preserves source errors and allocation behavior.

Jacobi 1D reaches twenty producer and consumer pairs. The producer retains its fourteen results per sweep in registers and removes 280 intermediate stores across a call. The consumer replaces its 580 packed intermediate payload loads with register values and two scalar boundary loads per sweep. The generated loop still spills one vector pair at the backedge. Ordered arithmetic and the fourteen final stores per sweep are unchanged. [Machine-code evidence](executed-work.json) · [Previous profile](previous-profile.json) · [Current profile](current-profile.json)

| Run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Jacobi 1D, focused | Complete call | 2.774× | 2.502× | +10.86% |
| Jacobi 1D, confirmation | Complete call | 2.609× | 2.523× | +3.39% |
| Jacobi 1D, first full suite | Complete call | 3.147× | 3.049× | +3.22% |
| Jacobi 1D, full repeat | Complete call | 3.993× | 4.139× | −3.52% |
| Optimization geometric mean, full repeat | Complete call | 1.249× | 1.278× | −2.26% |
| Jacobi 1D, focused | Compiled entry | 1.955× | 1.456× | +34.26% |
| Jacobi 1D, confirmation | Compiled entry | 2.000× | 1.827× | +9.49% |
| Jacobi 1D, first full suite | Compiled entry | 2.095× | 1.905× | +9.96% |
| Jacobi 1D, full repeat | Compiled entry | 2.143× | 1.714× | +25.00% |
| Optimization geometric mean, full repeat | Compiled entry | 1.160× | 1.171× | −0.93% |

Jacobi 1D's compiled-entry intervals exclude zero in the focused run and full repeat. All complete-call intervals and both aggregate intervals in the repeat include zero. Jacobi 1D is the sole changed Object. The standalone packing trials traded overlapping loads for register extracts and produced inconclusive compiled-entry results. [Matched measurements](scores.json) · [Packing comparisons](packing-trials.json)

| Set | Complete-call wins | Compiled-entry wins | Wins on both |
|---|---:|---:|---:|
| Optimization, first full suite | 8/15 | 7/15 | 7/15 |
| Optimization, full repeat | 8/15 | 7/15 | 7/15 |
| Parity holdout, frozen reference | 15/15 | 15/15 | 15/15 |

All thirty programs qualify against strict C and match the preceding output bits in original and decoded form. Separate row- and column-vector checks cover other shapes, signed zeros, exact magnitude limits, overflow, nonfinite values and bounded heap refusal. The timed comparisons cover the current optimization set. [Qualification](qualification.json) · [Vector checks](bounded-vector-edges.json) · [Jacobi phase checks](phase-edges.json) · [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)
