# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.006× | 1.193× | -15.70% | -27.20% to +12.57% |
| 3mm | screen | entry | 1.333× | 2.255× | -40.89% | -51.14% to -20.27% |
| 3mm | confirm | whole | 1.060× | 0.994× | +6.55% | -4.54% to +19.63% |
| 3mm | confirm | entry | 1.271× | 2.677× | -52.53% | -56.41% to -34.65% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
