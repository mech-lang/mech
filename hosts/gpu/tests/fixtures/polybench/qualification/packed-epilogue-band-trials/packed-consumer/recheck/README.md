# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.478× | 1.626× | -9.09% | -20.01% to +11.45% |
| 2mm | screen | entry | 1.561× | 2.098× | -25.58% | -28.42% to -20.11% |
| 2mm | confirm | whole | 1.434× | 1.540× | -6.90% | -17.02% to +8.20% |
| 2mm | confirm | entry | 1.631× | 1.976× | -17.48% | -26.61% to -11.14% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
