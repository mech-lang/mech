# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.313× | 0.974× | +34.79% | +21.39% to +59.47% |
| 2mm | screen | entry | 1.699× | 2.097× | -18.97% | -29.12% to -4.49% |
| 2mm | confirm | whole | 1.500× | 1.069× | +40.29% | +21.18% to +51.68% |
| 2mm | confirm | entry | 1.547× | 2.095× | -26.14% | -31.90% to -18.62% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
