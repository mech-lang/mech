# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 0.988× | 0.926× | +6.74% | +1.36% to +11.07% |
| durbin | screen | entry | 1.067× | 1.067× | -0.07% | -8.79% to +6.32% |
| durbin | confirm | whole | 0.961× | 0.922× | +4.19% | -2.72% to +11.71% |
| durbin | confirm | entry | 1.033× | 1.067× | -3.22% | -6.30% to +1.57% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
