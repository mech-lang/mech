# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.093× | 1.241× | -11.96% | -28.92% to -3.07% |
| 2mm | screen | entry | 1.861× | 1.924× | -3.30% | -8.17% to +3.47% |
| 2mm | confirm | whole | 1.128× | 1.294× | -12.80% | -28.48% to -3.10% |
| 2mm | confirm | entry | 1.867× | 1.951× | -4.33% | -8.22% to +1.30% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
