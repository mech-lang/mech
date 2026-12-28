# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.188× | 1.170× | +1.52% | -15.07% to +14.29% |
| 2mm | screen | entry | 1.939× | 2.061× | -5.89% | -12.21% to +2.54% |
| 2mm | confirm | whole | 1.257× | 1.228× | +2.33% | -17.26% to +12.30% |
| 2mm | confirm | entry | 2.011× | 1.976× | +1.76% | -6.99% to +10.16% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
