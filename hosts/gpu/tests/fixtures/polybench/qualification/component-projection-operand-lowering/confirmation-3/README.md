# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.243× | 1.206× | +3.03% | -0.01% to +14.42% |
| gramschmidt | screen | entry | 1.181× | 1.115× | +5.95% | +2.12% to +10.75% |
| gramschmidt | confirm | whole | 1.305× | 1.189× | +9.76% | +0.94% to +14.60% |
| gramschmidt | confirm | entry | 1.211× | 1.139× | +6.35% | +1.05% to +12.90% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
