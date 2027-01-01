# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.224× | 2.069× | +7.52% | -7.77% to +18.56% |
| bicg | screen | whole | 1.139× | 1.104× | +3.18% | -7.75% to +13.99% |
| atax | screen | whole | 1.000× | 0.963× | +3.77% | -10.19% to +12.80% |
| mvt | screen | entry | 1.242× | 1.197× | +3.77% | -11.85% to +13.87% |
| bicg | screen | entry | 1.056× | 1.111× | -4.95% | -13.93% to +6.71% |
| atax | screen | entry | 1.097× | 1.033× | +6.26% | -4.32% to +13.36% |
| mvt | confirm | whole | 2.152× | 2.187× | -1.58% | -11.91% to +6.42% |
| bicg | confirm | whole | 1.098× | 1.055× | +4.13% | -5.09% to +13.52% |
| atax | confirm | whole | 1.024× | 0.988× | +3.64% | -7.14% to +15.38% |
| mvt | confirm | entry | 1.423× | 1.344× | +5.86% | -6.52% to +23.08% |
| atax | confirm | entry | 1.131× | 1.115× | +1.48% | -5.53% to +7.60% |
| bicg | confirm | entry | 1.056× | 1.014× | +4.14% | -11.89% to +8.33% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Independent comparison of the three narrowed actors under the same timing boundaries.
