# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.967× | 1.935× | +1.68% | -8.51% to +15.02% |
| bicg | screen | whole | 1.077× | 1.088× | -0.99% | -8.01% to +10.45% |
| mvt | screen | entry | 1.296× | 1.265× | +2.46% | -9.75% to +13.14% |
| bicg | screen | entry | 1.000× | 1.000× | +0.00% | -5.11% to +4.08% |
| mvt | confirm | whole | 1.934× | 1.933× | +0.04% | -4.48% to +9.02% |
| bicg | confirm | whole | 1.034× | 1.080× | -4.21% | -11.74% to +4.40% |
| mvt | confirm | entry | 1.306× | 1.338× | -2.37% | -10.34% to +7.50% |
| bicg | confirm | entry | 1.097× | 1.125× | -2.49% | -9.63% to +4.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
