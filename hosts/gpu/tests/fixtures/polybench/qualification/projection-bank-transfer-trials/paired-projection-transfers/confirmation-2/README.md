# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.211× | 1.253× | -3.35% | -8.89% to +10.62% |
| gramschmidt | screen | entry | 1.121× | 1.127× | -0.53% | -3.68% to +3.88% |
| gramschmidt | confirm | whole | 1.214× | 1.226× | -0.99% | -5.61% to +2.93% |
| gramschmidt | confirm | entry | 1.115× | 1.133× | -1.60% | -6.25% to +4.49% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
