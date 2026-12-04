# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.832× | 1.527× | +20.00% | +13.85% to +27.21% |
| gramschmidt | screen | entry | 1.488× | 1.363× | +9.18% | +5.14% to +14.42% |
| gramschmidt | confirm | whole | 1.927× | 1.530× | +25.92% | +13.07% to +30.60% |
| gramschmidt | confirm | entry | 1.536× | 1.385× | +10.87% | +6.35% to +15.91% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
