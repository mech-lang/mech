# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.373× | 1.282× | +7.10% | -8.64% to +24.97% |
| 2mm | screen | entry | 1.837× | 2.212× | -16.96% | -22.52% to -9.61% |
| 2mm | confirm | whole | 1.539× | 1.404× | +9.62% | -6.37% to +22.98% |
| 2mm | confirm | entry | 1.604× | 2.000× | -19.79% | -26.32% to -12.92% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
