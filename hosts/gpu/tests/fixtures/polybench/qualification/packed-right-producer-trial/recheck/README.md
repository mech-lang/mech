# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.995× | 1.251× | -20.53% | -27.42% to -5.31% |
| 3mm | screen | entry | 1.242× | 1.359× | -8.63% | -19.80% to +7.30% |
| 3mm | confirm | whole | 1.000× | 1.127× | -11.27% | -21.70% to +4.21% |
| 3mm | confirm | entry | 1.272× | 1.344× | -5.36% | -15.21% to +9.73% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
