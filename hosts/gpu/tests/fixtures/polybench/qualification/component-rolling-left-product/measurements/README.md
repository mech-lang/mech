# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.990× | 1.044× | -5.17% | -14.10% to +9.34% |
| 3mm | screen | entry | 1.248× | 1.752× | -28.75% | -39.86% to -22.26% |
| 3mm | confirm | whole | 1.084× | 1.036× | +4.63% | -8.53% to +19.99% |
| 3mm | confirm | entry | 1.246× | 2.064× | -39.62% | -52.72% to -29.59% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
