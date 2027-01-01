# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 0.975× | 0.961× | +1.49% | -1.17% to +3.29% |
| deriche | screen | entry | 0.984× | 0.972× | +1.20% | -0.82% to +2.51% |
| deriche | confirm | whole | 0.975× | 0.967× | +0.81% | -0.89% to +1.71% |
| deriche | confirm | entry | 0.982× | 0.982× | -0.00% | -1.64% to +1.98% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
