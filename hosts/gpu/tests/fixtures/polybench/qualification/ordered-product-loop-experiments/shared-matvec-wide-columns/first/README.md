# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.124× | 2.138× | -0.69% | -6.23% to +3.61% |
| bicg | screen | whole | 1.158× | 1.568× | -26.18% | -34.25% to -15.43% |
| mvt | screen | entry | 1.375× | 1.375× | -0.02% | -9.81% to +9.35% |
| bicg | screen | entry | 1.147× | 1.307× | -12.24% | -25.78% to -2.08% |
| mvt | confirm | whole | 2.160× | 2.089× | +3.40% | -4.31% to +13.13% |
| bicg | confirm | whole | 1.046× | 1.360× | -23.09% | -29.05% to -18.99% |
| mvt | confirm | entry | 1.323× | 1.294× | +2.24% | -10.99% to +9.05% |
| bicg | confirm | entry | 1.026× | 1.156× | -11.22% | -18.67% to -0.03% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
