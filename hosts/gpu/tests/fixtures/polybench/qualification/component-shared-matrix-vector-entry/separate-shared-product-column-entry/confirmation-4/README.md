# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.121× | 1.034× | +8.36% | -0.04% to +19.93% |
| mvt | screen | entry | 0.754× | 0.739× | +2.10% | -7.66% to +14.85% |
| mvt | confirm | whole | 1.138× | 1.052× | +8.18% | -1.70% to +15.22% |
| mvt | confirm | entry | 0.797× | 0.811× | -1.68% | -8.32% to +6.64% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
