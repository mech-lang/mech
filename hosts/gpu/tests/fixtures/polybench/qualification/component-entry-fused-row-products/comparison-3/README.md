# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 0.920× | 0.956× | -3.71% | -9.92% to +0.98% |
| 2mm | screen | entry | 1.212× | 1.165× | +4.05% | -3.03% to +18.00% |
| 2mm | confirm | whole | 0.926× | 0.936× | -0.97% | -7.34% to +7.99% |
| 2mm | confirm | entry | 1.200× | 1.224× | -1.92% | -7.54% to +6.10% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
