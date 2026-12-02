# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 2.588× | 2.451× | +5.60% | -0.50% to +13.68% |
| covariance | screen | whole | 0.925× | 0.784× | +17.94% | +10.42% to +23.00% |
| correlation | screen | entry | 2.985× | 2.899× | +3.00% | -4.33% to +10.17% |
| covariance | screen | entry | 1.255× | 1.153× | +8.85% | -0.76% to +19.74% |
| correlation | confirm | whole | 2.768× | 2.447× | +13.09% | +5.21% to +18.96% |
| covariance | confirm | whole | 0.903× | 0.790× | +14.35% | +6.18% to +19.95% |
| correlation | confirm | entry | 3.000× | 2.847× | +5.38% | +0.00% to +10.95% |
| covariance | confirm | entry | 1.241× | 1.085× | +14.35% | +8.23% to +21.23% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
