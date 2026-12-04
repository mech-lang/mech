# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.899× | 1.128× | -20.29% | -25.45% to -9.88% |
| 3mm | screen | entry | 1.287× | 1.623× | -20.70% | -52.43% to -7.02% |
| 3mm | confirm | whole | 1.011× | 1.206× | -16.12% | -27.04% to -9.61% |
| 3mm | confirm | entry | 1.240× | 1.520× | -18.41% | -22.04% to +5.71% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
