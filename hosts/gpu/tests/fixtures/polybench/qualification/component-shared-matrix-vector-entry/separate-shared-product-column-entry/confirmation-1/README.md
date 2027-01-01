# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.200× | 1.073× | +11.88% | +1.56% to +19.63% |
| mvt | screen | entry | 0.848× | 0.813× | +4.20% | -5.77% to +13.64% |
| mvt | confirm | whole | 1.066× | 0.984× | +8.42% | +3.17% to +14.32% |
| mvt | confirm | entry | 0.806× | 0.778× | +3.56% | -8.87% to +20.36% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
