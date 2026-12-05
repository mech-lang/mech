# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 0.983× | 0.982× | +0.04% | -6.75% to +7.56% |
| mvt | screen | entry | 0.952× | 0.855× | +11.32% | -1.78% to +25.56% |
| mvt | confirm | whole | 1.091× | 0.981× | +11.16% | -3.64% to +22.43% |
| mvt | confirm | entry | 0.780× | 0.746× | +4.53% | -4.20% to +13.63% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
