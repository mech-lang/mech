# Group the seed magnitude checks for a proved stencil

A four-lane unsigned maximum checks the high magnitude words of four seed cells at once. Values whose high words reach the bound use the exact full-encoding comparison. This retains the inclusive magnitude check and the original stencil recurrence.

At both boundaries, the usual magnitude check executes 35 instructions for Jacobi 1D. The retained compiler executes 64. The same 28 packed multiplications and 56 packed additions execute at each transition in both arms. Both reached numerical loops fit within one executable page.

All 30 original and decoded programs qualified. Four direct shapes passed 184 original and decoded calls, including values one encoding step below and above the bound, signed zeros, infinity, NaNs, and malformed or overlapping inputs. Two further shapes kept their existing ordinary entries. Only the Jacobi 1D timing workers differ in the fixed comparison. Every other program uses the same executable in both Mech arms.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.803× | 0.803× | 29/30 | 29/30 |
| Compiled entry | 0.825× | 0.823× | 27/30 | 27/30 |

| Jacobi 1D boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.934× | 0.910× | +2.60% | 0.800×–1.055× | -10.48% to +15.13% |
| Compiled entry | 0.927× | 0.894× | +3.75% | 0.855×–1.044× | -5.37% to +11.05% |

The accepted compiler keeps the existing seed admission.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/packed-stencil-magnitude --study packed-stencil-magnitude
```
