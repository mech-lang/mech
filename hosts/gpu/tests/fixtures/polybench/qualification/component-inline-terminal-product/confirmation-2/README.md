# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 0.878× | 0.683× | +28.53% | +14.71% to +39.25% |
| atax | screen | entry | 1.083× | 0.834× | +29.94% | +16.03% to +46.91% |
| atax | confirm | whole | 0.903× | 0.699× | +29.24% | +17.89% to +40.71% |
| atax | confirm | entry | 1.046× | 0.800× | +30.79% | +16.14% to +42.87% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
