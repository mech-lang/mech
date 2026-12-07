# Caller-provided output for shared matrix-vector products

The compiler proves both borrowed product results are terminal, have exact guarded shapes, and overwrite their entire payloads. A second entry uses the existing compact caller-output ABI with typed F64 loans. It checks the destination's capacity, alignment, address span, and disjointness from the input slices and descriptor packet before writing. It preserves the original arithmetic order, bias placement, and output field order.

The reached complete-call path binds the arguments and reserves its final output in the timed call. The generated entry writes directly to this output. Its native body has no calls and removes the owned pair reservation, both owner records, result descriptor stores, and heap teardown. The same ordinary entry remains available for callers who need owned results. Both compiler arms use the same linked host source. The timing executables for the other 29 programs are byte-identical at both boundaries. The added export relinks MVT. Its existing compiled entry differs only at the relocated allocator address.

The baseline profiling markers isolate the allocation and cleanup and also introduce overhead. Their elapsed slices identify the work that the new entry removes. The recorded performance comparison below uses the uninstrumented executables.

All 30 original and decoded programs qualified. The destination witness ran 368 checked calls across two geometries and both forms. It checks bitwise agreement with the ordinary path, reversed output order, signed zero and nonfinite payloads, refusals without writes, and successful retry. The ordinary paths matched 1,704 further bounded and unbounded calls.

One fixed comparison used 144 matched timing triples per benchmark and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.808× | 0.802× | 28/30 | 30/30 |
| Compiled entry | 0.824× | 0.825× | 28/30 | 29/30 |

| MVT complete call | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Caller-provided results | 1.046× | 0.856× | +22.19% | 0.811×–0.918× | +13.80% to +29.03% |

Compiler commit `5c31ef2545ef44af5c9a66de96e7a1f5c1843e0f` retains the entry.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/shared-matrix-vector-caller-output --study shared-matrix-vector-caller-output
python3 hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/shared-matrix-vector-caller-output/verify-destination.py /path/to/polybench_qualification /tmp/destination-witnesses
```
