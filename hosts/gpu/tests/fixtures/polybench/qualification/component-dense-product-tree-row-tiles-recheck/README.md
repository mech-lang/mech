# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 1.085× | 1.024× | +5.96% | -0.03% to +12.04% |
| 3mm | screen | entry | 1.734× | 1.492× | +16.23% | -8.03% to +26.78% |
| 3mm | confirm | whole | 1.024× | 1.006× | +1.79% | -1.16% to +5.45% |
| 3mm | confirm | entry | 1.664× | 2.722× | -38.89% | -43.10% to -1.94% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Keep this schedule as a measured tradeoff. The complete-call point estimate crossed parity with an inconclusive change. The ordinary entry trended substantially slower. The retained right matrix and the row-band schedule increased callee-save transfers while preserving the reached arithmetic and its broadcast loads. No production selection applies this schedule to the independent three-product tree.

## Reached work and pooled confirmations

Distinct intermediate bytes written fell from 5,472 to 3,744. The reached multiply, addition, and broadcast-load counts match, including the pointwise epilogues where present. The caller-visible stack tier and admission rules are unchanged. Original and decoded edge witnesses matched the accepted compiler byte for byte under system storage, bounded storage, and denial.

Complete call changed from 1.021× to 0.985× C (+3.57% speedup). The pooled 95% interval spans -0.58% to +6.57%.

Ordinary entry changed from 1.660× to 2.184× C (-23.99% speedup). The pooled 95% interval spans -38.69% to +0.66%.
