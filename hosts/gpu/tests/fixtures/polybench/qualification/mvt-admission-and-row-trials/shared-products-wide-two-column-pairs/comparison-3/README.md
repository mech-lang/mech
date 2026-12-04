# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.104× | 1.379× | -19.93% | -24.42% to -10.77% |
| mvt | screen | entry | 0.905× | 1.047× | -13.64% | -23.60% to -4.69% |
| mvt | confirm | whole | 1.015× | 1.318× | -22.96% | -28.04% to -14.64% |
| mvt | confirm | entry | 0.836× | 0.950× | -12.04% | -22.60% to +0.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
