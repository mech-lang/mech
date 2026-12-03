# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| cholesky | screen | whole | 1.558× | 1.498× | +3.96% | -1.33% to +8.37% |
| durbin | screen | whole | 1.184× | 1.263× | -6.27% | -13.99% to +3.10% |
| atax | screen | whole | 0.964× | 1.047× | -7.97% | -13.64% to +2.29% |
| cholesky | screen | entry | 1.417× | 1.378× | +2.80% | -2.85% to +6.81% |
| durbin | screen | entry | 1.270× | 1.191× | +6.69% | -2.66% to +12.33% |
| atax | screen | entry | 1.081× | 1.113× | -2.89% | -10.09% to +7.92% |
| cholesky | confirm | whole | 1.536× | 1.475× | +4.14% | -0.21% to +6.92% |
| durbin | confirm | whole | 1.234× | 1.195× | +3.23% | -11.33% to +17.04% |
| atax | confirm | whole | 1.000× | 1.013× | -1.29% | -8.34% to +4.26% |
| cholesky | confirm | entry | 1.418× | 1.396× | +1.62% | -0.92% to +8.33% |
| durbin | confirm | entry | 1.356× | 1.259× | +7.69% | +2.58% to +13.20% |
| atax | confirm | entry | 1.190× | 1.052× | +13.14% | -1.41% to +22.66% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The direct countdown reduces reached Durbin dot instructions and improves the pooled compiled entries of Durbin and Cholesky. ATAX complete-call medians moved higher in all four comparisons, with intervals spanning zero. Preserve its exact streamed-product schedule in the scoped compiler.

## Reached work and recovery

The broad change used the same directly tested countdown in the streamed matrix-vector producer and the ordered folds. All four ATAX complete-call point estimates moved higher. The individual intervals span zero. The scoped experiment retains the original streaming schedule and exactly matches the two ordered-fold actors measured here.
