# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.031× | 0.969× | +6.42% | -2.93% to +12.69% |
| mvt | screen | entry | 0.913× | 0.810× | +12.77% | -1.93% to +24.43% |
| mvt | confirm | whole | 0.970× | 0.927× | +4.65% | -12.50% to +24.47% |
| mvt | confirm | entry | 0.875× | 0.875× | -0.09% | -7.20% to +8.02% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
