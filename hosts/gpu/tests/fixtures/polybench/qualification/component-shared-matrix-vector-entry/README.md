# Shared matrix-vector entry and output loops

The trials use unchanged benchmarks and the selected compiler from 9061bb3e1b. Each row pools four independent 24-block comparisons, with a fresh strict C measurement in every block. Complete calls include setup and cleanup. Compiled entry uses the prepared input boundary. The artifacts check source and decoded forms, signed zeros, distinct NaN payloads, geometry errors and bounded allocation failures.

| Trial | Case | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| One bias sweep | mvt | Complete call | 1.160× | 1.189× | -2.48% | -6.19% to +3.51% |
| One bias sweep | mvt | Compiled entry | 0.860× | 0.865× | -0.62% | -6.16% to +7.88% |
| Separate native entry | mvt | Complete call | 1.179× | 1.140× | +3.44% | -0.65% to +8.51% |
| Separate native entry | bicg | Complete call | 0.605× | 0.655× | -7.64% | -11.85% to -1.13% |
| Separate native entry | mvt | Compiled entry | 0.856× | 0.868× | -1.29% | -5.73% to +5.20% |
| Separate native entry | bicg | Compiled entry | 0.634× | 0.661× | -4.11% | -8.87% to +3.91% |
| Separate entry with admitted column extents | mvt | Complete call | 1.110× | 1.034× | +7.33% | +1.33% to +11.79% |
| Separate entry with admitted column extents | mvt | Compiled entry | 0.806× | 0.804× | +0.25% | -5.56% to +5.19% |

The fused postpass for equal-length results executes 47 integer comparisons across the call, down from 70. It retains all 1,600 vector multiplies, 1,640 vector additions, 1,040 numerical vector loads and 140 numerical vector stores. The paired timing intervals span zero.

The successful path reads the ordinary typed input packet directly. The checked source computation runs as a separate native function on refusal. Its resource obligations and output ownership are unchanged.

The source proof admits four independent column operands. MVT emits the same tested separate entry in both artifact forms, with 23 fewer integer stack stores and nine fewer integer stack loads. BiCG retains the accepted Object and both accepted timing workers. Four fresh scoped confirmations improve MVT complete calls from 1.110× to 1.034× C (+7.33%, paired interval +1.33% to +11.79%). Pooling with the four comparisons of the identical MVT actors from the broader trial gives 1.144× to 1.086× C (+5.37%, +1.76% to +8.64%).

The archived confirmation verifiers recompute the scores from the exact timing actors and process outputs.
