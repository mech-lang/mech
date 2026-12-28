# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 0.979× | 0.998× | -1.89% | -2.97% to -0.44% |
| deriche | screen | entry | 0.974× | 0.971× | +0.30% | -1.71% to +2.95% |
| deriche | confirm | whole | 0.971× | 0.981× | -1.02% | -3.03% to +0.73% |
| deriche | confirm | entry | 0.979× | 0.977× | +0.23% | -1.99% to +1.43% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
