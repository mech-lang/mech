# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.259× | 1.325× | -5.01% | -11.79% to +3.35% |
| gramschmidt | screen | entry | 1.177× | 1.219× | -3.50% | -10.69% to +4.56% |
| gramschmidt | confirm | whole | 1.278× | 1.364× | -6.32% | -11.96% to +3.68% |
| gramschmidt | confirm | entry | 1.161× | 1.149× | +1.03% | -2.51% to +4.84% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
