# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.054× | 2.037× | +0.86% | -8.20% to +10.32% |
| 2mm | screen | whole | 1.372× | 1.409× | -2.59% | -8.20% to +3.32% |
| bicg | screen | whole | 1.136× | 1.068× | +6.36% | -7.35% to +12.88% |
| atax | screen | whole | 1.078× | 1.052× | +2.49% | -7.50% to +11.64% |
| correlation | screen | whole | 0.970× | 0.966× | +0.44% | -6.99% to +3.20% |
| gemm | screen | whole | 0.824× | 0.819× | +0.60% | -8.19% to +15.63% |
| 2mm | screen | entry | 2.145× | 1.603× | +33.81% | +25.36% to +42.84% |
| mvt | screen | entry | 1.450× | 1.300× | +11.57% | -6.67% to +31.30% |
| gemm | screen | entry | 0.906× | 1.129× | -19.75% | -51.09% to -7.61% |
| atax | screen | entry | 1.133× | 1.117× | +1.50% | -8.54% to +12.49% |
| bicg | screen | entry | 1.041× | 1.069× | -2.58% | -8.98% to +2.65% |
| correlation | screen | entry | 0.986× | 0.948× | +4.02% | -3.91% to +6.12% |
| mvt | confirm | whole | 2.197× | 2.072× | +6.02% | -5.37% to +15.04% |
| 2mm | confirm | whole | 1.325× | 1.263× | +4.85% | -5.23% to +11.24% |
| bicg | confirm | whole | 1.163× | 1.081× | +7.54% | -1.99% to +14.14% |
| atax | confirm | whole | 0.987× | 0.976× | +1.20% | -7.53% to +4.92% |
| correlation | confirm | whole | 0.983× | 0.974× | +0.88% | -6.18% to +4.50% |
| gemm | confirm | whole | 0.820× | 0.844× | -2.90% | -6.64% to +3.45% |
| 2mm | confirm | entry | 2.317× | 1.645× | +40.81% | +35.89% to +49.20% |
| mvt | confirm | entry | 1.355× | 1.387× | -2.29% | -10.62% to +12.18% |
| bicg | confirm | entry | 1.085× | 1.071× | +1.34% | -5.24% to +21.19% |
| atax | confirm | entry | 1.172× | 1.069× | +9.67% | +1.64% to +16.68% |
| correlation | confirm | entry | 1.020× | 1.039× | -1.89% | -6.02% to +10.34% |
| gemm | confirm | entry | 0.937× | 1.020× | -8.13% | -42.29% to +0.02% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Independent matched confirmation for the six broad scalar-lane actors. See the physical evidence and retained decision in the primary component.
