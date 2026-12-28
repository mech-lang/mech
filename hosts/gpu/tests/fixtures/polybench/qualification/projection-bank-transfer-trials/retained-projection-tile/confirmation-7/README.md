# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.278× | 1.243× | +2.85% | -2.30% to +11.43% |
| gramschmidt | screen | entry | 1.115× | 1.158× | -3.66% | -8.24% to +3.67% |
| gramschmidt | confirm | whole | 1.235× | 1.241× | -0.51% | -5.60% to +5.72% |
| gramschmidt | confirm | entry | 1.133× | 1.121× | +1.07% | -3.65% to +6.71% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
