# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.292× | 1.244× | +3.85% | -1.01% to +7.91% |
| gramschmidt | screen | entry | 1.157× | 1.157× | +0.00% | -6.79% to +4.84% |
| gramschmidt | confirm | whole | 1.293× | 1.268× | +1.93% | -0.96% to +7.49% |
| gramschmidt | confirm | entry | 1.143× | 1.101× | +3.79% | -0.53% to +7.87% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
