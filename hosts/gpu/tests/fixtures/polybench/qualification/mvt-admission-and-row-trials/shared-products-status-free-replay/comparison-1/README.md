# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.097× | 1.041× | +5.35% | -11.99% to +22.39% |
| mvt | screen | entry | 0.847× | 0.889× | -4.69% | -13.81% to +3.29% |
| mvt | confirm | whole | 1.121× | 1.076× | +4.22% | -11.17% to +13.31% |
| mvt | confirm | entry | 0.867× | 0.934× | -7.20% | -15.79% to +1.83% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
