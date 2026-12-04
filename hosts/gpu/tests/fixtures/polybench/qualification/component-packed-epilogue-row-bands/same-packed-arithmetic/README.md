# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.183× | 1.661× | -28.76% | -35.86% to -20.69% |
| 2mm | screen | entry | 1.854× | 1.866× | -0.64% | -5.69% to +4.73% |
| 2mm | confirm | whole | 1.135× | 1.586× | -28.42% | -33.32% to -13.41% |
| 2mm | confirm | entry | 1.965× | 1.989× | -1.18% | -7.43% to +8.55% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
