# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.152× | 1.179× | -2.29% | -16.44% to +2.35% |
| 2mm | screen | entry | 2.000× | 1.903× | +5.12% | -1.25% to +8.58% |
| 2mm | confirm | whole | 1.065× | 1.271× | -16.18% | -28.29% to -9.67% |
| 2mm | confirm | entry | 1.807× | 1.739× | +3.91% | -1.27% to +11.05% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
