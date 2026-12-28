# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.023× | 1.186× | -13.74% | -22.54% to -7.24% |
| 3mm | screen | entry | 1.325× | 1.452× | -8.75% | -20.72% to +17.79% |
| 3mm | confirm | whole | 0.983× | 1.208× | -18.67% | -24.08% to -15.01% |
| 3mm | confirm | entry | 1.322× | 1.585× | -16.58% | -27.62% to +5.31% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
