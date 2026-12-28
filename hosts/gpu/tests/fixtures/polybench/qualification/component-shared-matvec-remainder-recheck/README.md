# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.219× | 2.128× | +4.27% | -7.85% to +14.29% |
| bicg | screen | whole | 0.989× | 1.126× | -12.22% | -17.60% to -3.10% |
| mvt | screen | entry | 1.426× | 1.410× | +1.17% | -9.32% to +12.48% |
| bicg | screen | entry | 1.085× | 1.114× | -2.58% | -14.63% to +2.58% |
| mvt | confirm | whole | 2.016× | 1.930× | +4.48% | -7.26% to +16.06% |
| bicg | confirm | whole | 1.046× | 1.092× | -4.22% | -12.63% to +4.38% |
| mvt | confirm | entry | 1.187× | 1.406× | -15.57% | -22.92% to -9.08% |
| bicg | confirm | entry | 1.041× | 1.096× | -4.98% | -16.27% to +3.78% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The inline tail batching is slower in BiCG and in both compiled entries. It cuts the reached BiCG tail from 2,016 to 987 instructions, but it also grows and moves the full-tile kernels. MVT skips the new wide tail and its full-tile bodies have the same instruction counts. Measure the standalone tail variant before selecting a shared schedule.
