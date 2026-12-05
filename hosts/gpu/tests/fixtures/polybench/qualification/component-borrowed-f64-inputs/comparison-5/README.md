# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 0.970× | 0.939× | +3.29% | -3.10% to +13.73% |
| mvt | screen | entry | 0.892× | 0.800× | +11.59% | +3.78% to +21.29% |
| mvt | confirm | whole | 1.119× | 0.967× | +15.78% | +1.58% to +29.72% |
| mvt | confirm | entry | 0.894× | 0.864× | +3.49% | -5.04% to +10.53% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
