# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 2.266× | 2.297× | -1.37% | -2.87% to +1.41% |
| correlation | screen | whole | 1.330× | 1.445× | -7.91% | -12.35% to -0.01% |
| deriche | screen | entry | 2.272× | 2.330× | -2.47% | -3.84% to -0.73% |
| correlation | screen | entry | 1.563× | 1.505× | +3.83% | -5.57% to +11.65% |
| deriche | confirm | whole | 2.230× | 2.299× | -2.99% | -4.79% to -2.07% |
| correlation | confirm | whole | 1.302× | 1.323× | -1.53% | -8.39% to +0.94% |
| deriche | confirm | entry | 2.256× | 2.288× | -1.40% | -2.63% to -0.43% |
| correlation | confirm | entry | 1.505× | 1.476× | +1.98% | -6.33% to +5.68% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Keep the outlined scalar-map compiler. Restoring Deriche's previous Object and reducing Correlation's code size left their reached source-work counters and payload requests unchanged. In the fresh confirmation the two-program complete ratio rose from 1.704× to 1.744× C and entry moved from 1.842× to 1.837× C. Deriche slowed at both boundaries. The execution evidence rules out increased payload work as the explanation. Target work inside the selected generator next. No holdout timing was collected.
