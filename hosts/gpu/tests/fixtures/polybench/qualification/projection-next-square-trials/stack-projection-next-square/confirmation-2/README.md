# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.259× | 1.319× | -4.56% | -10.43% to -0.93% |
| gramschmidt | screen | entry | 1.195× | 1.207× | -1.01% | -4.87% to +3.05% |
| gramschmidt | confirm | whole | 1.271× | 1.398× | -9.06% | -13.79% to -5.22% |
| gramschmidt | confirm | entry | 1.177× | 1.195× | -1.53% | -7.32% to +7.26% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
