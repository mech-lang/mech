# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| nussinov | screen | whole | 1.856× | 0.878× | +111.41% | +104.79% to +113.22% |
| nussinov | screen | entry | 1.825× | 0.875× | +108.72% | +94.94% to +112.37% |
| nussinov | confirm | whole | 1.838× | 0.880× | +108.87% | +100.24% to +116.15% |
| nussinov | confirm | entry | 1.774× | 0.835× | +112.45% | +98.41% to +118.37% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the ordered affine fold. Nussinov independently fell below strict C at the complete-call and compiled-entry boundaries, and both matched bootstrap intervals favored the candidate. Actual native execution accounted for all 34,220 split terms and linked source/decoded edge cases preserved the allowed comparisons and failures.
