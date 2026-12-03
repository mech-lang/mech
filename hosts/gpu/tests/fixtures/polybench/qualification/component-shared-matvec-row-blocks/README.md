# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.344× | 2.210× | +6.10% | -2.53% to +13.20% |
| bicg | screen | whole | 1.149× | 1.446× | -20.55% | -25.86% to -14.45% |
| mvt | screen | entry | 1.464× | 1.690× | -13.36% | -22.60% to -6.31% |
| bicg | screen | entry | 1.183× | 1.464× | -19.18% | -28.57% to -10.18% |
| mvt | confirm | whole | 1.943× | 1.943× | +0.00% | -8.14% to +3.95% |
| bicg | confirm | whole | 1.143× | 1.418× | -19.42% | -32.05% to -12.51% |
| mvt | confirm | entry | 1.334× | 1.560× | -14.52% | -22.56% to -11.52% |
| bicg | confirm | entry | 1.167× | 1.361× | -14.30% | -16.03% to -4.33% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Sixteen forward rows create substantial stack traffic. The reached entries transport 1,778 floating stack words in BiCG and 2,032 in MVT. Both compiled entries slow down despite fewer predicted output partial transfers. Evaluate two-row grouping inside the existing column tile.

## Reached work and recovery

This trial retained sixteen forward rows across successive columns. Native probes counted 1,778 floating-point stack words transferred for BiCG and 2,032 for MVT. Those exceed the predicted savings of 138 and 80 words. Both compiled entries regressed, so the compiler uses the separately verified two-row schedule instead.
