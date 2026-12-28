# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.120× | 1.224× | -8.48% | -13.53% to +5.64% |
| mvt | screen | entry | 0.904× | 0.855× | +5.66% | -3.39% to +18.80% |
| mvt | confirm | whole | 1.167× | 1.277× | -8.63% | -16.84% to +6.19% |
| mvt | confirm | entry | 0.845× | 0.862× | -2.02% | -9.84% to +18.76% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
