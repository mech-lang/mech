# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 0.965× | 0.913× | +5.61% | -2.68% to +16.51% |
| correlation | screen | entry | 1.000× | 1.005× | -0.47% | -7.29% to +8.10% |
| correlation | confirm | whole | 0.983× | 0.860× | +14.27% | +8.07% to +17.62% |
| correlation | confirm | entry | 0.917× | 0.888× | +3.30% | +0.00% to +12.23% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain source-proved coefficient placement. Two fresh paired confirmations establish faster Correlation at both primary boundaries. The other optimization workers match byte for byte.

Both unchanged Mech source forms reached 448 executions of each former row-invariant coefficient instruction. The new code reaches 14 for the paired mean and variance divisions, variance square root, threshold comparison and selection, and denominator multiply. The invocation-wide scalar square root reaches one execution. Per-cell division still reaches 448 vector instructions. The paired centering and normalization loop bodies have no vector stack accesses. The entry frame grows by 32 bytes for the two loops' surrounding values. The byte-identical Covariance Object already reaches 14 mean divisions. Original and decoded witnesses matched the accepted build across 360 raw-bit and error comparisons, including zero signs, NaNs and resource denial.
