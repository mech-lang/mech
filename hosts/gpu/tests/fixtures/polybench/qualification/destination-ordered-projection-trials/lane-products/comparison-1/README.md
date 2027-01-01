# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.161× | 1.786× | -35.01% | -37.63% to -31.64% |
| gramschmidt | screen | entry | 1.031× | 1.713× | -39.85% | -42.30% to -35.48% |
| gramschmidt | confirm | whole | 1.155× | 1.750× | -34.01% | -37.98% to -30.84% |
| gramschmidt | confirm | entry | 1.062× | 1.673× | -36.54% | -38.07% to -34.33% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
