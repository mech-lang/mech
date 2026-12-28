# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.082× | 1.017× | +6.42% | +1.55% to +14.32% |
| mvt | screen | entry | 0.886× | 0.839× | +5.67% | -5.27% to +14.30% |
| mvt | confirm | whole | 0.971× | 1.000× | -2.89% | -9.97% to +10.09% |
| mvt | confirm | entry | 1.055× | 0.945× | +11.58% | +3.64% to +28.05% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
