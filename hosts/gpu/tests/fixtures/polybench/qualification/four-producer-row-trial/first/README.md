# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 0.835× | 0.825× | +1.20% | -8.18% to +10.55% |
| atax | screen | entry | 1.176× | 1.089× | +8.07% | -2.68% to +18.62% |
| atax | confirm | whole | 0.815× | 0.967× | -15.70% | -21.75% to +0.00% |
| atax | confirm | entry | 0.969× | 0.922× | +5.08% | -3.11% to +15.83% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
