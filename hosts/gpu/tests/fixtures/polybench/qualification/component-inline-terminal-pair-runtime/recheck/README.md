# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.395× | 1.275× | +9.40% | -6.87% to +18.03% |
| bicg | screen | whole | 0.761× | 0.620× | +22.81% | +9.09% to +33.85% |
| mvt | screen | entry | 0.750× | 0.809× | -7.29% | -18.02% to +2.02% |
| bicg | screen | entry | 0.676× | 0.676× | +0.05% | -9.06% to +9.54% |
| mvt | confirm | whole | 1.200× | 1.150× | +4.35% | +0.00% to +21.24% |
| bicg | confirm | whole | 0.682× | 0.613× | +11.16% | +1.85% to +23.60% |
| mvt | confirm | entry | 0.819× | 0.777× | +5.40% | -0.09% to +14.58% |
| bicg | confirm | entry | 0.658× | 0.767× | -14.31% | -24.12% to -0.05% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
