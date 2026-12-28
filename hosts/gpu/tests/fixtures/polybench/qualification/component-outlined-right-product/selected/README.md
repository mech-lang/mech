# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.941× | 1.050× | -10.37% | -27.04% to +12.01% |
| 3mm | screen | entry | 1.349× | 1.311× | +2.89% | -11.85% to +15.81% |
| 3mm | confirm | whole | 1.040× | 1.160× | -10.35% | -19.25% to +16.67% |
| 3mm | confirm | entry | 1.278× | 1.541× | -17.02% | -22.69% to -11.71% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
