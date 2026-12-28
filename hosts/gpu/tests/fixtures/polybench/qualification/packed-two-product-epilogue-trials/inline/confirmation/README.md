# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.327× | 1.540× | -13.80% | -20.01% to -7.58% |
| 2mm | screen | entry | 1.699× | 1.843× | -7.84% | -16.10% to -1.31% |
| 2mm | confirm | whole | 1.352× | 1.426× | -5.24% | -17.31% to +12.14% |
| 2mm | confirm | entry | 1.612× | 1.848× | -12.73% | -23.40% to +0.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
