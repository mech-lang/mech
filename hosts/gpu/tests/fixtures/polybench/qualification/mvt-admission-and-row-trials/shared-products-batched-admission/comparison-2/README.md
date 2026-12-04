# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.215× | 1.108× | +9.67% | -3.33% to +18.63% |
| mvt | screen | entry | 0.879× | 0.879× | +0.00% | -13.07% to +15.42% |
| mvt | confirm | whole | 1.138× | 1.092× | +4.22% | -5.35% to +10.12% |
| mvt | confirm | entry | 0.769× | 0.769× | -0.05% | -9.29% to +10.40% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
