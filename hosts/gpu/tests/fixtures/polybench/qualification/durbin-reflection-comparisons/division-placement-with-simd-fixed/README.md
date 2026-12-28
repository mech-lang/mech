# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.196× | 1.138× | +5.07% | -7.20% to +15.93% |
| durbin | screen | entry | 1.265× | 1.328× | -4.71% | -10.23% to +1.23% |
| durbin | confirm | whole | 1.200× | 1.175× | +2.14% | -2.01% to +11.34% |
| durbin | confirm | entry | 1.210× | 1.307× | -7.43% | -15.08% to +2.55% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
