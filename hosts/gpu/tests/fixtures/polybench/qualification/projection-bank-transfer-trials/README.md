# Paired memory transfers and register reuse in private projection

The sampled Mech profile uses the published Gram–Schmidt Object, and its prepared C control has the strict kernel bytes pinned by the published calibration. Both sample periods put about 95% of the Mech timed-region samples in the private numerical phase. The four-column tiles revisit the same residual vectors after the ordered projections finish.

The first candidate combines adjacent, nontrapping 16-byte transfers in the admitted four-column tile. The second keeps a bounded suffix of the tile's input vectors available for their residual stores. Those disjoint stores execute first to release the registers. Both candidates preserve the arithmetic and match normal and exceptional outputs in source and decoded artifacts.

| Variant | Executed vector bank transfers | Vector values read | Vector values written | Paired loads | Paired stores | Code bytes | Frame bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Published comparator | 12,810 | 8,400 | 4,410 | 0 | 0 | 3,532 | 592 |
| Paired transfers | 6,832 | 8,400 | 4,410 | 3,920 | 2,058 | 3,312 | 608 |
| Register reuse | 6,048 | 6,832 | 4,410 | 3,136 | 2,058 | 3,280 | 608 |

The reached counts come from the same generated Object in each artifact form. The first trial pools four and the second pools eight fresh, balanced 24-block comparisons against strict C with the source programs unchanged.

| Variant | Boundary | Previous / C | Trial / C | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Paired transfers | Complete call | 1.199× | 1.212× | -1.11% | -3.58% to +1.01% |
| Paired transfers | Compiled entry | 1.154× | 1.145× | +0.79% | -1.83% to +3.26% |
| Register reuse | Complete call | 1.247× | 1.243× | +0.33% | -2.08% to +2.24% |
| Register reuse | Compiled entry | 1.134× | 1.128× | +0.54% | -1.13% to +2.44% |

The paired schedule executes 5,978 fewer vector transfer instructions and moves the same number of bytes. Register reuse removes another 1,568 residual vector reads, totaling 25,088 fewer bytes read, and adds no vector stack transfers. The matched confidence intervals cross zero at both timing boundaries for both trials. The published compiler remains selected. The interrupted entry batch was repeated under its original plan after clearing disk space. Only the complete execution of that batch contributes to the reported estimates.

Each confirmation has an independent verifier for the worker fingerprints, process outputs, ratios and paired intervals.
