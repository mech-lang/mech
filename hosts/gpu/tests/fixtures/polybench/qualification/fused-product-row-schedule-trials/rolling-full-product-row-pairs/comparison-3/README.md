# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.203× | 1.212× | -0.72% | -10.18% to +8.67% |
| 2mm | screen | entry | 1.999× | 1.597× | +25.19% | +13.11% to +37.11% |
| 2mm | confirm | whole | 1.167× | 1.228× | -4.99% | -12.50% to +15.16% |
| 2mm | confirm | entry | 2.050× | 1.625× | +26.14% | +7.14% to +42.25% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
