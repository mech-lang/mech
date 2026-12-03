# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.312× | 2.296× | +0.72% | -9.37% to +10.78% |
| bicg | screen | whole | 1.076× | 1.174× | -8.33% | -14.89% to +2.01% |
| atax | screen | whole | 0.965× | 1.001× | -3.52% | -10.28% to +4.77% |
| mvt | screen | entry | 1.324× | 1.383× | -4.26% | -10.03% to +5.57% |
| atax | screen | entry | 1.093× | 1.125× | -2.80% | -9.34% to +8.33% |
| bicg | screen | entry | 1.153× | 1.042× | +10.65% | -3.80% to +16.25% |
| mvt | confirm | whole | 2.126× | 2.142× | -0.76% | -8.37% to +12.11% |
| bicg | confirm | whole | 1.182× | 1.148× | +2.97% | -5.83% to +13.93% |
| atax | confirm | whole | 0.951× | 0.988× | -3.73% | -12.79% to +5.24% |
| mvt | confirm | entry | 1.397× | 1.413× | -1.11% | -9.84% to +16.09% |
| atax | confirm | entry | 1.100× | 1.116× | -1.47% | -8.33% to +9.09% |
| bicg | confirm | entry | 0.987× | 1.040× | -5.14% | -15.38% to +11.26% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The narrowed implementation preserves the accepted Objects and timed executables for GEMM, 2mm, Correlation and nine other training cases. It removes 228, 168 and 200 reached broadcasts in ATAX, BiCG and MVT. The two fresh confirmations are inconclusive in isolation. This source supplies the scalar-lane encoding for evaluated reflected updates.

The narrowed rule restores the exact accepted 2mm, Correlation and GEMM Objects. ATAX has the same measured actors as the broad trial. Across all four confirmations its compiled entry moved from 1.137× to 1.091× C, with a 95% speedup interval from −0.35% to +8.19%. The narrowed rule supplies the measured reflected schedule and avoids broader fallback changes.
