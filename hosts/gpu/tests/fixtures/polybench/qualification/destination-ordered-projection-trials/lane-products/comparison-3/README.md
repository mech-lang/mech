# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.137× | 1.750× | -35.04% | -38.18% to -29.87% |
| gramschmidt | screen | entry | 1.055× | 1.762× | -40.13% | -41.09% to -36.43% |
| gramschmidt | confirm | whole | 1.107× | 1.750× | -36.73% | -38.08% to -34.12% |
| gramschmidt | confirm | entry | 1.043× | 1.703× | -38.76% | -41.42% to -35.72% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
