# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.106× | 0.982× | +12.56% | -1.67% to +24.00% |
| mvt | screen | entry | 0.850× | 0.800× | +6.25% | -4.15% to +17.43% |
| mvt | confirm | whole | 1.000× | 0.969× | +3.21% | -6.30% to +19.92% |
| mvt | confirm | entry | 0.848× | 0.773× | +9.74% | -5.22% to +28.98% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
