# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 0.856× | 0.820× | +4.40% | -2.24% to +8.96% |
| 2mm | screen | entry | 1.046× | 0.966× | +8.31% | +3.53% to +26.17% |
| 2mm | confirm | whole | 0.875× | 0.839× | +4.26% | -3.12% to +13.61% |
| 2mm | confirm | entry | 1.124× | 1.012× | +10.97% | +1.17% to +20.47% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
