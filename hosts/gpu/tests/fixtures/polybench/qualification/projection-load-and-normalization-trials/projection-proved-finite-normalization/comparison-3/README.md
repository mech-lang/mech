# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gramschmidt | screen | whole | 1.227× | 1.264× | -2.87% | -7.04% to +3.29% |
| gramschmidt | screen | entry | 1.213× | 1.158× | +4.74% | +0.53% to +7.40% |
| gramschmidt | confirm | whole | 1.232× | 1.244× | -0.96% | -6.35% to +5.03% |
| gramschmidt | confirm | entry | 1.157× | 1.132× | +2.15% | -0.53% to +4.28% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
