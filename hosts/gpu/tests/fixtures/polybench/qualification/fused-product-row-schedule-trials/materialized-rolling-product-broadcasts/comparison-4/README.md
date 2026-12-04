# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.125× | 1.134× | -0.79% | -10.13% to +14.15% |
| 2mm | screen | entry | 2.000× | 1.880× | +6.42% | +2.57% to +14.85% |
| 2mm | confirm | whole | 1.269× | 1.067× | +18.92% | -1.49% to +38.87% |
| 2mm | confirm | entry | 1.919× | 1.849× | +3.80% | -4.66% to +11.12% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
