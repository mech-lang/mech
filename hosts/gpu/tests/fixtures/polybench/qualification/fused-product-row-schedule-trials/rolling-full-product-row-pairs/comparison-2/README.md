# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.189× | 1.144× | +3.93% | -6.12% to +15.07% |
| 2mm | screen | entry | 1.859× | 1.530× | +21.52% | +7.72% to +40.37% |
| 2mm | confirm | whole | 1.192× | 1.227× | -2.83% | -11.67% to +4.32% |
| 2mm | confirm | entry | 1.987× | 1.780× | +11.64% | -0.62% to +29.85% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
