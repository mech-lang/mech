# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.286× | 1.383× | -7.06% | -12.21% to +14.19% |
| 2mm | screen | entry | 1.671× | 2.171× | -23.03% | -29.63% to -15.79% |
| 2mm | confirm | whole | 1.453× | 1.581× | -8.08% | -19.49% to +4.45% |
| 2mm | confirm | entry | 1.629× | 2.098× | -22.35% | -29.72% to -17.52% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
