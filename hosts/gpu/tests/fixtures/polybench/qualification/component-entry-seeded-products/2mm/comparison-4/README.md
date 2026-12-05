# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 0.820× | 0.802× | +2.27% | -3.29% to +11.64% |
| 2mm | screen | entry | 1.013× | 1.000× | +1.27% | -4.66% to +8.99% |
| 2mm | confirm | whole | 0.793× | 0.784× | +1.10% | -5.52% to +8.31% |
| 2mm | confirm | entry | 1.025× | 0.963× | +6.35% | -1.19% to +15.79% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
