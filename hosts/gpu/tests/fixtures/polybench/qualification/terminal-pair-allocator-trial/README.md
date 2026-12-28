# Terminal output pair through a distinct allocator entry

The complete-call host consumes both output views and closes the heap once. The reached cleanup replaces two explicit owner releases and two ordinary discards with one checked retirement, with the allocation and numerical counts preserved. This version also introduces a tail branch from the new allocator symbol to the ordinary allocator.

| Program | Boundary | Previous / C | Trial / C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| mvt | Complete call | 1.053× | 1.019× | +3.35% | -1.90% to +10.01% |
| mvt | Compiled entry | 0.865× | 0.857× | +0.85% | -2.98% to +7.02% |
| bicg | Complete call | 0.626× | 0.578× | +8.45% | +2.43% to +14.96% |
| bicg | Compiled entry | 0.627× | 0.675× | -7.03% | -12.23% to -0.89% |

The complete-call BiCG gain is supported. The compiled entry slows down for BiCG, and the MVT estimate remains inconclusive. The follow-up separates the terminal lifetime from the allocator call.
