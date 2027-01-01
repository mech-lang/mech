# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 0.977× | 0.976× | +0.07% | -1.46% to +1.92% |
| deriche | screen | entry | 0.981× | 0.967× | +1.44% | -0.45% to +2.66% |
| deriche | confirm | whole | 0.975× | 0.968× | +0.74% | -0.74% to +2.30% |
| deriche | confirm | entry | 0.972× | 0.972× | +0.00% | -2.61% to +1.38% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
