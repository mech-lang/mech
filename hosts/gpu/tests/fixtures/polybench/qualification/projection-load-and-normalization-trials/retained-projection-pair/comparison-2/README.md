# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.247× | 1.265× | -1.43% | -5.23% to +2.46% |
| gramschmidt | screen | entry | 1.147× | 1.196× | -4.10% | -8.40% to +6.52% |
| gramschmidt | confirm | whole | 1.241× | 1.271× | -2.38% | -6.88% to +2.85% |
| gramschmidt | confirm | entry | 1.134× | 1.147× | -1.06% | -4.74% to +4.39% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
