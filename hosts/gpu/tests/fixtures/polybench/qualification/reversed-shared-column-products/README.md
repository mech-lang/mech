# Switched optimization set and shared-column products

The [switched split](../../optimization-protocol-reversed.json) starts from the [dual-parity compiler](../complete-and-compiled-entry-parity/README.md). Its first fresh comparison used identical released Mech actors twice and timed strict C anew on the 15 new optimization cases. The switched set started at 0/15 on each clock. No parity-holdout timings were collected.

Two ordered products read the same borrowed column and feed one pointwise result. The compiler now keeps both accumulators and their scalar epilogue in one output-cell loop. GESUMMV uses one 240-byte request in place of five requests totaling 1,200 bytes. Each dot retains its positive-zero start and original term order. The compact source path handles differing geometry, bounded backing and allocation failure.

## Fresh matched integration

| Scope | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| GESUMMV | Complete call | 1.774× | 0.720× | +146.47% |
| Optimization geometric mean | Complete call | 5.550× | 5.193× | +6.87% |
| GESUMMV | Compiled entry | 2.315× | 1.059× | +118.53% |
| Optimization geometric mean | Compiled entry | 5.467× | 5.207× | +4.99% |

The optimization set reaches 1/15 on complete calls and 0/15 on compiled entry. GESUMMV is the only changed Object among the fifteen measured cases. Both forms of all thirty programs matched the previous compiler's checked live-out bits. Eighteen inputs under each of three heap configurations matched in both forms, including alternate geometry, nonfinite values, signed zero and denied allocations.

Each timing stage uses 24 balanced triples. Its plan pins the actors and schedule. Decompress `observations.jsonl.gz` alongside `result.json` in a scratch copy to recompute the reported ratios with `rows` from `scripts/report-polybench-boundaries.py`.
