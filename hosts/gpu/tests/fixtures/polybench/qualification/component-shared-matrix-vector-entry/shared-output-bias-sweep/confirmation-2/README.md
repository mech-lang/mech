# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.245× | 1.211× | +2.85% | -4.17% to +14.68% |
| mvt | screen | entry | 0.906× | 0.813× | +11.44% | -3.92% to +20.02% |
| mvt | confirm | whole | 1.161× | 1.162× | -0.03% | -5.56% to +12.41% |
| mvt | confirm | entry | 0.800× | 0.834× | -4.03% | -11.11% to +10.24% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
