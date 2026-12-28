# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.250× | 1.297× | -3.59% | -10.87% to +3.92% |
| gramschmidt | screen | entry | 1.162× | 1.126× | +3.20% | -4.55% to +7.69% |
| gramschmidt | confirm | whole | 1.305× | 1.280× | +1.90% | -2.78% to +9.92% |
| gramschmidt | confirm | entry | 1.127× | 1.115× | +1.10% | -2.13% to +4.42% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
