# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 2mm | screen | whole | 1.343× | 1.423× | -5.64% | -19.36% to +9.81% |
| 2mm | screen | entry | 2.045× | 1.482× | +37.93% | +32.33% to +48.79% |
| 2mm | confirm | whole | 1.418× | 1.400× | +1.28% | -9.89% to +9.33% |
| 2mm | confirm | entry | 2.268× | 1.744× | +30.08% | +24.34% to +39.55% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the paired product schedule with fused epilogues for its reproduced ordinary-entry gain. The primary complete-call estimate was inconclusive and favored the baseline. Additional instrumented complete-call slices found a positive but inconclusive estimate inside the native call. Continue tracking the complete-call effect in the assembled optimization set.

## Reached work and pooled confirmations

Distinct intermediate bytes written fell from 2,304 to 576. The reached multiply, addition, and broadcast-load counts match, including the pointwise epilogues where present. The caller-visible stack tier and admission rules are unchanged. Original and decoded edge witnesses matched the accepted compiler byte for byte under system storage, bounded storage, and denial.

Complete call changed from 1.290× to 1.383× C (-6.68% speedup). The pooled 95% interval spans -12.05% to +1.22%.

Ordinary entry changed from 2.231× to 1.707× C (+30.72% speedup). The pooled 95% interval spans +23.97% to +36.17%.
