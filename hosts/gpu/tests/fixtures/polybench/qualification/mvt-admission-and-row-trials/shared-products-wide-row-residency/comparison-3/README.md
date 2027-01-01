# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.127× | 1.254× | -10.09% | -22.63% to -0.06% |
| mvt | screen | entry | 0.736× | 0.809× | -9.04% | -21.90% to -1.76% |
| mvt | confirm | whole | 1.036× | 1.200× | -13.67% | -22.84% to -6.58% |
| mvt | confirm | entry | 0.803× | 0.954× | -15.85% | -31.41% to -1.73% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
