# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.274× | 1.225× | +3.99% | -2.83% to +8.58% |
| gramschmidt | screen | entry | 1.188× | 1.109× | +7.10% | +3.26% to +12.03% |
| gramschmidt | confirm | whole | 1.317× | 1.209× | +8.92% | +0.96% to +12.88% |
| gramschmidt | confirm | entry | 1.199× | 1.103× | +8.75% | +4.29% to +12.04% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
