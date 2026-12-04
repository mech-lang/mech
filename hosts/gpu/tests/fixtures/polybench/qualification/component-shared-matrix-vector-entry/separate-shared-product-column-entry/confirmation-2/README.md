# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.124× | 1.125× | -0.03% | -6.81% to +9.97% |
| mvt | screen | entry | 0.859× | 0.813× | +5.77% | -11.58% to +13.84% |
| mvt | confirm | whole | 1.193× | 1.088× | +9.64% | -5.97% to +17.20% |
| mvt | confirm | entry | 0.790× | 0.838× | -5.72% | -15.82% to +0.09% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
