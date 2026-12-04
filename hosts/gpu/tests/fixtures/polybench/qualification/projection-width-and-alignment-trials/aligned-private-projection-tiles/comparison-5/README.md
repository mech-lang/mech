# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.301× | 1.217× | +6.93% | +0.48% to +12.25% |
| gramschmidt | screen | entry | 1.149× | 1.119× | +2.64% | -2.56% to +6.12% |
| gramschmidt | confirm | whole | 1.241× | 1.271× | -2.37% | -8.64% to +3.54% |
| gramschmidt | confirm | entry | 1.139× | 1.121× | +1.60% | -5.70% to +6.62% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
