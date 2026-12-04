# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.400× | 1.782× | -21.43% | -26.00% to -13.67% |
| 2mm | screen | entry | 1.689× | 2.376× | -28.93% | -34.73% to -24.29% |
| 2mm | confirm | whole | 1.324× | 1.783× | -25.76% | -33.66% to -7.22% |
| 2mm | confirm | entry | 1.688× | 2.325× | -27.43% | -31.31% to -24.48% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
