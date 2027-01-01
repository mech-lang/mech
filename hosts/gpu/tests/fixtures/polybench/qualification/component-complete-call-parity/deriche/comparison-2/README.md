# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 0.984× | 0.975× | +0.96% | -0.15% to +2.78% |
| deriche | screen | entry | 0.987× | 0.973× | +1.44% | -0.52% to +2.73% |
| deriche | confirm | whole | 0.986× | 0.976× | +1.11% | -0.88% to +3.96% |
| deriche | confirm | entry | 0.982× | 0.973× | +0.91% | -1.05% to +3.34% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
