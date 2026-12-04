# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.028× | 1.071× | -4.03% | -15.13% to +5.95% |
| mvt | screen | entry | 0.831× | 0.770× | +7.97% | -3.60% to +22.68% |
| mvt | confirm | whole | 1.113× | 1.162× | -4.23% | -13.52% to +4.20% |
| mvt | confirm | entry | 0.968× | 0.952× | +1.67% | -7.80% to +12.52% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
