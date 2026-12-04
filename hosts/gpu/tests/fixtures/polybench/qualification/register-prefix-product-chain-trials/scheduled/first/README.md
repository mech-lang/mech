# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.308× | 1.277× | +2.44% | -7.27% to +12.06% |
| 2mm | screen | entry | 1.691× | 2.298× | -26.42% | -28.97% to -21.87% |
| 2mm | confirm | whole | 1.320× | 1.244× | +6.06% | -10.04% to +14.87% |
| 2mm | confirm | entry | 1.624× | 2.083× | -22.03% | -24.17% to -14.44% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
