# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.289× | 1.277× | +0.91% | -4.30% to +8.51% |
| gramschmidt | screen | entry | 1.163× | 1.175× | -1.03% | -5.27% to +4.80% |
| gramschmidt | confirm | whole | 1.255× | 1.236× | +1.47% | -3.77% to +7.64% |
| gramschmidt | confirm | entry | 1.157× | 1.115× | +3.77% | +0.52% to +10.10% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
