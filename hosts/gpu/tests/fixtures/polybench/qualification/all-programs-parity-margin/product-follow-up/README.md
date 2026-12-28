# 2mm ordered product scheduling

Both schedules preserve the original ordered products and the thin-host timing boundaries. Each was compared with the pushed compiler and the same strict C workers in five fresh sweeps. All 2,608 checks for each schedule passed across two geometries, both source forms, and ordinary or resource-limited calls.

| Schedule | Boundary | Previous Mech/C | Trial Mech/C | Speedup |
| --- | --- | ---: | ---: | ---: |
| Output grouped products | Compiled entry | 1.00776× | 1.04346× | -3.42% |
| Output grouped products | Complete call | 0.79381× | 0.83836× | -5.31% |
| Shared product loop | Compiled entry | 0.98421× | 0.98561× | -0.14% |
| Shared product loop | Complete call | 0.80492× | 0.83288× | -3.36% |

Grouping both ordered terms within each output-column block eliminates the spills from the original two-term schedule. Both backward loops use only registers for accumulators. The compiler still measured slower on both clocks.

The shared-loop trial uses one body for the initial and later terms, with the original ordered addition to +0. It reduces the borrowed entry from 1,904 to 1,840 bytes. The two steady bodies still execute 48 and 59 instructions per term. The compiled-entry timing is inconclusive. [Executed loop evidence](shared-product-loop.jsonl)

Run `python3 ../verify.py .` in this directory to verify the evidence and recompute the ratios.
