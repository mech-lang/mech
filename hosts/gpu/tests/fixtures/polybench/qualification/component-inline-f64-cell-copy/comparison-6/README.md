# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 0.968× | 0.990× | -2.17% | -3.63% to +0.74% |
| deriche | screen | entry | 0.975× | 0.974× | +0.08% | -1.49% to +2.52% |
| deriche | confirm | whole | 0.978× | 0.977× | +0.15% | -2.03% to +3.83% |
| deriche | confirm | entry | 0.982× | 0.971× | +1.14% | -0.15% to +2.82% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
