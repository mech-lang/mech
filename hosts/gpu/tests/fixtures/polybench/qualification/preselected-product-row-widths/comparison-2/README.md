# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.076× | 1.227× | -12.32% | -21.15% to -4.17% |
| 2mm | screen | entry | 1.817× | 1.886× | -3.61% | -10.65% to +0.00% |
| 2mm | confirm | whole | 1.109× | 1.291× | -14.09% | -25.01% to -6.70% |
| 2mm | confirm | entry | 2.012× | 1.937× | +3.87% | -3.63% to +9.34% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
