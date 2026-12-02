# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 1.463× | 1.352× | +8.18% | +3.03% to +12.98% |
| covariance | screen | whole | 0.784× | 0.748× | +4.89% | +0.01% to +8.40% |
| correlation | screen | entry | 1.651× | 1.632× | +1.17% | -6.46% to +8.03% |
| covariance | screen | entry | 1.097× | 0.996× | +10.18% | +4.27% to +15.57% |
| correlation | confirm | whole | 1.468× | 1.391× | +5.51% | -1.63% to +11.65% |
| covariance | confirm | whole | 0.866× | 0.763× | +13.47% | +6.38% to +18.40% |
| correlation | confirm | entry | 1.552× | 1.491× | +4.11% | -1.22% to +9.21% |
| covariance | confirm | entry | 1.045× | 0.978× | +6.88% | +1.73% to +14.69% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain only the symmetric dot schedule. The two-program confirmation improved both boundaries, while every rectangular program used the exact preceding executable.
