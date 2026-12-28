# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.241× | 1.295× | -4.21% | -8.16% to +2.01% |
| gramschmidt | screen | entry | 1.145× | 1.127× | +1.60% | -3.58% to +4.99% |
| gramschmidt | confirm | whole | 1.247× | 1.259× | -0.94% | -5.61% to +6.10% |
| gramschmidt | confirm | entry | 1.150× | 1.210× | -4.97% | -9.89% to +3.19% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
