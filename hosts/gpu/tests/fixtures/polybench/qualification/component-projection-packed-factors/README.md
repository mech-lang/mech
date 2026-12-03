# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 2.608× | 2.518× | +3.58% | -1.40% to +11.42% |
| gramschmidt | screen | entry | 2.455× | 2.200× | +11.57% | +7.56% to +18.83% |
| gramschmidt | confirm | whole | 2.684× | 2.500× | +7.38% | +3.49% to +11.66% |
| gramschmidt | confirm | entry | 2.408× | 2.201× | +9.42% | +5.06% to +20.86% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retained the checked private projection packing after confirming the complete-call and compiled-entry gains.

Packing the normalized factors removes 2,940 vector stack reloads, 4,200 vector broadcasts, and 2,520 vector copies per complete Gram–Schmidt call. Its ordered arithmetic, bank accesses, and final residual scan retain the same counted work. Exact source replay covers nonfinite values and allocation denials in both original and decoded Objects. The follow-up address recurrence removes 13,020 additional integer instructions. Its direct comparison against packing alone was inconclusive at both timing boundaries.
