# Gram–Schmidt exclusive projection update

The compiler keeps the projection in registers and uses checked private stack banks for Q, R and A. The compact entry takes this path for 29 of the 30 MINI pivots. Ratios below are Mech time divided by the C time from the same 24-block comparison. Speedup is previous Mech divided by candidate Mech, minus one.

| Gram–Schmidt timing boundary | Previous / C | New / C | Speedup | 95% interval for speedup |
| --- | ---: | ---: | ---: | ---: |
| Ordinary whole call, screen | 9.586× | 5.520× | +73.7% | +60.3% to +88.4% |
| Ordinary whole call, confirmation | 10.074× | 5.531× | +82.1% | +57.3% to +88.1% |
| Prepared compact entry, screen | 8.955× | 5.349× | +67.4% | +62.2% to +75.7% |
| Prepared compact entry, confirmation | 9.024× | 5.297× | +70.4% | +60.2% to +78.9% |

The ordinary Mech call charges binding already-available inputs, constructing the heap and output, computation and cleanup. The complete C control runs the original strict kernel against bound, mutable A, R and Q. No temporary matrix is required by this C kernel. Both arms restore inputs and inspect all 2,100 returned words outside their timers. The prepared comparison starts with Mech packets and heap ready, stops immediately on return, and uses the pinned upstream C kernel as its denominator.

The allocator probe counted 38 system allocation calls and 46,400 allocated bytes in each complete Mech call. The compiler reduced logical payload requests from 63 to 34, requested payload from 32,160 to 24,736 bytes, and emitted copy traffic from 93,360 to 89,880 bytes. Peak live payload measured 17,312 bytes in both arms. Generated function stack usage increased from 11,712 to 29,520 bytes and code size increased from 29,468 to 39,412 bytes.

All 30 programs agreed across both compilers and source/decoded forms. Changed inputs, independent geometry, aliases, late failure, overflow replay and retry are recorded under `qualification`. The `summary.json` contains unrounded estimates and both measurement boundaries. Each stage retains 72 observations. The whole-call archive includes per-process output. The prepared observations retain each process’s output digest.

The initial projection test filter passed 27 of 28. After updating its stale structural ABI expectation, the canonical filter passed all 28. The repository-wide unsafe-boundary audit still reports a preexisting allowlist issue in append_store_pairs/tests.rs. The test and audit transcripts are in `tests`. Run `python3 verify-published.py` to verify the packaged manifest and reproduce the four estimates and intervals from the raw observations.
