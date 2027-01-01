# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.224× | 1.212× | +1.02% | -3.94% to +9.74% |
| gramschmidt | screen | entry | 1.135× | 1.159× | -2.11% | -9.10% to +3.27% |
| gramschmidt | confirm | whole | 1.247× | 1.265× | -1.44% | -8.66% to +3.37% |
| gramschmidt | confirm | entry | 1.116× | 1.152× | -3.17% | -6.16% to +1.63% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
