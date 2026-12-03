# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.646× | 2.720× | -2.71% | -6.29% to +9.75% |
| bicg | screen | whole | 1.427× | 1.487× | -4.01% | -13.19% to +10.77% |
| mvt | screen | entry | 2.054× | 1.877× | +9.46% | -0.71% to +26.86% |
| bicg | screen | entry | 1.722× | 1.544× | +11.49% | +0.02% to +19.31% |
| mvt | confirm | whole | 2.838× | 2.662× | +6.62% | +1.60% to +14.03% |
| bicg | confirm | whole | 1.431× | 1.379× | +3.75% | -4.35% to +11.86% |
| mvt | confirm | entry | 2.055× | 1.861× | +10.46% | +0.73% to +19.26% |
| bicg | confirm | entry | 1.684× | 1.631× | +3.23% | -6.26% to +15.50% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the shared seed rule for both output axes. MVT confirmation supports a speedup at both boundaries. BiCG confirmation has positive estimates and overlapping uncertainty. Reached code confirms fewer loads and the automatic heap no longer clears either forward result.

## Reached initialization work

The first shared column tile starts each ordered forward sum at positive zero. Later tiles resume the saved partial sum. The first tile covers every row and the compiler reserves the final output without clearing it.

| Program | Forward accumulator loads before | Forward accumulator loads after | Forward zero-filled bytes before | Forward zero-filled bytes after |
| --- | ---: | ---: | ---: | ---: |
| BiCG | 294 | 252 | 336 | 0 |
| MVT | 200 | 160 | 320 | 0 |

Both linked source forms check exact output bits and error origins, including signed zeros, nonfinite inputs, shared and owned views, bounded storage and widths around the 2- and 8-column boundaries. The shared JIT caller passed 21 additional exact output comparisons without timing. Both actors for each of the five previously faster complete-call programs retain the same Objects, complete-call executables and prepared-entry executables.
