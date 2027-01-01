# Pair vector stencil loads and publication

The exact borrowed stencil reads and publishes adjacent interior packs in pairs. The result uses the original endpoint values already held for the recurrence. As a part of the initial seed admission, a four-lane unsigned maximum checks the high magnitude words. Values whose high words reach the bound still use their full encodings.

For Jacobi 1D the usual seed check executes 35 instructions where the retained compiler executes 64. Each entry reaches seven paired interior loads and seven paired interior stores in place of fourteen single loads and fourteen single stores. The same 28 packed multiplications and 56 packed additions execute per transition. Both numerical loops fit within an executable page.

All 30 original and decoded programs qualified. Four direct shapes passed 184 original and decoded calls, including values one encoding step below and above the bound, signed zeros, infinity, NaNs, and malformed or overlapping inputs. Two further shapes kept their existing ordinary entries. Only the Jacobi 1D timing workers differ in the fixed comparison. Every other program uses the same executable in both Mech arms.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.802× | 0.797× | 27/30 | 28/30 |
| Compiled entry | 0.821× | 0.821× | 28/30 | 29/30 |

| Jacobi 1D boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 1.008× | 0.903× | +11.67% | 0.800×–1.036× | -5.74% to +29.06% |
| Compiled entry | 0.924× | 0.909× | +1.74% | 0.870×–1.066× | -8.88% to +8.39% |

The accepted compiler keeps the existing stencil admission and publication.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/fused-stencil-seed-io --study fused-stencil-seed-io
```
