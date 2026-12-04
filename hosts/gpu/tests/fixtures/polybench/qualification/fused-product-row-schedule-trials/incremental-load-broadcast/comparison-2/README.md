# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.150× | 1.131× | +1.69% | -4.92% to +8.34% |
| 2mm | screen | entry | 1.460× | 1.840× | -20.64% | -25.16% to -16.66% |
| 2mm | confirm | whole | 1.136× | 1.118× | +1.62% | -3.96% to +16.27% |
| 2mm | confirm | entry | 1.422× | 1.711× | -16.89% | -25.01% to -8.46% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
