# Elide the leading product work when admitted operands prove its value

The initialized leading coefficient row is checked once, and each borrowed output-row pair checks its two first factors once. The exact all-positive-zero case needs no arithmetic for the first term. For nonnegative finite factors, the first rounded product already has the same representation as the original addition to positive zero, including after nonnegative underflow or overflow. Remaining inputs evaluate the original multiply and ordered addition. Every remaining reduction term and epilogue keeps its original operation order.

The admitted inputs in 2mm prove that the producer skips its first vector multiplication and addition in every output column. The consumer skips its initial addition. That removes 480 SIMD arithmetic instructions per call. The generated producer and consumer loops fit within individual executable pages at both boundaries. The retained machine-code profile places 96% of compiled-entry samples in those continuing product loops.

All 30 original and decoded programs qualified. The exact-shape witnesses matched 2,608 calls across two geometries, including signed zero, distinct nonfinite encodings, malformed shapes, and allocation refusal. At both measured boundaries, only the 2mm timing workers differ. Unchanged cases use the same executable for the two Mech arms.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.800× | 0.800× | 30/30 | 28/30 |
| Compiled entry | 0.826× | 0.823× | 29/30 | 29/30 |

| 2mm boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.784× | 0.778× | +0.79% | 0.738×–0.823× | -2.96% to +4.57% |
| Compiled entry | 0.975× | 1.000× | -2.44% | 0.967×–1.032× | -5.39% to +0.99% |

The accepted compiler keeps the prior ordered first-term lowering.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/guarded-product-seed --study guarded-product-seed
```
