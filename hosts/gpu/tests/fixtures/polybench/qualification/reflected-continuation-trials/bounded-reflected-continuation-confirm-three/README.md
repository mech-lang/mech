# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.207× | 1.104× | +9.34% | -5.02% to +15.39% |
| durbin | screen | entry | 1.282× | 1.219× | +5.11% | -2.55% to +10.48% |
| durbin | confirm | whole | 1.198× | 1.131× | +5.86% | -2.14% to +12.03% |
| durbin | confirm | entry | 1.254× | 1.207× | +3.95% | -5.01% to +9.22% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
