# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.310× | 1.035× | +26.64% | +12.07% to +33.47% |
| mvt | screen | entry | 0.914× | 0.829× | +10.26% | -3.11% to +22.22% |
| mvt | confirm | whole | 1.221× | 1.136× | +7.41% | -6.72% to +16.10% |
| mvt | confirm | entry | 0.896× | 0.862× | +3.98% | -4.03% to +14.60% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
