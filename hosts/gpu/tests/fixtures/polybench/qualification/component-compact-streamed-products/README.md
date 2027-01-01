# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 0.990× | 0.969× | +2.14% | -4.26% to +9.05% |
| atax | screen | entry | 1.311× | 1.156× | +13.43% | +2.77% to +26.59% |
| atax | confirm | whole | 1.070× | 1.001× | +6.95% | +2.19% to +15.52% |
| atax | confirm | entry | 1.268× | 1.178× | +7.60% | -1.42% to +17.72% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retained on matched ATAX complete-call confirmation and 0.963 times C in the assembled optimization set. Entry confirmation favored streaming with an interval including zero; the assembled entry comparison also improved. The observation trace confirms removal of the producer bank.

## Reached work

With one output column, a completed ordered producer dot feeds the transposed consumer immediately. The unchanged 38 producer values require no materialized cells in the ATAX trace. They previously occupied 304 bytes in the arithmetic frame. The reached arithmetic has a 16-byte frame, down from 8,224 bytes on the buffered route. The final 42 cells still occupy one 336-byte heap allocation.

Independent left matrices and aliased inputs both qualify. The wide product route retains its existing compiler-managed storage. Bounded calls preserve the original source allocation order. Qualification compares original and decoded outputs bit for bit across empty axes, odd sizes, signed zeros, nonfinite input, malformed descriptors and resource denials. The five previous complete-call winners have identical linked executables at both boundaries.
