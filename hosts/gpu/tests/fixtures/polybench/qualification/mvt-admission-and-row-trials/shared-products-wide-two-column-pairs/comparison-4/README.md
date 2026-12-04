# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.155× | 1.189× | -2.85% | -23.27% to +12.65% |
| mvt | screen | entry | 0.901× | 1.098× | -17.91% | -22.84% to -5.13% |
| mvt | confirm | whole | 1.085× | 1.305× | -16.89% | -24.71% to -4.19% |
| mvt | confirm | entry | 0.864× | 1.167× | -25.99% | -33.33% to -14.32% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
