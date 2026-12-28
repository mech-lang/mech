# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.308× | 1.772× | -26.17% | -31.44% to -22.27% |
| 2mm | screen | entry | 1.519× | 1.759× | -13.68% | -26.61% to +2.32% |
| 2mm | confirm | whole | 1.443× | 1.837× | -21.48% | -29.89% to -17.07% |
| 2mm | confirm | entry | 1.449× | 1.887× | -23.20% | -29.63% to -13.42% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
