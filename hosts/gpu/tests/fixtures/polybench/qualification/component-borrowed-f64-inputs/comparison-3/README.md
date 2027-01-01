# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.071× | 1.107× | -3.21% | -12.45% to +3.43% |
| mvt | screen | entry | 0.871× | 0.790× | +10.24% | -4.10% to +21.58% |
| mvt | confirm | whole | 1.034× | 0.931× | +11.11% | -0.04% to +19.96% |
| mvt | confirm | entry | 0.853× | 0.787× | +8.35% | +0.00% to +17.82% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
