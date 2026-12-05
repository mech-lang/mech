# Terminal F64 output group retirement

An automatic-storage native phase can publish three result views with independent owner tokens. The complete-call consumer reads the results and closes the invocation heap while all three claims are live. Heap teardown recognizes the original group after validating its slots, reference counts, and charged bytes. Individual release remains available for a consumer that retires the results separately.

Complete consumers retire all three checked F64 results through one heap close. This removes three explicit releases and two discard scans after the results are consumed. The executed numerical instructions and the payload reservations are identical.

The original and decoded paths match in output bits, checked errors, allocation denial, and recovery in 12 artifact and boundary combinations. The stand-alone runtime passed 45 tests with group teardown enabled and 43 with the default grouping features.

| Boundary | Previous / C | Current / C | Speedup | 95% speedup interval |
|---|---:|---:|---:|---:|
| Complete call | 1.173× | 1.100× | +6.65% | +3.10% to +10.11% |
| Compiled entry | 1.054× | 1.050× | +0.41% | -2.55% to +3.14% |

The table pools four fresh 24-block confirmation comparisons. The prepared entry binaries match byte for byte.

A separate attribution build estimated that staging and packet assembly cost 0.166× C’s complete call and cleanup cost 0.107×. Its numerical phase cost 0.769×. These diagnostic medians have C’s complete call as their denominator.
