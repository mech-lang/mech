# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.246× | 1.158× | +7.56% | -7.93% to +15.72% |
| bicg | screen | whole | 0.690× | 0.667× | +3.48% | -9.02% to +20.06% |
| mvt | screen | entry | 0.924× | 0.877× | +5.31% | -8.50% to +20.74% |
| bicg | screen | entry | 0.627× | 0.694× | -9.64% | -20.65% to +4.20% |
| mvt | confirm | whole | 1.143× | 1.143× | -0.04% | -10.95% to +4.84% |
| bicg | confirm | whole | 0.581× | 0.645× | -9.96% | -18.36% to +7.66% |
| mvt | confirm | entry | 0.877× | 0.816× | +7.51% | -5.56% to +13.42% |
| bicg | confirm | entry | 0.648× | 0.718× | -9.79% | -18.53% to +11.54% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
