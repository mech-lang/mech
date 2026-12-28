# Inherited triangular copying and shared-input prefetch

The complete private projection copies the inherited lower triangle after successful numerical execution. Both original and decoded native entries perform the same 210 packed stores in the triangle copy. The measured numerical phase has identical bytes. Each paired matrix-vector path issues three admitted input read hints before the output-pair reservation.

The complete projection leaves inherited cells unpublished until the checked numerical phase succeeds. A partial projection still seeds every cell. Tests cover exact replay and output bits, alternate matrix shapes, reordered and aliased results, signed zeros, exceptional values, and allocation failure.

| Program | Boundary | Previous / C | Current / C | Speedup | 95% speedup interval |
|---|---|---:|---:|---:|---:|
| Gram–Schmidt | Complete call | 1.065× | 0.99997× | +6.46% | +2.86% to +9.23% |
| MVT | Complete call | 1.023× | 0.995× | +2.78% | -3.13% to +7.35% |
| BiCG | Complete call | 0.574× | 0.565× | +1.66% | -4.08% to +7.12% |
| Gram–Schmidt | Compiled entry | 1.002× | 0.971× | +3.18% | +1.07% to +6.15% |
| MVT | Compiled entry | 0.777× | 0.736× | +5.57% | +0.17% to +10.46% |
| BiCG | Compiled entry | 0.656× | 0.665× | -1.34% | -7.48% to +7.21% |

Four fresh 24-block confirmations contribute to each matched estimate.
