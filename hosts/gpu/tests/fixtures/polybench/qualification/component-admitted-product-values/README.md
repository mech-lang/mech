# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gemm | screen | whole | 0.870× | 1.075× | -19.08% | -42.99% to -9.22% |
| atax | screen | whole | 0.916× | 0.879× | +4.14% | -2.72% to +13.08% |
| atax | screen | entry | 1.123× | 1.087× | +3.29% | -4.92% to +10.63% |
| gemm | screen | entry | 0.931× | 0.956× | -2.57% | -13.34% to +16.06% |
| gemm | confirm | whole | 0.842× | 1.109× | -24.10% | -35.83% to -19.61% |
| atax | confirm | whole | 0.841× | 0.762× | +10.42% | -3.95% to +21.08% |
| atax | confirm | entry | 1.103× | 1.068× | +3.29% | -4.51% to +12.89% |
| gemm | confirm | entry | 1.000× | 0.985× | +1.48% | -32.21% to +26.86% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Keep the accepted helper layout. Inlining eliminated eight pointer and shape packet stores per ordinary call, but GEMM lost its complete-call win in both independent runs. ATAX retained a favorable complete-call estimate with inconclusive uncertainty and a flat prepared entry. Preserve the latter result for a separate small-route experiment.

The two pooled confirmations place GEMM at 0.864× to 1.094× C for complete calls and 0.997× to 1.022× at prepared entry. ATAX moved from 0.845× to 0.787× on complete calls and stayed at 1.086× at entry. GEMM saved eight packet stores and eight reloads. ATAX saved eight stores and five reloads on its one-column route. The buffered route still writes its packet when reached. The static ordinary entry added 1,024 bytes for GEMM and 1,136 for ATAX. The exact multiply blocks executed the same 46,630 instructions in both GEMM builds. ATAX added twelve stack loads in those blocks. Instrumented whole-call slices did not isolate a cause for the GEMM regression. Scoped entry simplification remains a follow-up. Doitgen Objects and both linked workers matched. The original and decoded shape, exceptional-data, and resource witnesses matched in 1,232 calls.
