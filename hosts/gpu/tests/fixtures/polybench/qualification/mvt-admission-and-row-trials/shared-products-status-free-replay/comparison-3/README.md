# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.161× | 1.048× | +10.71% | -5.53% to +17.44% |
| mvt | screen | entry | 0.935× | 0.903× | +3.51% | -5.00% to +14.80% |
| mvt | confirm | whole | 1.143× | 1.000× | +14.29% | -3.05% to +27.55% |
| mvt | confirm | entry | 0.909× | 0.945× | -3.88% | -12.93% to +4.03% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
