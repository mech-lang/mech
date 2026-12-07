# Ordered row-lane product unrolling

The change expands exact row-lane reductions within a target instruction budget. It preserves the admitted strides, the positive-zero start, and the source order of each multiply and add.

Only 2mm changed its native Object. All 30 original and decoded fixtures passed output qualification. Another 2,608 calls matched the established witnesses across two geometries, signed zeros, nonfinite inputs and resource refusal. The comparison used the same physical executable path in both Mech arms for each of the other 29 programs.

One fixed comparison collected 144 matched baseline, candidate and C triples per benchmark and timing boundary. All planned samples contributed to the reported intervals.

| 2mm boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Compiled entry | 1.041× | 1.333× | −21.95% | 1.275×–1.393× |
| Complete call | 0.862× | 1.037× | −16.89% | 0.990×–1.089× |

The producer reduction loses its inner backedge. The borrowed entry grows from 1,904 to 5,552 bytes. The outer row-pair loop spans two 16 KiB executable pages in the candidate compiled-entry worker. The existing profile reaches both products, and the matched comparison establishes the slowdown. This comparison leaves the contribution of executable placement unresolved.

The pushed compiler retains the looped schedule.

Run the confidence report from the repository root.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/ordered-row-lane-unroll --study ordered-row-lane-unroll
```
