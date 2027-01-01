# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.270× | 1.452× | -12.55% | -18.68% to -7.10% |
| 2mm | screen | entry | 1.808× | 2.115× | -14.52% | -26.08% to -7.35% |
| 2mm | confirm | whole | 1.423× | 1.604× | -11.24% | -16.84% to +4.01% |
| 2mm | confirm | entry | 1.741× | 2.024× | -13.97% | -18.77% to -6.03% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
