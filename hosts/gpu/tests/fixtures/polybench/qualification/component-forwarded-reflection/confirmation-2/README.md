# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.198× | 1.173× | +2.07% | -13.22% to +11.15% |
| durbin | screen | entry | 1.328× | 1.279× | +3.85% | -7.23% to +12.00% |
| durbin | confirm | whole | 1.084× | 1.084× | +0.00% | -7.17% to +8.41% |
| durbin | confirm | entry | 1.435× | 1.355× | +5.94% | -4.63% to +14.43% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
