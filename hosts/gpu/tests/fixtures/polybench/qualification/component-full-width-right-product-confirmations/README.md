# Matched full-width right-product confirmations

The scoped optimization retains one full SIMD row in registers across the ordered reduction. The table pools four independent confirmations using the same compiler and linked actors, with 96 matched triples per boundary. All comparisons use fresh strict C and only the optimization set. [Initial full-row comparison](../component-full-width-right-product/README.md)

| Program | Boundary | Previous Mech/C | Selected Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| 3mm | Complete call | 1.019× | 0.913× | +11.54% | +6.37% to +17.30% |
| 3mm | Compiled entry | 1.261× | 2.190× | -42.42% | -49.90% to -33.30% |

The complete-call gain and prepared-entry regression are both supported. The outlined and spill-forwarding repairs gave up the complete-call gain. The full-suite selection uses the complete-call parity objective and records the prepared-entry regression. [Early outline](../component-outlined-right-product/README.md) · [Source-order outline](../component-source-order-outlined-right-product/README.md) · [Spill forwarding](../component-vector-spill-forwarded-right-product/README.md)

Each new comparison directory contains an independent verifier for its exact actors, observations and reconstructed confidence intervals.
