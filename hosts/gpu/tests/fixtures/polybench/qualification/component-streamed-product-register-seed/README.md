# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| atax | screen | whole | 0.900× | 0.833× | +7.97% | -5.33% to +18.91% |
| atax | screen | entry | 1.403× | 1.194× | +17.49% | +9.75% to +28.73% |
| atax | confirm | whole | 1.060× | 0.988× | +7.29% | -1.13% to +16.06% |
| atax | confirm | entry | 1.132× | 1.000× | +13.23% | +2.93% to +24.93% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain register seeding on the reproducible complete-call gain and exact linked output checks. The combined matched entry evidence is compatible with a small gain or no change.

## Reached work and recovery

The first contributing row starts from positive zero in each accumulator and directly writes the resulting cells. For ATAX the nonempty path omits 42 zero stores and 42 initial reloads, 336 bytes in each direction. Its original ordered multiply and addition to positive zero remain in the reached ARM64 code. An empty shared axis still writes positive zeros. The streamed routine grows from 444 to 788 code bytes and its stack frame from 16 to 32 bytes.

The two fresh confirmation windows give a complete-call estimate of 1.024× → 0.958× C, +6.86%, with a 95% paired interval from +0.48% to +11.65%. The compiled-entry estimate is 1.122× → 1.069× C, +4.93%, with an interval from −0.72% to +12.08%. The pooled estimator weights the two confirmation windows equally and resamples complete triples within their sampling epochs. [Independent recheck](../component-streamed-product-register-seed-recheck/README.md)
