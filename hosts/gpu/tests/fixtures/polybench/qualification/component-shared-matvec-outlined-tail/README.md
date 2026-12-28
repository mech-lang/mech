# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.033× | 2.220× | -8.44% | -15.16% to +0.02% |
| bicg | screen | whole | 1.156× | 1.300× | -11.08% | -17.71% to +3.67% |
| mvt | screen | entry | 1.437× | 1.359× | +5.77% | -10.00% to +13.27% |
| bicg | screen | entry | 1.054× | 1.162× | -9.35% | -17.42% to +2.52% |
| mvt | confirm | whole | 1.869× | 2.165× | -13.64% | -17.39% to -0.02% |
| bicg | confirm | whole | 1.001× | 1.119× | -10.57% | -17.28% to -3.56% |
| mvt | confirm | entry | 1.298× | 1.453× | -10.71% | -18.61% to -4.24% |
| bicg | confirm | entry | 1.116× | 1.174× | -4.92% | -20.82% to +1.28% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Restore the original matrix-vector schedule. The separate kernel still executed the intended 21 row pairs in BiCG. The main full-tile bodies kept their operation counts. The new leaf moved some of the main loop layout and increased the MVT frame by sixteen bytes. MVT never called the leaf. BiCG and MVT complete calls regressed in the paired confirmations.
