# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.346× | 1.328× | +1.38% | -5.05% to +12.67% |
| bicg | screen | whole | 0.705× | 0.670× | +5.17% | -3.28% to +15.00% |
| mvt | screen | entry | 0.985× | 0.797× | +23.53% | +10.76% to +34.86% |
| bicg | screen | entry | 0.760× | 0.647× | +17.43% | +8.66% to +26.20% |
| mvt | confirm | whole | 1.367× | 1.267× | +7.89% | +1.22% to +23.68% |
| bicg | confirm | whole | 0.845× | 0.690× | +22.48% | +10.44% to +39.00% |
| mvt | confirm | entry | 1.048× | 0.887× | +18.15% | +3.36% to +34.04% |
| bicg | confirm | entry | 0.710× | 0.631× | +12.45% | +1.86% to +30.48% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
