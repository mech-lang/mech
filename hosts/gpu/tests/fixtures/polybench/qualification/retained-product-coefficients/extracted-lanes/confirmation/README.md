# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.988× | 0.988× | +0.00% | -7.39% to +19.11% |
| 3mm | screen | entry | 1.234× | 2.580× | -52.18% | -56.24% to -37.18% |
| 3mm | confirm | whole | 1.174× | 1.050× | +11.81% | -9.44% to +33.56% |
| 3mm | confirm | entry | 1.213× | 2.705× | -55.16% | -56.36% to -30.01% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
