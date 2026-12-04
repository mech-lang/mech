# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.173× | 1.125× | +4.27% | -0.80% to +12.04% |
| 2mm | screen | entry | 1.779× | 1.814× | -1.94% | -14.11% to +12.17% |
| 2mm | confirm | whole | 1.179× | 1.170× | +0.75% | -8.47% to +21.33% |
| 2mm | confirm | entry | 1.530× | 1.848× | -17.20% | -32.09% to -7.88% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
