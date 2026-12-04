# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.989× | 1.192× | -17.06% | -20.19% to -8.42% |
| 3mm | screen | entry | 1.234× | 1.565× | -21.14% | -25.72% to -13.40% |
| 3mm | confirm | whole | 0.977× | 1.164× | -16.01% | -25.67% to -6.56% |
| 3mm | confirm | entry | 1.273× | 1.430× | -10.99% | -24.14% to -5.26% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
