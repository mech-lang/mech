# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.119× | 1.192× | -6.15% | -32.23% to +1.89% |
| 3mm | screen | entry | 1.216× | 1.672× | -27.26% | -36.07% to -16.99% |
| 3mm | confirm | whole | 0.994× | 2.037× | -51.21% | -55.66% to -28.89% |
| 3mm | confirm | entry | 1.286× | 1.683× | -23.58% | -34.70% to -12.55% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
