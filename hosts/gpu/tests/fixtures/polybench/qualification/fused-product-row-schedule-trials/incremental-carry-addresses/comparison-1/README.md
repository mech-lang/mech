# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.107× | 1.160× | -4.62% | -16.17% to +4.92% |
| 2mm | screen | entry | 1.895× | 1.800× | +5.24% | -1.24% to +10.66% |
| 2mm | confirm | whole | 1.034× | 1.102× | -6.17% | -15.74% to +8.61% |
| 2mm | confirm | entry | 1.824× | 1.835× | -0.63% | -7.92% to +11.65% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
