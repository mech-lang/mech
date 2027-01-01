# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.091× | 1.073× | +1.67% | -6.68% to +11.11% |
| bicg | screen | whole | 0.589× | 0.522× | +12.77% | +4.03% to +35.71% |
| mvt | screen | entry | 0.806× | 0.871× | -7.42% | -13.17% to +1.85% |
| bicg | screen | entry | 0.648× | 0.620× | +4.53% | -6.57% to +19.09% |
| mvt | confirm | whole | 1.016× | 0.953× | +6.53% | -2.98% to +17.77% |
| bicg | confirm | whole | 0.659× | 0.517× | +27.62% | +9.42% to +42.74% |
| mvt | confirm | entry | 0.735× | 0.735× | +0.05% | -7.61% to +14.85% |
| bicg | confirm | entry | 0.634× | 0.647× | -2.14% | -10.80% to +20.96% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
