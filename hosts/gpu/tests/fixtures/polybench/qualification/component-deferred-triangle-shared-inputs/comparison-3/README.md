# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.091× | 1.011× | +7.84% | +3.16% to +13.00% |
| mvt | screen | whole | 1.000× | 0.936× | +6.82% | -5.12% to +13.73% |
| bicg | screen | whole | 0.598× | 0.563× | +6.17% | -1.94% to +23.57% |
| gramschmidt | screen | entry | 0.982× | 0.971× | +1.21% | -1.83% to +6.10% |
| mvt | screen | entry | 0.861× | 0.793× | +8.60% | +0.00% to +12.93% |
| bicg | screen | entry | 0.686× | 0.702× | -2.19% | -12.50% to +9.49% |
| gramschmidt | confirm | whole | 1.093× | 1.029× | +6.21% | +1.06% to +13.62% |
| mvt | confirm | whole | 1.000× | 0.913× | +9.60% | -5.53% to +15.31% |
| bicg | confirm | whole | 0.546× | 0.523× | +4.38% | -3.94% to +19.57% |
| gramschmidt | confirm | entry | 1.000× | 0.994× | +0.61% | -1.23% to +4.92% |
| mvt | confirm | entry | 0.708× | 0.738× | -4.15% | -8.01% to +9.32% |
| bicg | confirm | entry | 0.643× | 0.700× | -8.13% | -16.60% to +20.87% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
