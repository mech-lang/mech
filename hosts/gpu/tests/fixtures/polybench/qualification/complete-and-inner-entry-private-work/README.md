# PolyBench complete-call parity freeze

Compiler commit `90fdf7c56f5c760bf609f85114cf877cde7d5191` preserves the original program split and fixes the actors for the upcoming holdout run. The optimization estimates pool three fresh full A/B/strict C sweeps. An earlier sweep interrupted by Git background packing is kept outside the pool.

| Timing boundary | Previous Mech/C | Current Mech/C | Speedup | Current wins |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.8287× | 0.8234× | +0.64% | 15/15 |
| Compiled entry | 0.8688× | 0.8667× | +0.24% | 12/15 |

Gram–Schmidt and Deriche both have pooled complete-call intervals below parity. The Gram–Schmidt planner prepares the final matrix destination inside the complete-call timing and writes it without a heap allocation.
