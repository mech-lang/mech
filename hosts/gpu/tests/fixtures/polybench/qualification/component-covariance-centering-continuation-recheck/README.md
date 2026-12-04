# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| covariance | screen | whole | 0.739× | 0.666× | +10.99% | +4.63% to +20.16% |
| covariance | screen | entry | 0.981× | 0.859× | +14.20% | +8.62% to +18.09% |
| covariance | confirm | whole | 0.728× | 0.652× | +11.76% | +5.78% to +18.71% |
| covariance | confirm | entry | 1.010× | 0.887× | +13.81% | +6.81% to +17.58% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
