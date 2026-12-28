# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 2.091× | 0.979× | +113.55% | +32.62% to +138.96% |
| 3mm | screen | entry | 1.744× | 1.767× | -1.29% | -11.57% to +9.65% |
| 3mm | confirm | whole | 2.233× | 1.023× | +118.18% | +48.58% to +130.65% |
| 3mm | confirm | entry | 1.879× | 1.694× | +10.96% | +1.42% to +16.99% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Select the four-column SIMD tile for buffered dense product chains after correctness and fresh optimization comparisons.

The four-column SIMD tile shares each left matrix load across two pairs of output columns. In 3mm it reduces reached left loads from 10,272 to 5,632 and retains the original arithmetic. All 30 cases qualified in both forms. The other 29 compile to identical Objects and workers. The complete-call result uses two matched confirmations; compiled entry was measured independently.
