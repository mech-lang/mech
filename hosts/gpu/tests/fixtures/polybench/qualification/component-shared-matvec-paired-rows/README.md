# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.050× | 2.033× | +0.83% | -8.59% to +10.56% |
| bicg | screen | whole | 1.204× | 1.091× | +10.40% | +2.99% to +18.25% |
| mvt | screen | entry | 1.281× | 1.250× | +2.52% | -6.84% to +9.34% |
| bicg | screen | entry | 1.083× | 1.055× | +2.65% | -6.40% to +8.04% |
| mvt | confirm | whole | 2.018× | 2.001× | +0.82% | -11.48% to +7.16% |
| bicg | confirm | whole | 1.167× | 1.078× | +8.26% | +4.15% to +13.49% |
| mvt | confirm | entry | 1.443× | 1.314× | +9.75% | +2.14% to +19.53% |
| bicg | confirm | entry | 1.213× | 1.147× | +5.78% | -3.42% to +16.03% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the consistent BiCG complete-call speedup. Both matched comparisons use the same accepted and candidate actors. MVT timing is inconclusive, and paired execution removes forward memory instructions in both programs without floating-point spills. All 30 programs qualify in both forms and all eight previous complete-call winners have byte-identical Objects and workers.

## Reached work and recovery

The existing eight-column shared-product traversal now handles two independent forward rows together on AArch64. Each forward lane keeps source term order and positive-zero initialization. The reverse sums still consume the first row and the second row in order. The same scope, allocations, separate bias pass, and final checks remain in effect.

Exact instruction probes verify 147 fewer forward accumulator memory instructions in BiCG and 180 fewer in MVT. Both candidates preserve the emitted stack-frame size and use zero floating-point stack spills. Original and decoded calls match at all tested buffer allowances, including signed zero, rounding cases, aliases, unrecognized geometry, denial and retry.

BiCG's complete call improves from 1.200× to 1.111× C across two independent confirmations, +8.02%, with a 95% interval of +2.95% to +12.71%. MVT's pooled compiled entry goes from 1.380× to 1.331× C, +3.68%, with an interval of −2.91% to +14.53%. [Independent confirmation](../component-shared-matvec-paired-rows-recheck/README.md)
