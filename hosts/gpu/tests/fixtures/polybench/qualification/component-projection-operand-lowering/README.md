# Keep private projection operands in their admitted forms

The AArch64 memory matcher uses a row displacement directly when a shared base was placed for repeated consumers and the displacement fits. The scalar multiply rule consumes a packed right-hand lane without extracting it into a separate live register. It preserves the operand order of Cranelift multiplication. The projection reaches the packed path through its private deferred-residual proof, which replays exceptional results with the original source.

Exact F32 and F64 execution verified 600 products, including two NaN operands, signed zeros, subnormals and infinities. Original and decoded Gram–Schmidt Objects agree on ordinary outputs, alternate dimensions, partial updates, and exceptional replay. The complete actor census covers 30 original and 30 decoded programs against the selected compiler.

| Executed work per standard Gram–Schmidt call | Previous | Selected |
| --- | ---: | ---: |
| Integer additions | 15,099 | 584 |
| Scalar multiplies by a packed lane | 0 | 600 |
| Vector stack transfers | 525 | 0 |
| Private phase instruction bytes | 4,864 | 3,532 |
| Private phase frame bytes | 720 | 592 |

Each boundary uses four independent fresh matched confirmations.

| Boundary | Previous / C | Selected / C | Speedup | Paired 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.298× | 1.232× | +5.42% | +1.75% to +7.85% |
| Compiled entry | 1.190× | 1.114× | +6.85% | +3.98% to +9.46% |

Run `python3 verify.py` to check the actors, process outputs, intervals and native-work receipts.
