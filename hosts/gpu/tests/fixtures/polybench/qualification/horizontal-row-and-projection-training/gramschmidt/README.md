# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 4.012× | 4.028× | -0.41% | -8.01% to +3.02% |
| gramschmidt | screen | entry | 4.240× | 4.609× | -8.00% | -21.00% to +4.51% |
| gramschmidt | confirm | whole | 8.519× | 9.671× | -11.92% | -49.13% to +61.64% |
| gramschmidt | confirm | entry | 3.910× | 4.497× | -13.07% | -16.13% to -4.73% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Restore the accepted Gram path for the suite. All four point estimates went backward. The complete-call confirmation was inconclusive and the prepared-entry confirmation regressed by 13.07% (95% interval −16.13% to −4.73%). The candidate removed journal work but increased load instructions in the selected vector blocks.
