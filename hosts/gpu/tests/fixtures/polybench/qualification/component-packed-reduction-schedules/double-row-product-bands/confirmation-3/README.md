# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.238× | 1.314× | -5.79% | -12.48% to +0.74% |
| 2mm | screen | entry | 1.941× | 1.976× | -1.78% | -7.92% to +4.11% |
| 2mm | confirm | whole | 1.232× | 1.435× | -14.18% | -19.27% to -5.64% |
| 2mm | confirm | entry | 1.941× | 2.059× | -5.76% | -13.04% to +1.78% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
