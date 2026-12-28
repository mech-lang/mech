# Reuse the heap mode and forward spills in repeated rectangles

A compact invocation uses one immutable workspace mode. When a source cycle re-enters a fresh rectangle that queries that mode, the compiler reads it at entry and shares the value among the rectangular paths. Bounded heaps follow the source allocation sequence through the established whole-map adapter. The AArch64 entry also reuses existing spill values when register allocation proves that a register still holds the slot's current word.

The linked ADI Objects make 1,480 and 41 allocation-mode queries per call. This removes 1,439 calls. Original and decoded Objects reproduce the same output and storage receipts. [Executed query counts](mode-queries.json)

| Entry telemetry | Previous | Current |
|---|---:|---:|
| Machine code bytes | 101,904 | 101,020 |
| Stack frame bytes | 14,448 | 14,448 |
| Scalar stack load instructions in the entry | 5,305 | 4,836 |
| Scalar stack store instructions in the entry | 1,970 | 1,938 |
| Scalar stack loads and stores, share of entry samples | 40.8% | 37.9% |

The stack figures use samples mapped to the exact qualified Objects. [Stack traffic](stack-traffic.json) · [Previous profile](previous-profile.json) · [Current profile](current-profile.json)

| ADI match | Boundary | Previous / C | Current / C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 1.3814× | 1.3666× | +1.08% |
| Focused | Compiled entry | 1.3837× | 1.3746× | +0.66% |
| Confirmation | Complete call | 1.4132× | 1.3917× | +1.55% |
| Confirmation | Compiled entry | 1.3810× | 1.3765× | +0.33% |
| First full run | Complete call | 1.4175× | 1.3973× | +1.45% |
| First full run | Compiled entry | 1.4093× | 1.3661× | +3.17% |
| Full repeat | Complete call | 1.3847× | 1.3856× | -0.07% |
| Full repeat | Compiled entry | 1.4070× | 1.4027× | +0.31% |
| Focused repeat 1 | Complete call | 1.3759× | 1.3750× | +0.07% |
| Focused repeat 1 | Compiled entry | 1.4034× | 1.3988× | +0.33% |
| Focused repeat 2 | Complete call | 1.3990× | 1.3891× | +0.71% |
| Focused repeat 2 | Compiled entry | 1.3751× | 1.3581× | +1.25% |
| Pooled | Complete call | 1.3952× | 1.3842× | +0.80% |
| Pooled | Compiled entry | 1.3932× | 1.3794× | +1.00% |

All six matches compare both compilers and strict C afresh. The 95% matched-triple speedup intervals are -0.08% to +1.73% for complete calls and +0.04% to +2.36% for compiled entry. [Pooled timing](pooled-adi.json) · [Matched results](scores.json)

| Suite | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---:|---:|---:|---:|---:|
| Optimization, first full run | 0.9833× | 0.9323× | 10/15 | 10/15 | 9/15 |
| Optimization, full repeat | 0.9645× | 0.9183× | 11/15 | 10/15 | 10/15 |
| Parity holdout, frozen baseline | 0.8116× | 0.8511× | 15/15 | 15/15 | 15/15 |

ADI is the only changed Object and worker in the full comparisons. [Frozen parity reference](../complete-and-compiled-entry-parity/README.md)

## Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.0000× | 1.5971× |
| adi | 1.3856× | 1.4027× |
| gemver | 1.3811× | 1.0463× |
| jacobi-2d | 1.1055× | 1.0219× |
| fdtd-2d | 0.9883× | 0.9613× |
| floyd-warshall | 0.9554× | 0.9637× |
| trmm | 0.9157× | 0.5733× |
| heat-3d | 0.8968× | 0.8996× |
| syr2k | 0.8808× | 0.8013× |
| ludcmp | 0.8752× | 0.9982× |
| trisolv | 0.8748× | 1.0818× |
| syrk | 0.8470× | 0.5675× |
| symm | 0.7398× | 0.8736× |
| lu | 0.6867× | 0.6698× |
| gesummv | 0.6111× | 0.8466× |

All 30 programs pass strict C qualification and reproduce the preceding output bits in original and decoded form. Linked ADI checks exercise empty and repeated steps, changed shapes and aliases, signed zeros, NaNs, and refusal under bounded heaps. [Full qualification](qualification.json) · [ADI phase checks](phase-edges.json)
