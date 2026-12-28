# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.293× | 1.659× | -22.02% | -27.61% to -5.36% |
| 2mm | screen | entry | 1.659× | 2.138× | -22.39% | -30.20% to -15.56% |
| 2mm | confirm | whole | 1.437× | 1.835× | -21.70% | -29.53% to -13.53% |
| 2mm | confirm | entry | 1.544× | 1.956× | -21.03% | -26.37% to -14.99% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
