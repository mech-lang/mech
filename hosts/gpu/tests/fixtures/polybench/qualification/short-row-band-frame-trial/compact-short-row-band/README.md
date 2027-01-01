# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.279× | 1.705× | -25.00% | -28.70% to -18.18% |
| 2mm | screen | entry | 1.620× | 2.098× | -22.79% | -27.50% to -16.77% |
| 2mm | confirm | whole | 1.483× | 1.803× | -17.72% | -23.73% to -8.65% |
| 2mm | confirm | entry | 1.600× | 2.100× | -23.81% | -30.59% to -15.35% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
