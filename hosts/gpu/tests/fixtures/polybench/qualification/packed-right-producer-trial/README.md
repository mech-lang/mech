# Packing the producer of a right-hand matrix operand

The alternate compiler computes the private right operand of the final product with the existing four-row SIMD schedule for complete bands. It stores this right operand in the dense layout expected by the consumer. The original kernel handles the remaining two rows and any shape that declines packing.

The 3mm arithmetic executes 34,032 reduction-body instructions, down from 41,136, with the same 10,800 paired multiplications and ordered additions. The extra packing executes 1,008 instructions, including 192 vector loads and 192 vector stores. The 2mm Objects and its two timing workers match the selected compiler in both forms.

Original and decoded programs match across 42 geometries and value patterns under three storage policies. These include empty shapes, odd-width fallback, the maximum packed reduction length, row tails, signed zeros, exceptional values, and allocation denial.

| Timing boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.097× | 1.162× | -5.57% | -17.76% to +6.11% |
| Compiled entry | 1.206× | 1.247× | -3.35% | -14.49% to +7.08% |

Both pooled intervals include zero. The existing compiler remains selected.

The repeated entry confirmation was restarted after a disk-space failure. The final report uses both complete 24-block confirmations. No holdout programs were timed.

Run `python3 verify.py` from each comparison directory to recompute it. The compressed patches preserve the exact experimental source.
