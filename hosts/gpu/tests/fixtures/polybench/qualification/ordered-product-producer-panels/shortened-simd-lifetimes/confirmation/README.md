# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.384× | 1.339× | +3.34% | -9.53% to +17.80% |
| 2mm | screen | entry | 1.686× | 1.837× | -8.23% | -19.78% to +8.63% |
| 2mm | confirm | whole | 1.354× | 1.399× | -3.19% | -20.79% to +8.35% |
| 2mm | confirm | entry | 1.522× | 1.718× | -11.39% | -21.35% to +9.73% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
