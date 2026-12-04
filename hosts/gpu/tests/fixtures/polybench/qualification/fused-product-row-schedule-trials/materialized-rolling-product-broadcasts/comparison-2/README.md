# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.204× | 1.071× | +12.40% | +1.50% to +26.64% |
| 2mm | screen | entry | 2.051× | 1.912× | +7.30% | +3.85% to +12.73% |
| 2mm | confirm | whole | 1.221× | 1.119× | +9.11% | +3.71% to +25.41% |
| 2mm | confirm | entry | 1.905× | 1.845× | +3.22% | -4.87% to +8.49% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
