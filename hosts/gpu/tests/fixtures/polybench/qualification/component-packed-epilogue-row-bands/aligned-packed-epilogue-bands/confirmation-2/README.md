# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.701× | 1.633× | +4.18% | -15.74% to +11.96% |
| 2mm | screen | entry | 1.792× | 1.927× | -6.96% | -17.31% to +0.00% |
| 2mm | confirm | whole | 1.316× | 1.649× | -20.18% | -25.50% to -13.33% |
| 2mm | confirm | entry | 1.644× | 1.923× | -14.47% | -23.64% to -2.40% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
