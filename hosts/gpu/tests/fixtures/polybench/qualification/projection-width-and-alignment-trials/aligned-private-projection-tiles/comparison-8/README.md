# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.234× | 1.210× | +2.00% | -2.44% to +10.65% |
| gramschmidt | screen | entry | 1.148× | 1.154× | -0.53% | -4.16% to +2.74% |
| gramschmidt | confirm | whole | 1.295× | 1.241× | +4.37% | -2.32% to +8.91% |
| gramschmidt | confirm | entry | 1.177× | 1.128× | +4.32% | +1.05% to +8.99% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
