# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.347× | 1.253× | +7.52% | -0.91% to +14.44% |
| gramschmidt | screen | entry | 1.141× | 1.130× | +1.04% | -7.45% to +8.78% |
| gramschmidt | confirm | whole | 1.159× | 1.176× | -1.49% | -4.97% to +1.99% |
| gramschmidt | confirm | entry | 1.171× | 1.128× | +3.77% | -2.65% to +7.87% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
