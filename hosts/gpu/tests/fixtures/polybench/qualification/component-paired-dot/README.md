# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.220× | 2.288× | -2.95% | -7.81% to +6.90% |
| 2mm | screen | whole | 1.353× | 1.773× | -23.70% | -29.42% to -17.26% |
| correlation | screen | whole | 1.498× | 1.459× | +2.68% | -6.44% to +9.58% |
| 3mm | screen | whole | 2.253× | 1.390× | +62.05% | +12.00% to +81.27% |
| atax | screen | whole | 1.430× | 1.355× | +5.54% | -2.36% to +18.51% |
| bicg | screen | whole | 1.337× | 1.258× | +6.28% | -3.18% to +14.42% |
| doitgen | screen | whole | 1.017× | 1.040× | -2.19% | -19.40% to +45.18% |
| gemm | screen | whole | 0.840× | 0.807× | +4.09% | -5.23% to +13.75% |
| covariance | screen | whole | 0.814× | 0.764× | +6.66% | -5.02% to +12.84% |
| 3mm | screen | entry | 1.901× | 3.065× | -37.96% | -44.95% to -33.95% |
| 2mm | screen | entry | 2.232× | 2.383× | -6.33% | -43.82% to -0.01% |
| atax | screen | entry | 1.816× | 1.900× | -4.40% | -32.09% to +26.13% |
| doitgen | screen | entry | 0.734× | 1.857× | -60.49% | -61.84% to -57.46% |
| mvt | screen | entry | 1.707× | 1.794× | -4.85% | -22.67% to +26.09% |
| correlation | screen | entry | 1.593× | 1.519× | +4.88% | -2.57% to +14.47% |
| bicg | screen | entry | 1.254× | 1.254× | +0.00% | -10.88% to +70.78% |
| covariance | screen | entry | 1.129× | 1.129× | +0.00% | -36.28% to +11.03% |
| gemm | screen | entry | 0.953× | 1.000× | -4.70% | -17.46% to +2.32% |
| 3mm | confirm | whole | 1.593× | 2.203× | -27.69% | -36.26% to +13.37% |
| mvt | confirm | whole | 2.275× | 2.154× | +5.61% | -1.62% to +14.71% |
| 2mm | confirm | whole | 1.378× | 1.851× | -25.59% | -54.07% to -18.58% |
| correlation | confirm | whole | 1.406× | 1.398× | +0.57% | -3.60% to +8.99% |
| bicg | confirm | whole | 1.195× | 1.241× | -3.69% | -11.79% to +6.17% |
| atax | confirm | whole | 1.304× | 1.163× | +12.13% | +0.90% to +25.48% |
| doitgen | confirm | whole | 0.815× | 1.047× | -22.16% | -49.27% to -13.68% |
| covariance | confirm | whole | 0.804× | 0.780× | +3.05% | -2.23% to +10.66% |
| gemm | confirm | whole | 0.788× | 0.722× | +9.14% | +3.80% to +39.84% |
| 3mm | confirm | entry | 1.833× | 3.033× | -39.56% | -44.84% to -27.03% |
| 2mm | confirm | entry | 2.321× | 2.440× | -4.87% | -10.39% to +2.48% |
| doitgen | confirm | entry | 0.721× | 1.864× | -61.33% | -64.00% to -58.02% |
| mvt | confirm | entry | 1.384× | 1.584× | -12.63% | -17.34% to -6.25% |
| atax | confirm | entry | 1.709× | 1.499× | +14.02% | -2.81% to +26.09% |
| correlation | confirm | entry | 1.555× | 1.441× | +7.90% | +0.30% to +14.00% |
| bicg | confirm | entry | 1.151× | 1.151× | +0.03% | -7.99% to +12.55% |
| gemm | confirm | entry | 0.948× | 1.042× | -8.97% | -11.69% to +3.03% |
| covariance | confirm | entry | 1.080× | 0.991× | +9.02% | +3.46% to +20.93% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Exclude this two-term schedule from the assembled compiler. Doitgen and 3mm regressed in both prepared comparisons. The new hot blocks split broadcast loads and are larger. Warm sampling leaves the fresh-process cause unresolved. A one-term variant tests carried addresses while preserving the previous load and accumulation sequence.
