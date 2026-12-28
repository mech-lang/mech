# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.074× | 1.506× | -28.70% | -49.42% to -23.69% |
| 3mm | screen | entry | 1.752× | 1.718× | +1.99% | -2.86% to +7.22% |
| 3mm | confirm | whole | 1.107× | 1.510× | -26.67% | -32.81% to -23.30% |
| 3mm | confirm | entry | 1.719× | 1.777× | -3.25% | -7.83% to +4.17% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
