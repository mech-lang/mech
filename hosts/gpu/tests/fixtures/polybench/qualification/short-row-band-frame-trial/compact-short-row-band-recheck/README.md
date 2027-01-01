# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.228× | 1.591× | -22.78% | -29.82% to -2.09% |
| 2mm | screen | entry | 1.565× | 2.097× | -25.38% | -27.57% to -21.65% |
| 2mm | confirm | whole | 1.242× | 1.653× | -24.89% | -28.83% to -21.34% |
| 2mm | confirm | entry | 1.770× | 2.218× | -20.21% | -27.81% to -16.06% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
