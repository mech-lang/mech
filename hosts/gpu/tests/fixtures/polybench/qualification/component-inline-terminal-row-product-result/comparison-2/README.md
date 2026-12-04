# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.145× | 0.873× | +31.22% | +20.02% to +40.60% |
| 2mm | screen | entry | 2.050× | 1.313× | +56.18% | +47.28% to +65.65% |
| 2mm | confirm | whole | 1.204× | 0.982× | +22.62% | +17.10% to +37.36% |
| 2mm | confirm | entry | 2.013× | 1.272× | +58.28% | +51.87% to +73.46% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
