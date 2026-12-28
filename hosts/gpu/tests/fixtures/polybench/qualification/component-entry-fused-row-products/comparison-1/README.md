# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.036× | 0.920× | +12.63% | +2.73% to +18.13% |
| 2mm | screen | entry | 1.214× | 1.131× | +7.35% | +0.00% to +16.70% |
| 2mm | confirm | whole | 0.899× | 0.899× | +0.00% | -7.81% to +6.15% |
| 2mm | confirm | entry | 1.251× | 1.226× | +2.03% | -5.02% to +10.19% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
