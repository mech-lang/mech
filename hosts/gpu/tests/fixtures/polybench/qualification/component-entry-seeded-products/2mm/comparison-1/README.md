# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 0.819× | 0.800× | +2.40% | -9.08% to +4.77% |
| 2mm | screen | entry | 1.083× | 0.988× | +9.63% | +2.34% to +16.46% |
| 2mm | confirm | whole | 0.830× | 0.821× | +1.10% | -8.60% to +7.35% |
| 2mm | confirm | entry | 0.977× | 0.977× | +0.03% | -5.75% to +6.04% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
