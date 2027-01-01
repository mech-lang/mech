# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 0.897× | 0.869× | +3.23% | -4.20% to +12.19% |
| 2mm | screen | entry | 1.156× | 1.145× | +1.04% | -4.94% to +4.33% |
| 2mm | confirm | whole | 0.884× | 0.839× | +5.34% | +1.08% to +12.99% |
| 2mm | confirm | entry | 1.232× | 1.183× | +4.11% | -5.86% to +12.90% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
