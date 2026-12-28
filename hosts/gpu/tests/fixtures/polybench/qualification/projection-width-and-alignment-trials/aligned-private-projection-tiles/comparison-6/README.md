# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.220× | 1.191× | +2.48% | -4.23% to +5.99% |
| gramschmidt | screen | entry | 1.194× | 1.146× | +4.22% | -1.02% to +10.44% |
| gramschmidt | confirm | whole | 1.256× | 1.214× | +3.42% | -0.47% to +8.61% |
| gramschmidt | confirm | entry | 1.140× | 1.146× | -0.52% | -6.27% to +7.21% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
