# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 4.988× | 3.976× | +25.46% | +20.64% to +30.75% |
| gramschmidt | screen | entry | 4.957× | 4.099× | +20.93% | +13.44% to +29.95% |
| gramschmidt | confirm | whole | 5.147× | 4.007× | +28.46% | +24.67% to +32.52% |
| gramschmidt | confirm | entry | 4.947× | 3.982× | +24.22% | +11.93% to +42.30% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
