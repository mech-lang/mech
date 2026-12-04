# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.108× | 1.069× | +3.59% | -5.73% to +14.90% |
| 2mm | screen | entry | 2.036× | 1.915× | +6.36% | -2.89% to +17.94% |
| 2mm | confirm | whole | 1.204× | 1.185× | +1.58% | -8.20% to +14.85% |
| 2mm | confirm | entry | 2.059× | 2.143× | -3.89% | -9.25% to +9.45% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
