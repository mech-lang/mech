# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| deriche | screen | whole | 2.243× | 2.106× | +6.51% | +3.88% to +8.52% |
| deriche | screen | entry | 2.305× | 2.214× | +4.11% | +1.38% to +6.77% |
| deriche | confirm | whole | 2.307× | 2.195× | +5.09% | +3.93% to +6.79% |
| deriche | confirm | entry | 2.353× | 2.197× | +7.11% | +4.70% to +9.81% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Deriche is the only changed optimization program. Its fresh confirmation improved complete calls by 5.09 percent and compiled entry by 7.11 percent. Both intervals exclude zero. The selected generators remove 16,384 copied F64 words per call. The linked tests retain initialized values on partial updates and decline bank sharing between two live children. All 30 original and decoded programs match strict C.
