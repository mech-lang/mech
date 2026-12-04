# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.271× | 1.187× | +7.10% | -1.93% to +12.68% |
| gramschmidt | screen | entry | 1.115× | 1.127× | -1.07% | -6.17% to +4.84% |
| gramschmidt | confirm | whole | 1.262× | 1.196× | +5.47% | -0.50% to +10.61% |
| gramschmidt | confirm | entry | 1.115× | 1.127× | -1.07% | -4.71% to +3.23% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
