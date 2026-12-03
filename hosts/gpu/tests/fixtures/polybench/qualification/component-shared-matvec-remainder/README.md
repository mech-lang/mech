# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.246× | 2.229× | +0.77% | -5.98% to +8.12% |
| bicg | screen | whole | 0.980× | 1.060× | -7.54% | -16.97% to +2.02% |
| mvt | screen | entry | 1.303× | 1.546× | -15.69% | -25.23% to -4.29% |
| bicg | screen | entry | 1.080× | 1.147× | -5.81% | -22.54% to +3.46% |
| mvt | confirm | whole | 2.224× | 2.172× | +2.40% | -5.61% to +11.09% |
| bicg | confirm | whole | 1.102× | 1.158× | -4.85% | -16.23% to +0.00% |
| mvt | confirm | entry | 1.302× | 1.396× | -6.79% | -17.72% to +7.69% |
| bicg | confirm | entry | 1.000× | 1.111× | -9.99% | -17.44% to -7.50% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The inline tail batching is slower in BiCG and in both compiled entries. It cuts the reached BiCG tail from 2,016 to 987 instructions, but it also grows and moves the full-tile kernels. MVT skips the new wide tail and its full-tile bodies have the same instruction counts. Measure the standalone tail variant before selecting a shared schedule.
