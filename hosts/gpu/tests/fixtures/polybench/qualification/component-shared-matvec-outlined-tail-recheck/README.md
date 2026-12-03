# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.296× | 2.167× | +5.97% | -5.21% to +16.52% |
| bicg | screen | whole | 1.135× | 1.123× | +1.06% | -6.96% to +7.03% |
| mvt | screen | entry | 1.250× | 1.312× | -4.74% | -11.37% to +7.14% |
| bicg | screen | entry | 1.042× | 1.083× | -3.82% | -10.28% to +5.31% |
| mvt | confirm | whole | 2.113× | 2.264× | -6.68% | -15.87% to +0.02% |
| bicg | confirm | whole | 1.142× | 1.143× | -0.05% | -7.23% to +6.61% |
| mvt | confirm | entry | 1.290× | 1.290× | -0.03% | -9.54% to +5.17% |
| bicg | confirm | entry | 1.085× | 1.056× | +2.69% | -7.69% to +8.22% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Restore the original matrix-vector schedule. The separate kernel still executed the intended 21 row pairs in BiCG. The main full-tile bodies kept their operation counts. The new leaf moved some of the main loop layout and increased the MVT frame by sixteen bytes. MVT never called the leaf. BiCG and MVT complete calls regressed in the paired confirmations.
