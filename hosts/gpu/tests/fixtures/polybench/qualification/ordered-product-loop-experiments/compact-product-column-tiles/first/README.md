# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 2.162× | 1.622× | +33.33% | -7.98% to +58.35% |
| 2mm | screen | whole | 1.263× | 1.619× | -21.99% | -30.70% to -13.79% |
| 2mm | screen | entry | 2.355× | 2.044× | +15.22% | +6.73% to +23.01% |
| 3mm | screen | entry | 1.772× | 1.937× | -8.56% | -23.38% to +3.72% |
| 2mm | confirm | whole | 1.293× | 1.629× | -20.64% | -23.97% to -9.29% |
| 3mm | confirm | whole | 1.906× | 1.559× | +22.26% | -26.04% to +54.31% |
| 2mm | confirm | entry | 2.244× | 2.342× | -4.17% | -12.32% to +4.53% |
| 3mm | confirm | entry | 1.805× | 1.839× | -1.84% | -6.76% to +7.76% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.
