# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.077× | 1.059× | +1.68% | -1.15% to +8.20% |
| gramschmidt | screen | entry | 0.994× | 1.024× | -2.92% | -7.94% to +1.81% |
| gramschmidt | confirm | whole | 1.065× | 0.994× | +7.07% | +2.33% to +11.37% |
| gramschmidt | confirm | entry | 0.994× | 0.982× | +1.21% | -3.69% to +5.03% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
