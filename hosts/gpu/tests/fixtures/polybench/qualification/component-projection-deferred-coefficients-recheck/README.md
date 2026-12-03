# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 2.551× | 2.030× | +25.67% | +21.89% to +31.69% |
| gramschmidt | screen | entry | 2.214× | 1.939× | +14.15% | +9.03% to +20.32% |
| gramschmidt | confirm | whole | 2.536× | 2.146× | +18.18% | +9.95% to +31.23% |
| gramschmidt | confirm | entry | 2.225× | 1.988× | +11.97% | +5.50% to +16.26% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Independent confirmation using the exact selected and previous workers.
