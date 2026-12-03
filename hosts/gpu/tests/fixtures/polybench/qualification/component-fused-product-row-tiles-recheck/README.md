# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.273× | 1.410× | -9.70% | -25.11% to +0.68% |
| 2mm | screen | entry | 2.259× | 1.691× | +33.58% | +19.18% to +46.06% |
| 2mm | confirm | whole | 1.174× | 1.365× | -14.02% | -18.67% to -0.02% |
| 2mm | confirm | entry | 2.195× | 1.671× | +31.37% | +18.69% to +37.67% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the paired product schedule with fused epilogues for its reproduced ordinary-entry gain. The primary complete-call estimate was inconclusive and favored the baseline. Additional instrumented complete-call slices found a positive but inconclusive estimate inside the native call. Continue tracking the complete-call effect in the assembled optimization set.

## Reached work and pooled confirmations

Distinct intermediate bytes written fell from 2,304 to 576. The reached multiply, addition, and broadcast-load counts match, including the pointwise epilogues where present. The caller-visible stack tier and admission rules are unchanged. Original and decoded edge witnesses matched the accepted compiler byte for byte under system storage, bounded storage, and denial.

Complete call changed from 1.290× to 1.383× C (-6.68% speedup). The pooled 95% interval spans -12.05% to +1.22%.

Ordinary entry changed from 2.231× to 1.707× C (+30.72% speedup). The pooled 95% interval spans +23.97% to +36.17%.
