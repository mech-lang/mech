# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.232× | 1.202× | +2.50% | -4.70% to +9.30% |
| gramschmidt | screen | entry | 1.168× | 1.162× | +0.51% | -5.00% to +4.83% |
| gramschmidt | confirm | whole | 1.289× | 1.259× | +2.38% | -4.75% to +4.88% |
| gramschmidt | confirm | entry | 1.143× | 1.143× | +0.00% | -4.17% to +5.92% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
