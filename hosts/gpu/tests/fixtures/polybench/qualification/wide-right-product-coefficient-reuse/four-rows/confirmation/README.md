# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.000× | 1.209× | -17.30% | -26.36% to -2.07% |
| 3mm | screen | entry | 1.201× | 2.573× | -53.30% | -56.76% to -50.33% |
| 3mm | confirm | whole | 1.051× | 1.199× | -12.32% | -24.98% to +10.88% |
| 3mm | confirm | entry | 1.331× | 2.744× | -51.50% | -55.05% to -48.73% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
