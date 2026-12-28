# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.933× | 2.576× | -24.95% | -29.81% to -20.91% |
| gramschmidt | screen | entry | 1.558× | 2.386× | -34.71% | -38.88% to -30.88% |
| gramschmidt | confirm | whole | 1.909× | 2.552× | -25.18% | -30.50% to -23.55% |
| gramschmidt | confirm | entry | 1.527× | 2.412× | -36.69% | -38.69% to -34.92% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Keep the published projection schedule. The source-proved cross-pivot schedule reaches its earlier-pivot loop with no spills and matches exact outputs and replay. Both complete-call and compiled-entry confirmations show a slowdown.

## Pooled primary measurements

| Boundary | Previous Mech/C | Candidate Mech/C |
| --- | ---: | ---: |
| Complete call | 1.951× | 2.631× |
| Compiled entry | 1.559× | 2.401× |

The measured loop executes 210 earlier-pivot iterations and 4,200 pair updates. Placing the arithmetic beside its loads reduced the previous prototype's 10,794 inner stack transfers to 7,714. Ending the residual live range before normalization removed the remaining spills from that loop. It takes 125 instructions per continuing earlier pivot and reads 8,400 factor vectors across the two passes. The whole private phase reaches the same floating-point arithmetic counts as the published schedule. Its data stores fell from 5,355 to 1,455 instructions and data loads fell from 10,515 to 9,315. Stack transfers across the entire phase rose from 535 to 643. Bitwise checks include partial pivots, odd shapes, preserved signed zeros, exceptional replay and allocation denial. A separate arithmetic-copy variant retained the existing checked continuation.

In the separate instrumented comparison, the previous-to-candidate native slice ratio was 0.668×. The ratios above use the original uninstrumented complete and entry workers. The reduction in data traffic left both primary boundaries slower.
