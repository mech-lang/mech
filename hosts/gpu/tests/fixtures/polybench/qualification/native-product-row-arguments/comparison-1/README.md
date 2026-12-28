# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.149× | 1.196× | -3.92% | -13.04% to +3.36% |
| 2mm | screen | entry | 1.916× | 1.880× | +1.92% | -6.00% to +8.07% |
| 2mm | confirm | whole | 1.092× | 1.083× | +0.76% | -7.64% to +7.52% |
| 2mm | confirm | entry | 1.951× | 1.988× | -1.84% | -7.03% to +5.19% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
