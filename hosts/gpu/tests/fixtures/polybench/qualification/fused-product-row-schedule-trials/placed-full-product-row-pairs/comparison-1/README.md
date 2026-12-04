# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.334× | 1.807× | -26.19% | -35.61% to -18.77% |
| 2mm | screen | entry | 1.931× | 1.988× | -2.89% | -6.95% to +6.16% |
| 2mm | confirm | whole | 1.218× | 1.682× | -27.58% | -36.00% to -20.89% |
| 2mm | confirm | entry | 1.917× | 1.941× | -1.24% | -8.12% to +2.46% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
