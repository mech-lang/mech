# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.340× | 1.014× | +32.20% | +17.84% to +44.34% |
| 2mm | screen | entry | 1.592× | 2.173× | -26.76% | -48.00% to -18.81% |
| 2mm | confirm | whole | 1.400× | 1.064× | +31.63% | +23.06% to +45.74% |
| 2mm | confirm | entry | 1.683× | 2.157× | -21.97% | -25.59% to -16.26% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
