# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 3.403× | 3.319× | +2.53% | -12.55% to +10.94% |
| gramschmidt | screen | entry | 3.282× | 2.617× | +25.40% | +15.92% to +33.01% |
| gramschmidt | confirm | whole | 3.073× | 3.235× | -5.03% | -14.26% to +1.99% |
| gramschmidt | confirm | entry | 3.031× | 2.427× | +24.87% | +16.12% to +32.67% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the matched compiled-entry improvement on the optimization set. Two independent confirmations show the Gram–Schmidt entry gain, the complete-call effect remains inconclusive, and all eight previous optimization winners match byte for byte. Qualification and the counted work establish narrower private copies under the same source semantics.

## Reached work and recovery

The whole compact phase now writes two proved maps directly into its own private banks. Complete replacement requires disjoint source banks. A masked replacement requires same-cell target reads, so no later cell can observe an overwritten value. A checked miss abandons the phase and replays from the original owners.

Gram–Schmidt's 30 successful pivots no longer copy the normalized column or the selected orthogonal column out of per-map scratch. The two removed copy loops total 1,200 F64 cells and 9,600 copied bytes. The private stack frame falls from 7,776 B to 2,816 B. The numeric helper falls from 7,572 B to 6,716 B. Heap payload requests, exact output bits and checked rollback match. A separate 3×4 tagged recurrence verifies reordered and repeated outputs, complete and same-cell replacement, and rejection of a cross-cell update.

Across two independent confirmations on identical A/B/C actors, the compiled entry improved from 3.067× to 2.463× C, +24.53%, with a 95% interval from +18.75% to +30.49%. The complete-call estimate is 3.125× to 3.112× C, +0.41%, with a 95% interval from −9.04% to +4.41%. [Independent confirmation](../component-private-bank-map-placement-recheck/README.md)
