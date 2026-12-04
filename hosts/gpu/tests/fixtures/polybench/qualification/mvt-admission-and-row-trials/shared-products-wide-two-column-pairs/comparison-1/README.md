# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.191× | 1.397× | -14.70% | -23.86% to -4.92% |
| mvt | screen | entry | 0.929× | 1.129× | -17.71% | -26.17% to -6.57% |
| mvt | confirm | whole | 1.143× | 1.393× | -17.96% | -22.50% to -5.30% |
| mvt | confirm | entry | 0.837× | 1.115× | -24.98% | -30.91% to -8.91% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
