# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.000× | 1.298× | -23.00% | -28.56% to -16.68% |
| 3mm | screen | entry | 1.256× | 1.537× | -18.28% | -24.02% to -11.06% |
| 3mm | confirm | whole | 1.071× | 1.339× | -19.98% | -35.00% to -12.98% |
| 3mm | confirm | entry | 1.323× | 1.678× | -21.18% | -26.90% to -10.65% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
