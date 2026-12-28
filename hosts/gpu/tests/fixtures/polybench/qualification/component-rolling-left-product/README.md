# Rolling private left producer

The automatic product graph proves two independent private producers, one sole-use packed left operand, and disjoint checked storage. The right producer finishes once. Each four-row left band immediately feeds its consumer. The original positive-zero seed, operand order, rounded multiplies and additions, shape checks, capacity admission and failure behavior are retained.

The physically distinct stack addresses written drop from 6,112 to 4,384 bytes. Both bodies execute 7,184 numerical reads, 678 matrix stores and 10,800 vector multiplies and additions each. The 8,256-byte arithmetic frame grows to 8,288 bytes, while 16 code bytes and eight reached integer multiplies disappear. The compact runtime is shared across both arms.

The source and decoded edge workers match 1,392 invocations across the ordinary, bounded, and denied heaps. Six other focused Objects and executable pairs are byte-identical in both forms.

| Comparison | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| screen | Complete call | 0.990× | 1.044× | -5.17% | -14.10% to +9.34% |
| screen | Compiled entry | 1.248× | 1.752× | -28.75% | -39.86% to -22.26% |
| confirm | Complete call | 1.084× | 1.036× | +4.63% | -8.53% to +19.99% |
| confirm | Compiled entry | 1.246× | 2.064× | -39.62% | -52.72% to -29.59% |

The production arithmetic starts at the same address across arms at both boundaries. The linked executable instructions outside the packed body match. The complete-call intervals include zero and both compiled-entry comparisons show a regression. The selected compiler keeps the prior product schedule.

A separate diagnostic varies the sweep before the Mech prepared call. Its Mech workers share a second linked address and identical surrounding instructions. The strict C worker keeps its usual preparation. Each paired interval describes the two Mech entries. All four intervals include zero. The diagnostic leaves the cause of the production slowdown unresolved.

| Mech cache sweep | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | ---: | ---: | ---: | ---: |
| 0 bytes | 1.452× | 1.572× | -7.68% | -23.63% to +18.03% |
| 65,536 bytes | 1.301× | 1.527× | -14.78% | -29.63% to +10.91% |
| 1,048,576 bytes | 1.364× | 1.512× | -9.75% | -29.95% to +37.66% |
| 33,556,480 bytes | 2.256× | 2.600× | -13.23% | -26.38% to +12.29% |

Run `python3 measurements/verify.py` to reconstruct the production measurements from the archived workers and process observations.
