# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.304× | 1.274× | +2.33% | -4.00% to +10.14% |
| gramschmidt | screen | entry | 1.200× | 1.127× | +6.45% | +2.67% to +10.91% |
| gramschmidt | confirm | whole | 1.282× | 1.293× | -0.92% | -9.30% to +5.18% |
| gramschmidt | confirm | entry | 1.214× | 1.185× | +2.51% | -5.61% to +8.39% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
