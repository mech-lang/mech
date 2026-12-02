# Consecutive transpose and ordered dot-product work

A completed comprehension owns a canonical result bank. When two consecutive transposes use that bank and the intermediate has a sole use, the compiler keeps the same backing through both operations. The runtime checks the shape at each source site. Separate tests cover borrowed and escaped inputs, empty and rectangular shapes, nonfinite words, and exact allocation refusal on bounded storage.

Deriche exercised both pairs on the original and decoded compiled entries. All 4,096 returned words matched. The same linked entry with counters recorded four avoided transpose passes, 16,384 fewer cells materialized, and 131,072 fewer requested bytes. It went from six payload requests to two. The archive includes the exact timed strict-C controls and both uninstrumented and instrumented Mech Objects.

| Dot-product region | Integer multiplies per call before | After | Loop latch executions before | After |
| --- | ---: | ---: | ---: | ---: |
| ATAX | 1,676 | 0 | 838 | 419 |
| Covariance | 4,480 | 0 | 2,464 | 1,232 |
| Doitgen | 2,880 | 0 | 1,440 | 720 |
| 3mm | 5,664 | 0 | 2,832 | 1,416 |

The pitched dot code carries validated operand addresses and processes two consecutive terms on a loop iteration. Each output keeps its own sum, with the original rounding and addition order. Counting uses the same emitted Object as the timed path. The verifier checks the probe opcodes against its machine text, decodes the per-site execution counters, and compares the complete returned words with the untouched worker.

Run `python3 verify.py` to check the archive, exact counters, and original and decoded output equivalence. The archive contains physical work observations. The separate paired studies measure elapsed performance.
