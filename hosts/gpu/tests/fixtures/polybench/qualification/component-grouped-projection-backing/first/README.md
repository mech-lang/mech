# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.983× | 1.581× | +25.44% | +19.72% to +33.57% |
| gramschmidt | screen | entry | 1.542× | 1.313× | +17.45% | +9.71% to +25.69% |
| gramschmidt | confirm | whole | 1.904× | 1.470× | +29.51% | +20.47% to +39.97% |
| gramschmidt | confirm | entry | 1.625× | 1.417× | +14.71% | +5.31% to +26.18% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
