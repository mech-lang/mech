# Owned product result reservation

The trial returns the address and one counted owner in registers after the automatic product plan checks the result shape. It removes a six-word return buffer and the separate retain operation. Both compiler arms link the same runtime. Exact source and decoded checks include 1,332 edge invocations on ordinary, bounded, and denied heaps. The runtime check also covers failed system allocation, retry, moving a heap and releasing existing owners.

| Program | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| 2mm | Complete call | 1.163× | 1.512× | -23.12% | -26.00% to -16.70% |
| 2mm | Compiled entry | 1.917× | 1.881× | +1.88% | -6.56% to +9.87% |
| 3mm | Complete call | 1.098× | 1.328× | -17.31% | -26.50% to -2.06% |
| 3mm | Compiled entry | 1.330× | 2.771× | -51.99% | -56.68% to -47.04% |
| atax | Complete call | 0.928× | 0.964× | -3.75% | -8.65% to +6.45% |
| atax | Compiled entry | 1.051× | 1.033× | +1.69% | -11.29% to +13.14% |

Both screenings and confirmations use fresh strict C triples. The 2mm and 3mm complete calls slowed in both runs. On 3mm the arithmetic bytes match and the packed function moved 128 bytes in the linked entry worker. The shorter 2mm and 3mm wrappers use 16 more stack bytes each. These measurements do not distinguish the effects of layout and changed wrapper work. ATAX's confirmation intervals span zero. The selected compiler retains the original reservation.

A separate 48-block diagnosis used the exact selected 2mm Object and strict C kernel. The published prepared entry measured 2.191× C. In a single executable linking both Mech routes, the prepared entry measured 1.511× and the caller-prepared destination entry measured 1.308×. The former took 1.155× as long as the latter (paired 95% interval 1.080× to 1.262×). The shared-worker measurement includes the combined differences between those entry routes. Both share numerical code. The original and shared-worker timings establish executable sensitivity and do not isolate a linker or CPU effect.

Run `python3 measurements/verify.py` to reconstruct the formal timing comparisons from the archived worker executables and process output.
