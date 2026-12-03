# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| gemm | screen | whole | 0.894× | 1.101× | -18.77% | -33.22% to -8.32% |
| atax | screen | whole | 0.879× | 0.940× | -6.46% | -14.61% to +4.19% |
| atax | screen | entry | 1.033× | 1.033× | +0.00% | -11.34% to +12.94% |
| gemm | screen | entry | 1.005× | 0.932× | +7.80% | -3.89% to +21.85% |
| gemm | confirm | whole | 0.886× | 1.079× | -17.88% | -27.06% to -11.27% |
| atax | confirm | whole | 0.849× | 0.814× | +4.32% | -6.37% to +13.80% |
| atax | confirm | entry | 1.069× | 1.104× | -3.11% | -11.79% to +6.42% |
| gemm | confirm | entry | 0.995× | 1.059× | -6.05% | -38.46% to +9.42% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Second fresh comparison of the same two compiler workers and strict C.
