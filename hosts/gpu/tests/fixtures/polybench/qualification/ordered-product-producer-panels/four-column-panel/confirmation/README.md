# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.644× | 1.932× | -14.93% | -30.14% to +7.69% |
| 2mm | screen | entry | 1.683× | 2.037× | -17.37% | -21.19% to -11.18% |
| 2mm | confirm | whole | 1.409× | 1.782× | -20.93% | -28.24% to -15.56% |
| 2mm | confirm | entry | 1.738× | 2.131× | -18.43% | -23.94% to -10.34% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
