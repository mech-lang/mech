# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 3.018× | 2.920× | +3.36% | -3.96% to +8.28% |
| gramschmidt | screen | entry | 2.530× | 2.666× | -5.13% | -11.83% to -1.36% |
| gramschmidt | confirm | whole | 2.951× | 2.970× | -0.61% | -3.57% to +6.65% |
| gramschmidt | confirm | entry | 2.361× | 2.620× | -9.89% | -13.64% to -3.73% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Row blocking removed the wide-loop spill reloads. The reached dot and residual loops reload each normalized factor and add both row-group backedges. Both entry campaigns regressed against the same current compiler. Retain the accepted pair schedule.
