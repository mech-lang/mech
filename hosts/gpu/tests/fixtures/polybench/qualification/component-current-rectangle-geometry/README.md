# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 1.376× | 1.442× | -4.59% | -11.95% to +4.29% |
| correlation | screen | entry | 1.517× | 1.562× | -2.83% | -10.75% to +1.90% |
| correlation | confirm | whole | 1.417× | 1.434× | -1.21% | -5.03% to +2.88% |
| correlation | confirm | entry | 1.446× | 1.396× | +3.54% | -2.11% to +6.79% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Keep the general current-bound map capability based on the optimization-derived shape witness and exact original/decoded results. Under nominal Correlation inputs both arms executed the existing diagonal specialization, and the confirmation intervals span zero. The fresh optimization aggregate was 1.352× to 1.375× complete and 1.431× to 1.426× at compiled entry. Both aggregate intervals span zero. This decision precedes all holdout observations.
