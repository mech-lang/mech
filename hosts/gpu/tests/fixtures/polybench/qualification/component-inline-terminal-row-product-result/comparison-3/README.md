# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.080× | 0.903× | +19.62% | +17.31% to +27.32% |
| 2mm | screen | entry | 2.050× | 1.262× | +62.37% | +56.71% to +74.47% |
| 2mm | confirm | whole | 1.148× | 0.917× | +25.26% | +13.22% to +34.42% |
| 2mm | confirm | entry | 1.874× | 1.187× | +57.84% | +44.15% to +68.09% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
