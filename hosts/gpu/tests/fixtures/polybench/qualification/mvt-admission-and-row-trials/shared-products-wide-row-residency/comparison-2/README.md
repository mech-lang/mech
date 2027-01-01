# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.000× | 1.249× | -19.97% | -27.45% to -8.11% |
| mvt | screen | entry | 0.857× | 0.829× | +3.48% | -9.67% to +9.08% |
| mvt | confirm | whole | 1.049× | 1.377× | -23.85% | -30.17% to -15.45% |
| mvt | confirm | entry | 0.931× | 1.104× | -15.67% | -24.22% to +1.86% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
