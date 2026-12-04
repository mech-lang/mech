# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.138× | 1.218× | -6.61% | -14.57% to +1.00% |
| durbin | screen | entry | 1.364× | 1.364× | +0.00% | -7.43% to +4.55% |
| durbin | confirm | whole | 1.162× | 1.138× | +2.16% | -11.79% to +9.01% |
| durbin | confirm | entry | 1.323× | 1.291× | +2.49% | -3.59% to +13.17% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Pooled confirmations

| Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.154× | 1.166× | -0.98% | -7.94% to +4.42% |
| Compiled entry | 1.355× | 1.283× | +5.65% | +1.25% to +12.22% |

The generated dot setup uses four instructions per prefix, down from 38. The 39 pivots execute the same 380 SIMD pairs and 20 scalar tails. The setup count excludes the immutable capture check at phase entry.

Original and decoded workers matched the previous outputs, source origins and allocation counters across 276 fixture checks and 294 additional checks on renamed or shifted sources. The seven-element and reversed-operand eleven-element sources select the new rule. The shifted indices select the general ordered fold. The 29 other programs retain identical Objects and workers.

In the timed prepared C control, the ordered two-term body uses nine instructions. Its two loads update their addresses as part of the load. The corresponding Mech body uses eleven instructions, including two separate address updates. The comparison covers the exact hot dot loops and excludes both programs’ loop setup and scalar tails.
