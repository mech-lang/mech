# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.324× | 1.389× | -4.69% | -19.07% to +10.34% |
| 2mm | screen | entry | 1.650× | 2.025× | -18.52% | -25.45% to -5.69% |
| 2mm | confirm | whole | 1.441× | 1.492× | -3.41% | -13.26% to +6.35% |
| 2mm | confirm | entry | 1.690× | 1.816× | -6.96% | -21.82% to +18.77% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
