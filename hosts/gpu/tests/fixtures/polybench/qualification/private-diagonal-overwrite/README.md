# Compact diagonal overwrite

The ordinary linked Correlation Object now publishes the exclusive product owner after writing 28 diagonal cells. Both original source and decoded bytecode matched all 784 reference cells. Correlation and Covariance use the same complete compact ABI and input packets on each arm.

| Physical work on the fixed input | Previous | Candidate |
|---|---:|---:|
| Correlation payload requests | 46 | 11 |
| Correlation cumulative requested bytes | 56,928 | 29,376 |
| Correlation heap-growth copied bytes | 6,944 | 0 |
| Correlation peak live payload bytes | 17,280 | 14,560 |
| Covariance payload requests | 5 | 5 |
| Covariance cumulative requested bytes | 20,160 | 20,160 |
| Covariance peak live payload bytes | 13,440 | 13,440 |

The source-attributed diagnostic recorded 28 private column allocations at site 61, six outer-builder allocations at site 64 and one final canonical allocation at site 34 on the previous compiler. All three sites disappeared from the candidate's executed work. It dispatched once at source header 38 and recorded 28 selected stores. The uninstrumented and instrumented heap totals agree on both compiler arms. The Covariance Object is byte-identical across arms.

The actual Correlation source and four generic sources exercised 240 dynamically supplied inputs or bounded workspace cases per compiler, across both artifact forms. The same compiled Object processed square and rectangular input, crop and mismatched geometry, zero and oversized ranges, nonfinite payloads, signed zeros, a retained result across failure, and recovery. Escaping source values, raw borrowed input and transposed element reads kept their source execution. The bounded allocator preserved request counts, byte counts, copies, status, source origin and previously returned contents. Releasing the retained result restored the workspace for a fresh successful synthetic call.

Run `python3 verify.py` to verify the archive, compare the recovered results, and check source attribution. Run `python3 verify.py --replay` on Apple Silicon macOS to relaunch both arms' native workers and compare their recorded stdout and stderr byte for byte. The archive includes Object files, metadata, executable witnesses, source, runtime, inputs, per-site counts, build and test logs. To regenerate Objects with a matching compiler, the fixture runner is `diagnostic/run-work.py CHECKOUT DRIVER NEW_DIRECTORY correlation covariance`. The generic runner is `validation/run.py previous DRIVER` followed by `validation/run.py candidate-corrected DRIVER` with `MECH_CHECKOUT` naming a corresponding Mech checkout.
