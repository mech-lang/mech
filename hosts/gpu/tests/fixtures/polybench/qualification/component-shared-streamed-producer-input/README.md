# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 0.956× | 0.792× | +20.83% | +1.20% to +36.07% |
| atax | screen | entry | 1.131× | 1.131× | +0.00% | -5.57% to +10.16% |
| atax | confirm | whole | 0.945× | 0.902× | +4.86% | -4.69% to +23.44% |
| atax | confirm | entry | 1.189× | 1.103× | +7.84% | +0.00% to +20.00% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the separate 6.80% pooled ATAX compiled-entry gain and preserved end-to-end parity, with the same per-output addition order.

ATAX reads the right-hand input vector 420 times, down from 798. The grouped producer dot bodies execute 6,048 instructions, down from 9,756. Both actors still execute 798 packed producer multiplies and 798 packed consumer multiplies, in the same per-output arithmetic order. The same 660 edge cases produce exactly the same outputs and allocation results. The matched compiled entry improved 1.201× → 1.125× C (+6.80%, 95% speedup interval +2.77% to +13.36%). The complete-call comparison moved 0.870× → 0.843× C with an interval spanning zero.
