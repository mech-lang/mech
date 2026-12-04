# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.253× | 1.253× | +0.00% | -2.83% to +2.94% |
| gramschmidt | screen | entry | 1.133× | 1.158× | -2.10% | -8.58% to +0.53% |
| gramschmidt | confirm | whole | 1.223× | 1.271× | -3.79% | -9.18% to +1.96% |
| gramschmidt | confirm | entry | 1.141× | 1.159× | -1.59% | -5.23% to +1.10% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
