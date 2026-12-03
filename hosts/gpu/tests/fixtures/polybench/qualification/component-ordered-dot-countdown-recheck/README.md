# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| cholesky | screen | whole | 1.521× | 1.440× | +5.62% | +1.73% to +8.76% |
| durbin | screen | whole | 1.171× | 1.171× | +0.00% | -8.82% to +12.78% |
| atax | screen | whole | 0.977× | 1.023× | -4.48% | -10.90% to +9.96% |
| cholesky | screen | entry | 1.424× | 1.357× | +4.93% | +1.86% to +7.12% |
| durbin | screen | entry | 1.242× | 1.210× | +2.66% | -5.01% to +9.44% |
| atax | screen | entry | 1.178× | 1.143× | +3.11% | -5.79% to +9.76% |
| cholesky | confirm | whole | 1.503× | 1.483× | +1.35% | -2.18% to +6.20% |
| durbin | confirm | whole | 1.135× | 1.175× | -3.45% | -9.06% to +2.32% |
| atax | confirm | whole | 0.963× | 0.988× | -2.49% | -8.22% to +3.85% |
| cholesky | confirm | entry | 1.390× | 1.307× | +6.33% | +0.68% to +8.45% |
| durbin | confirm | entry | 1.266× | 1.233× | +2.69% | -2.68% to +6.65% |
| atax | confirm | entry | 1.067× | 1.083× | -1.51% | -5.93% to +9.38% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The direct countdown reduces reached Durbin dot instructions and improves the pooled compiled entries of Durbin and Cholesky. ATAX complete-call medians moved higher in all four comparisons, with intervals spanning zero. Preserve its exact streamed-product schedule in the scoped compiler.
