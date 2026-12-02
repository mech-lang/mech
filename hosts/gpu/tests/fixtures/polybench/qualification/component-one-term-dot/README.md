# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.338× | 2.322× | +0.72% | -5.04% to +13.80% |
| 2mm | screen | whole | 1.328× | 1.639× | -18.97% | -26.21% to -3.82% |
| atax | screen | whole | 1.407× | 1.419× | -0.83% | -12.51% to +9.12% |
| correlation | screen | whole | 1.484× | 1.398× | +6.11% | -1.35% to +13.26% |
| 3mm | screen | whole | 1.525× | 1.252× | +21.87% | -4.03% to +86.20% |
| bicg | screen | whole | 1.153× | 1.142× | +0.96% | -5.59% to +15.37% |
| gemm | screen | whole | 0.805× | 0.995× | -19.13% | -27.68% to -7.87% |
| doitgen | screen | whole | 0.834× | 0.977× | -14.61% | -23.55% to +7.52% |
| covariance | screen | whole | 0.823× | 0.773× | +6.51% | -1.12% to +12.95% |
| 2mm | screen | entry | 2.180× | 2.079× | +4.86% | -0.54% to +9.52% |
| 3mm | screen | entry | 1.667× | 1.788× | -6.78% | -19.51% to -2.13% |
| atax | screen | entry | 1.965× | 1.689× | +16.34% | +5.15% to +26.57% |
| doitgen | screen | entry | 0.724× | 1.658× | -56.34% | -61.53% to -32.08% |
| mvt | screen | entry | 1.475× | 1.574× | -6.25% | -11.06% to +1.13% |
| correlation | screen | entry | 1.575× | 1.533× | +2.78% | -0.30% to +7.15% |
| bicg | screen | entry | 1.120× | 1.173× | -4.53% | -6.82% to +12.52% |
| gemm | screen | entry | 0.972× | 1.066× | -8.85% | -31.57% to -0.91% |
| covariance | screen | entry | 1.089× | 1.031× | +5.63% | +2.53% to +10.43% |
| mvt | confirm | whole | 1.939× | 2.108× | -8.04% | -18.66% to +0.79% |
| 2mm | confirm | whole | 1.287× | 1.548× | -16.86% | -26.64% to -6.98% |
| correlation | confirm | whole | 1.456× | 1.327× | +9.72% | +4.25% to +13.11% |
| atax | confirm | whole | 1.428× | 1.309× | +9.08% | +1.70% to +17.17% |
| 3mm | confirm | whole | 1.784× | 1.298× | +37.41% | +3.42% to +106.22% |
| bicg | confirm | whole | 1.121× | 1.099× | +1.99% | -4.76% to +17.31% |
| gemm | confirm | whole | 0.821× | 1.099× | -25.30% | -28.94% to -15.10% |
| doitgen | confirm | whole | 0.767× | 0.784× | -2.21% | -24.40% to +12.91% |
| covariance | confirm | whole | 0.812× | 0.752× | +7.92% | -1.59% to +14.58% |
| 2mm | confirm | entry | 2.250× | 2.179× | +3.29% | -3.08% to +7.74% |
| 3mm | confirm | entry | 1.828× | 1.992× | -8.23% | -27.62% to -3.49% |
| atax | confirm | entry | 1.797× | 1.763× | +1.89% | -3.66% to +15.24% |
| doitgen | confirm | entry | 0.730× | 1.618× | -54.88% | -60.32% to -29.32% |
| correlation | confirm | entry | 1.598× | 1.552× | +3.01% | -1.48% to +9.62% |
| mvt | confirm | entry | 1.483× | 1.500× | -1.11% | -7.38% to +4.89% |
| bicg | confirm | entry | 1.171× | 1.158× | +1.15% | -4.38% to +8.48% |
| gemm | confirm | entry | 0.995× | 1.037× | -4.04% | -38.80% to +6.54% |
| covariance | confirm | entry | 1.067× | 1.031× | +3.46% | -3.25% to +9.78% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Exclude the generic one-term schedule after fresh confirmations. It reduced numerical body size and recovered most of the 3mm compiled-entry loss. Doitgen still regressed at compiled entry and GEMM lost its complete-call parity win. A separate source-shaped symmetric product candidate tests the two compatible kernels without changing rectangular products.
