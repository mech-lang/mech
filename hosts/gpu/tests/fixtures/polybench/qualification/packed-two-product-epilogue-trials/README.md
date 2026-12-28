# Packed arithmetic for a two-product epilogue chain

A proved producer with a scalar-only epilogue stores its sole-use output in four-row packed bands. The consumer reads that layout directly. Its finish restores ordinary row order and applies the original pointwise expression. Both paths preserve positive-zero initialization, each multiply and add, and the source operation order.

The compact source and decoded workers matched the selected compiler on 720 edge invocations per arm. The checks include exceptional data, zero and short reductions, odd widths, the scratch limit, bounded allocation, and refusal.

| Reached work per standard call | Selected | Inline | Outlined |
| --- | ---: | ---: | ---: |
| Numerical loads | 8,472 | 3,592 | 3,592 |
| Load and replicate | 6,624 | 0 | 0 |
| Lane multiplies | 0 | 6,624 | 6,624 |
| Total F64 vector multiplies | 6,960 | 6,960 | 6,960 |
| Total F64 vector additions | 6,816 | 6,816 | 6,816 |
| Integer compares | 1,928 | 91 | 84 |
| Reached arithmetic function frame bytes | 8,256 | 8,288 | 2,128 |

Ratios use fresh strict C measurements. Each row combines two 24-block confirmations.

| Compiler | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| inline | Complete call | 1.335× | 1.366× | -2.31% | -11.38% to +6.96% |
| inline | Compiled entry | 1.596× | 1.861× | -14.25% | -20.46% to -7.93% |
| outlined | Complete call | 1.435× | 1.592× | -9.83% | -16.38% to -3.25% |
| outlined | Compiled entry | 1.688× | 2.148× | -21.40% | -27.00% to -17.30% |

The inline executable changed the arithmetic address while retaining the compiled entry address. With both arithmetic bodies at the candidate address and identical surrounding text, entry moved from 2.091× to 1.870× C (+11.77%). Moving the selected body to that surrounding layout changed its result from 1.651× to 2.091× C (-21.05%).

The outlined body was short enough to run in the original body’s address range. Its production entry went from 2.100× to 1.589× C when moved into the selected worker (+32.19%). The matched comparison at that address moved from 1.677× to 1.589× C (+5.59%, with an interval spanning zero).

The two production layouts slowed compiled entry, so the selected compiler remains in use. The original and relocated controls show why instruction counts alone did not predict these runs.

Static inspection and diagnostic relinking used optimization cases. The production executables supply both primary timing comparisons.
