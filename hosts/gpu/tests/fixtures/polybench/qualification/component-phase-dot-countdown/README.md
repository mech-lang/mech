# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| cholesky | screen | whole | 1.531× | 1.465× | +4.53% | -1.30% to +8.75% |
| durbin | screen | whole | 1.270× | 1.297× | -2.10% | -11.02% to +6.95% |
| cholesky | screen | entry | 1.429× | 1.371× | +4.23% | +2.31% to +7.14% |
| durbin | screen | entry | 1.258× | 1.210× | +4.00% | -1.29% to +13.49% |
| cholesky | confirm | whole | 1.535× | 1.488× | +3.15% | -1.97% to +10.02% |
| durbin | confirm | whole | 1.161× | 1.189× | -2.29% | -6.82% to +4.80% |
| durbin | confirm | entry | 1.283× | 1.316× | -2.52% | -9.96% to +9.31% |
| cholesky | confirm | entry | 1.388× | 1.289× | +7.64% | +4.93% to +10.98% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the measured ordered-fold countdown. Cholesky’s scoped compiled entry gains 7.64%, and Durbin removes 1,064 executed pair-body instructions. The identical Durbin actors show a gain across the two earlier confirmations and an inconclusive slowdown in the scoped confirmation. All eight prior optimization winners retain their exact accepted executables, including ATAX.

## Reached work and recovery

The ordered paired-fold backedge tests the new counter directly. On both emitted source forms, probes record 380 reached pairs in Durbin. The executed pair bodies fall from 5,244 instructions to 4,180. The ARM64 loop uses a decrement and conditional backward branch. The strict C kernel uses two additional load writebacks and takes 3,420 instructions in the same pair bodies.

The first broader comparisons bind the exact Cholesky and Durbin actors preserved by the scoped change. Their pooled compiled-entry results are Cholesky 1.404× to 1.350× C (+3.95%) and Durbin 1.310× to 1.246× C (+5.16%). Their respective 95% intervals are +0.81% to +7.01% and +1.30% to +7.99%. The scoped compiler also restores the accepted ATAX executable in both forms. [Broader comparison](../component-ordered-dot-countdown/README.md) · [Independent broader confirmation](../component-ordered-dot-countdown-recheck/README.md)
