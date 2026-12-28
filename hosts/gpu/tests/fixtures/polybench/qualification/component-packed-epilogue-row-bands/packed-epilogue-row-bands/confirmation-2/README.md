# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.272× | 1.123× | +13.27% | +2.13% to +30.93% |
| 2mm | screen | entry | 1.553× | 2.012× | -22.82% | -27.28% to -18.07% |
| 2mm | confirm | whole | 1.459× | 1.153× | +26.53% | +15.60% to +33.06% |
| 2mm | confirm | entry | 1.589× | 1.733× | -8.32% | -16.04% to -3.86% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
