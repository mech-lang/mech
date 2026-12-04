# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 0.914× | 0.919× | -0.49% | -7.14% to +7.00% |
| covariance | screen | whole | 0.796× | 0.758× | +5.04% | +0.79% to +10.24% |
| covariance | screen | entry | 1.018× | 1.019× | -0.01% | -6.49% to +7.81% |
| correlation | screen | entry | 0.878× | 0.883× | -0.53% | -4.62% to +2.19% |
| correlation | confirm | whole | 0.917× | 0.921× | -0.48% | -8.63% to +7.94% |
| covariance | confirm | whole | 0.727× | 0.721× | +0.88% | -4.20% to +7.03% |
| covariance | confirm | entry | 1.033× | 1.014× | +1.86% | -3.66% to +5.52% |
| correlation | confirm | entry | 0.887× | 0.941× | -5.76% | -10.95% to -1.66% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Pooled confirmations

| Program | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| covariance | Complete call | 0.752× | 0.728× | +3.29% | -1.04% to +7.26% |
| covariance | Compiled entry | 1.014× | 1.002× | +1.17% | -3.00% to +4.03% |
| correlation | Complete call | 0.909× | 0.911× | -0.25% | -4.85% to +4.80% |
| correlation | Compiled entry | 0.899× | 0.909× | -1.05% | -4.72% to +1.88% |

A scalar divisor is already in one word. It preserves the shape of its matrix dividend and has no payload that can alias that matrix. A last-use private F64 dividend remains eligible for the existing exclusive-owner and capacity checks. Bounded calls keep their source allocations.

Covariance reduces its requests from five to three. The eliminated allocations are the 224-byte mean vector and the 6,272-byte final matrix. Both original and decoded entries reach the same 406 two-lane divide instructions. Peak payload remains 13,440 bytes.

The Correlation Object also changes because its checked scalar-division fallback uses the same rule. Its ordinary fused route retains two requests and 13,440 requested bytes. The other 28 programs retain their Objects and both linked executables.

The comparison matches exact output and source error origins for 642 input and storage cases, including an independent Gram calculation and held, borrowed, and transposed dividends.

The matched intervals span zero at both boundaries. The published compiler keeps its existing division storage rule. [Independent confirmation](../component-covariance-scalar-dividend-recheck/README.md)
