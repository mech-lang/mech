# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.200× | 1.150× | +4.35% | -12.92% to +11.71% |
| bicg | screen | whole | 0.674× | 0.544× | +24.04% | +14.32% to +38.30% |
| mvt | screen | entry | 0.841× | 0.811× | +3.60% | -8.15% to +14.53% |
| bicg | screen | entry | 0.653× | 0.639× | +2.09% | -13.52% to +19.51% |
| mvt | confirm | whole | 1.158× | 1.035× | +11.88% | +1.71% to +20.65% |
| bicg | confirm | whole | 0.583× | 0.538× | +8.23% | -1.98% to +26.37% |
| mvt | confirm | entry | 0.833× | 0.806× | +3.43% | -18.18% to +24.04% |
| bicg | confirm | entry | 0.648× | 0.675× | -3.94% | -11.96% to +8.18% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
