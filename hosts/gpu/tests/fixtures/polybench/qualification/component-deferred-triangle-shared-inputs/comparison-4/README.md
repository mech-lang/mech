# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.107× | 1.030× | +7.46% | -0.55% to +15.68% |
| mvt | screen | whole | 0.917× | 0.967× | -5.17% | -17.83% to +5.64% |
| bicg | screen | whole | 0.527× | 0.549× | -3.98% | -14.27% to +13.58% |
| gramschmidt | screen | entry | 1.030× | 0.964× | +6.80% | +1.80% to +13.04% |
| mvt | screen | entry | 0.825× | 0.778× | +6.07% | -5.81% to +13.09% |
| bicg | screen | entry | 0.639× | 0.639× | -0.05% | -12.50% to +9.05% |
| mvt | confirm | whole | 1.056× | 1.037× | +1.80% | -6.64% to +11.07% |
| gramschmidt | confirm | whole | 1.052× | 1.000× | +5.19% | -3.17% to +8.74% |
| bicg | confirm | whole | 0.595× | 0.619× | -3.79% | -11.54% to +5.77% |
| gramschmidt | confirm | entry | 0.989× | 0.961× | +2.94% | -0.58% to +9.51% |
| mvt | confirm | entry | 0.754× | 0.710× | +6.17% | -2.10% to +14.85% |
| bicg | confirm | entry | 0.740× | 0.658× | +12.50% | -2.05% to +22.75% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
