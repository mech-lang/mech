# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 0.907× | 0.852× | +6.52% | -1.01% to +15.57% |
| 2mm | screen | entry | 1.151× | 1.151× | +0.00% | -7.52% to +7.28% |
| 2mm | confirm | whole | 0.912× | 0.815× | +11.92% | +1.06% to +17.76% |
| 2mm | confirm | entry | 1.244× | 1.167× | +6.59% | -4.01% to +20.94% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
