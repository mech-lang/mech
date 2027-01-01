# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.012× | 1.309× | -22.71% | -26.61% to -18.06% |
| 3mm | screen | entry | 1.320× | 1.584× | -16.69% | -22.77% to -5.95% |
| 3mm | confirm | whole | 0.989× | 1.225× | -19.28% | -26.48% to -9.92% |
| 3mm | confirm | entry | 1.202× | 1.645× | -26.96% | -34.52% to -15.18% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
