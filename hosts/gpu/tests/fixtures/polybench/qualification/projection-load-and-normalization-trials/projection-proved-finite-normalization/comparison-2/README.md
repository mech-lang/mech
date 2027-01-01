# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.289× | 1.259× | +2.40% | -4.53% to +12.25% |
| gramschmidt | screen | entry | 1.189× | 1.146× | +3.70% | -2.60% to +8.17% |
| gramschmidt | confirm | whole | 1.210× | 1.245× | -2.87% | -4.31% to +4.80% |
| gramschmidt | confirm | entry | 1.145× | 1.145× | -0.01% | -4.08% to +4.32% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
