# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.119× | 1.187× | -5.73% | -12.52% to +11.41% |
| bicg | screen | whole | 0.629× | 0.584× | +7.66% | -10.71% to +20.48% |
| mvt | screen | entry | 0.828× | 0.906× | -8.61% | -19.29% to +3.56% |
| bicg | screen | entry | 0.642× | 0.699× | -8.13% | -18.49% to +7.50% |
| mvt | confirm | whole | 1.069× | 1.070× | -0.04% | -13.55% to +9.96% |
| bicg | confirm | whole | 0.609× | 0.561× | +8.66% | +0.19% to +18.21% |
| mvt | confirm | entry | 0.833× | 0.850× | -1.98% | -14.31% to +12.00% |
| bicg | confirm | entry | 0.614× | 0.685× | -10.40% | -19.28% to +8.91% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
