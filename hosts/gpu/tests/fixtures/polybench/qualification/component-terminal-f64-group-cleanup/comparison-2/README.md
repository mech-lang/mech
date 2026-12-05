# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.151× | 1.090× | +5.54% | +0.52% to +11.88% |
| gramschmidt | screen | entry | 1.055× | 1.055× | +0.01% | -5.26% to +10.19% |
| gramschmidt | confirm | whole | 1.132× | 1.060× | +6.81% | +0.03% to +14.39% |
| gramschmidt | confirm | entry | 1.049× | 1.055× | -0.58% | -5.06% to +3.61% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
