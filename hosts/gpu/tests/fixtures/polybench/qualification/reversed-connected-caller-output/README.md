# Write connected matrix products into caller storage

Previous compiler `d3cf49027924c1d4a2d285f0e6cde5d571689aab`. The connected rank-update and ordered-product terminal uses the compact caller-output ABI when it covers the complete argument packet and writes the complete result. It shares destination admission with the stencil and projection entries. The entry checks geometry, ownership, capacity, alignment, spans and disjointness before calling the same numerical kernel.

The fixed-size overlap check uses the wrapping distance between two spans with validated ends. The caller-output wrapper uses 1,436 code bytes and a 112 B frame. The first variant used 1,480 code bytes and the same frame. The isolated guard comparison measured 1.0105× → 1.0625× on complete calls (−4.89%, with a 95% interval of −11.76% to +2.95%). Its compiled-entry workers were byte-identical. [Isolated guard timing](interval-only/optimization-whole/result.json) · [Actor identities](interval-only/plan.json)

GEMVER skips one inline owner reservation and release. Peak charged payload falls from 320 B to 0 B. Both arms use zero global allocator calls. The ordinary entry and numerical kernel match instruction bytes in both forms. Both arms use the same complete-call adapter and timing boundary. [Call work](call-work.json)

| GEMVER, four matched sweeps | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.0304× | 0.9222× | +11.73% | +5.54% to +16.26% |
| Compiled entry | 0.6974× | 0.7044× | -0.99% | -6.15% to +3.13% |

GEMVER is below C on both boundaries in all four matched sweeps. The two full complete-call sweeps measured 0.9763× and 0.8696×. [Pooled measurements](pooled.json) · [Full scores](scores.json)

| Optimization set | Previous complete / C | Current complete / C | Previous entry / C | Current entry / C | Complete-call wins, previous → current | Entry wins, previous → current |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| First full match | 0.8844× | 0.8876× | 0.8184× | 0.8324× | 12/15 → 13/15 | 14/15 → 13/15 |
| Second full match | 0.8823× | 0.8722× | 0.8374× | 0.8279× | 15/15 → 13/15 | 14/15 → 14/15 |

The complete-call reporter counts 13/15 in the second full sweep. At nanosecond resolution there are 12 wins, one tie and two gaps. Jacobi 1D ties C at the observed resolution. The serialized medians differ by one floating-point rounding step because the Mech and C clocks serialize their samples differently. [Repeat observations](integration-repeat/optimization-whole/observations.jsonl.gz)

GEMVER is the sole changed Object and linked timing worker. ADI and TRMM have identical timing workers across the two compiler arms. [Matched actor identities](integration-repeat/plan.json)

| Latest full sweep | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| trmm | 1.0683× | 0.6053× |
| adi | 1.0065× | 1.0320× |
| jacobi-1d | 1.0000× | 0.8107× |
| jacobi-2d | 0.9941× | 0.8976× |
| fdtd-2d | 0.9881× | 0.9365× |
| floyd-warshall | 0.9477× | 0.9556× |
| syr2k | 0.9228× | 0.8187× |
| ludcmp | 0.9098× | 0.9838× |
| heat-3d | 0.8986× | 0.8590× |
| gemver | 0.8696× | 0.7111× |
| syrk | 0.7976× | 0.5496× |
| symm | 0.7939× | 0.9191× |
| trisolv | 0.7295× | 0.9201× |
| lu | 0.6914× | 0.6881× |
| gesummv | 0.6134× | 0.9193× |

All 30 programs pass the strict C reference checks and match the preceding Mech output bits in original and decoded form. Direct witnesses cover 12×18 and 11×13 products, signed zeros, NaN payloads, changed scalars and untouched destinations on refusal. Jacobi 1D and Gram–Schmidt also pass untimed calls through the existing caller-output ABI in both forms. [Suite qualification](qualification.json) · [Direct witnesses](direct-witnesses.json) · [Call work](call-work.json)

The frozen December 5 parity holdout reference is 15/15 below C at both boundaries. [Frozen results](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)
