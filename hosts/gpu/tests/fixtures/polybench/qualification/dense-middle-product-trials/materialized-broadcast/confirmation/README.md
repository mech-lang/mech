# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.952× | 1.343× | -29.09% | -50.62% to -21.67% |
| 3mm | screen | entry | 1.208× | 1.666× | -27.48% | -31.92% to -6.67% |
| 3mm | confirm | whole | 0.954× | 1.942× | -50.89% | -53.67% to -27.01% |
| 3mm | confirm | entry | 1.269× | 1.521× | -16.57% | -22.47% to +0.64% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
