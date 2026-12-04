# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.404× | 1.209× | +16.06% | -0.59% to +40.42% |
| 2mm | screen | entry | 3.437× | 1.788× | +92.30% | +31.11% to +116.01% |
| 2mm | confirm | whole | 1.544× | 1.351× | +14.29% | -8.94% to +59.46% |
| 2mm | confirm | entry | 3.033× | 1.589× | +90.92% | +42.87% to +125.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
