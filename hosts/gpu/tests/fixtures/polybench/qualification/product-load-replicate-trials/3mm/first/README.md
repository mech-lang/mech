# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.990× | 1.482× | -33.22% | -53.89% to -23.32% |
| 3mm | screen | entry | 1.708× | 1.750× | -2.40% | -8.33% to +3.99% |
| 3mm | confirm | whole | 0.969× | 1.861× | -47.93% | -55.67% to -38.31% |
| 3mm | confirm | entry | 1.664× | 1.600× | +4.00% | -1.89% to +8.90% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
