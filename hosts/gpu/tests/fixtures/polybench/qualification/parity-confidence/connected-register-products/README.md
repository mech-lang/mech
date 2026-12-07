# Carry connected product rows in SIMD registers

The existing single-consumer row proof allows the compiler to forward two producer rows directly into the bounded ordered consumer. The target register budget includes the carried producer factors, output accumulators and temporaries. The staged implementation remains available for other admitted layouts. Product and epilogue operation order and the source resource charges are preserved.

For 2mm, the generated code removes 72 paired stores and 432 vector reloads per call at each boundary. That is 2,304 bytes written and 6,912 bytes read. At both boundaries the explicit frame decreases from 288 bytes to 16 bytes, and the continuing producer loop and consumer arithmetic counts agree. Both reached loops fit within individual executable pages.

All 30 original and decoded programs qualified. The exact-shape witnesses matched 2,608 calls across two geometries, including signed zero, distinct nonfinite encodings, malformed shapes, and allocation refusal. At both measured boundaries, only the 2mm timing workers differ. Unchanged cases use the same executable for the two Mech arms.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.799× | 0.803× | 29/30 | 29/30 |
| Compiled entry | 0.821× | 0.820× | 28/30 | 28/30 |

| 2mm boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.807× | 0.805× | +0.18% | 0.754×–0.847× | -3.81% to +4.98% |
| Compiled entry | 0.951× | 0.959× | -0.82% | 0.926×–1.001× | -4.08% to +3.12% |

The accepted compiler keeps the prior staged connection.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/connected-register-products --study connected-register-products
```
