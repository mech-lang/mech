# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| seidel-2d | screen | whole | 2.418× | 1.030× | +134.69% | +134.17% to +137.44% |
| seidel-2d | screen | entry | 2.414× | 1.027× | +135.15% | +134.81% to +135.38% |
| seidel-2d | confirm | whole | 2.419× | 1.032× | +134.50% | +133.81% to +134.95% |
| seidel-2d | confirm | entry | 2.413× | 1.026× | +135.09% | +134.83% to +135.33% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain horizontal row runs. Both independent confirmation intervals are positive, native instruction probes confirm the reduced work, and each source form preserved all cells and failure ordering.
