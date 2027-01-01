# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.186× | 1.372× | -13.56% | -26.07% to -1.56% |
| 2mm | screen | entry | 1.864× | 1.864× | +0.01% | -6.15% to +6.09% |
| 2mm | confirm | whole | 1.175× | 1.321× | -11.04% | -17.83% to -3.82% |
| 2mm | confirm | entry | 1.862× | 1.950× | -4.49% | -10.28% to +4.51% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
