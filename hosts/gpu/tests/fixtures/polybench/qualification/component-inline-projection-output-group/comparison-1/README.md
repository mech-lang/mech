# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.238× | 1.189× | +4.11% | -1.55% to +9.60% |
| gramschmidt | screen | entry | 1.120× | 1.042× | +7.50% | +3.45% to +11.17% |
| gramschmidt | confirm | whole | 1.156× | 1.120× | +3.23% | -2.53% to +7.21% |
| gramschmidt | confirm | entry | 1.141× | 1.043× | +9.40% | +3.43% to +12.06% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
