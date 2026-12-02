# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.590× | 2.233× | +16.01% | -1.33% to +26.76% |
| bicg | screen | whole | 1.430× | 1.162× | +23.02% | +15.39% to +34.04% |
| mvt | screen | entry | 2.096× | 1.540× | +36.07% | +26.44% to +46.05% |
| bicg | screen | entry | 1.423× | 1.102× | +29.08% | +16.03% to +40.24% |
| mvt | confirm | whole | 2.571× | 2.232× | +15.19% | +11.72% to +25.40% |
| bicg | confirm | whole | 1.315× | 1.130× | +16.39% | +11.51% to +29.85% |
| mvt | confirm | entry | 2.060× | 1.424× | +44.68% | +34.07% to +62.22% |
| bicg | confirm | entry | 1.513× | 1.284× | +17.88% | +8.41% to +34.02% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain across MVT and BiCG. Both cases independently improved on both boundaries in confirmation and all four confidence intervals favored the candidate. Native counting saw both matrix reads fall by one half; the ordered results, shared owners, allocation failure boundaries and fallback forms were qualified.
