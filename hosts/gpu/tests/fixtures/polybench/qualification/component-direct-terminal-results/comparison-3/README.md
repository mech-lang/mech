# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.084× | 1.073× | +1.11% | -2.23% to +4.50% |
| gramschmidt | screen | entry | 1.048× | 0.982× | +6.76% | +2.41% to +13.06% |
| gramschmidt | confirm | whole | 1.154× | 1.068× | +8.06% | +4.02% to +13.48% |
| gramschmidt | confirm | entry | 1.067× | 1.061× | +0.57% | -3.37% to +5.81% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
