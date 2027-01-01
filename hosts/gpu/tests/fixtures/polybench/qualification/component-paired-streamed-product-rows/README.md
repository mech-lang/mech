# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 1.035× | 0.977× | +5.98% | -4.53% to +19.20% |
| atax | screen | entry | 1.290× | 1.516× | -14.91% | -18.41% to +14.85% |
| atax | confirm | whole | 0.976× | 0.867× | +12.57% | -1.47% to +19.75% |
| atax | confirm | entry | 1.150× | 1.217× | -5.52% | -15.38% to +5.69% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the source-ordered shared output pass after two fresh complete-call confirmations pooled to 0.982× → 0.873× C (+12.54%).

ATAX executes 399 result loads and 420 result stores, down from 777 and 798. It reaches the same 798 two-term producer multiplies and 798 packed consumer multiplies. The exact live outputs, statuses and heap counters match across 660 calls with varying geometry and memory policies. Both complete-call confirmations crossed strict C parity. The pooled result moved from 0.982× to 0.873× C (+12.54%, 95% interval +3.12% to +18.15%). The compiled entry moved 1.141× → 1.166× C (−2.09%, interval −8.66% to +5.20%).
