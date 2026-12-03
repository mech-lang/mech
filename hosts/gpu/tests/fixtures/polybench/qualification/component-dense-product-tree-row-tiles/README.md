# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | whole | 0.977× | 0.972× | +0.57% | -5.00% to +7.30% |
| 3mm | screen | entry | 1.669× | 1.685× | -0.95% | -42.71% to +17.97% |
| 3mm | confirm | whole | 1.017× | 0.965× | +5.39% | -2.32% to +9.67% |
| 3mm | confirm | entry | 1.656× | 1.751× | -5.46% | -37.04% to +15.21% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Keep this schedule as a measured tradeoff. The complete-call point estimate crossed parity with an inconclusive change. The ordinary entry trended substantially slower. The retained right matrix and the row-band schedule increased callee-save transfers while preserving the reached arithmetic and its broadcast loads. No production selection applies this schedule to the independent three-product tree.

## Reached work and pooled confirmations

Distinct intermediate bytes written fell from 5,472 to 3,744. The reached multiply, addition, and broadcast-load counts match, including the pointwise epilogues where present. The caller-visible stack tier and admission rules are unchanged. Original and decoded edge witnesses matched the accepted compiler byte for byte under system storage, bounded storage, and denial.

Complete call changed from 1.021× to 0.985× C (+3.57% speedup). The pooled 95% interval spans -0.58% to +6.57%.

Ordinary entry changed from 1.660× to 2.184× C (-23.99% speedup). The pooled 95% interval spans -38.69% to +0.66%.
