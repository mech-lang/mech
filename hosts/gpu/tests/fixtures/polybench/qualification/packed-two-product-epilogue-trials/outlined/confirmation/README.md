# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.425× | 1.623× | -12.20% | -19.76% to -2.40% |
| 2mm | screen | entry | 1.680× | 2.180× | -22.93% | -43.71% to -14.00% |
| 2mm | confirm | whole | 1.417× | 1.602× | -11.54% | -17.29% to -4.23% |
| 2mm | confirm | entry | 1.750× | 2.199× | -20.44% | -28.12% to -14.70% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
