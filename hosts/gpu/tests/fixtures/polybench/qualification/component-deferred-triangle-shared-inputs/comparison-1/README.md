# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.040× | 1.017× | +2.23% | -2.67% to +13.55% |
| mvt | screen | whole | 1.123× | 0.983× | +14.27% | +1.76% to +21.76% |
| bicg | screen | whole | 0.631× | 0.619× | +1.94% | -14.53% to +12.06% |
| gramschmidt | screen | entry | 1.042× | 0.977× | +6.64% | +0.58% to +13.40% |
| mvt | screen | entry | 0.765× | 0.662× | +15.52% | +0.00% to +29.92% |
| bicg | screen | entry | 0.626× | 0.640× | -2.10% | -22.22% to +11.09% |
| mvt | confirm | whole | 1.036× | 1.018× | +1.73% | -7.28% to +17.56% |
| gramschmidt | confirm | whole | 1.062× | 0.977× | +8.68% | +1.08% to +14.12% |
| bicg | confirm | whole | 0.568× | 0.545× | +4.20% | -12.45% to +15.41% |
| gramschmidt | confirm | entry | 1.006× | 0.959× | +4.95% | -1.17% to +8.84% |
| mvt | confirm | entry | 0.758× | 0.710× | +6.82% | -0.05% to +14.29% |
| bicg | confirm | entry | 0.615× | 0.643× | -4.43% | -15.19% to +14.29% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
