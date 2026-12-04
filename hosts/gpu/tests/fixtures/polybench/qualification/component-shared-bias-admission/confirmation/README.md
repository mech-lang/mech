# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.260× | 1.070× | +17.76% | +2.97% to +34.52% |
| mvt | screen | entry | 1.050× | 0.983× | +6.75% | -8.32% to +18.49% |
| mvt | confirm | whole | 1.279× | 1.147× | +11.49% | -1.40% to +24.96% |
| mvt | confirm | entry | 0.935× | 0.951× | -1.67% | -11.88% to +12.93% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
