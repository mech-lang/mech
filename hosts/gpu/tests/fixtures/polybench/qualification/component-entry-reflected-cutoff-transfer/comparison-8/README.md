# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 0.872× | 0.911× | -4.22% | -8.30% to +4.44% |
| durbin | screen | entry | 1.015× | 1.015× | +0.00% | -9.70% to +6.23% |
| durbin | confirm | whole | 0.935× | 0.948× | -1.28% | -8.02% to +9.57% |
| durbin | confirm | entry | 0.968× | 0.984× | -1.63% | -6.23% to +5.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
