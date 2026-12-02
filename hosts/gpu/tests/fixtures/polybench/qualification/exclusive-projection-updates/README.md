# Exclusive projection updates with exact rollback

The compact compiler updates a fixed-row residual matrix directly when it proves its registered owner is exclusive and disjoint from every other input and output. Each updated column is independent of the other columns. The kernel saves the original bits it already loaded for subtraction. On a failed arithmetic check it restores all overwritten cells before ordinary source execution resumes. Other simultaneous reads finish against the prior matrices before the first residual store. Other output banks remain private until checks pass. Larger streamed shapes keep the prior staged schedule.

| Gram–Schmidt MINI | Previous | Candidate |
| --- | ---: | ---: |
| Completed projection transitions | 29 | 29 |
| Residual cells updated | 8,120 | 8,120 |
| Successful scratch-to-A publication | 64,960 B | 0 B |
| Old A bits stored for recovery | 0 B | 64,960 B |
| Journal bytes read on success | 0 B | 0 B |
| Heap requests | 4 | 4 |
| Cumulative heap reservation | 17,056 B | 17,056 B |
| Code bytes | 40,392 | 40,628 |
| Stack bytes | 30,304 | 30,240 |

Moving the store into the computation removes a separate traversal and 8,120 reads of staged output. The journal still writes each old value once. Source-work accounting records the new stores at source 48 and the former publication at source 171. Q’s selected publication still copies 4,640 B.

The fresh guarded baseline and combined candidate match all 2,100 MINI output words in both source forms, including their score and observer Objects. The native tests include an independent 6×4 program, perturbed data, prefix iteration counts, shared borrowed inputs, checked late failure and retry, zero norm, and late overflow. On late overflow the candidate saved 4,160 B and restored 4,160 B. It replayed the original result bit for bit, including its nonfinite values. Eighty bounded calls matched the previous status and origin, result bits, and storage counters. The focused JIT regression injects faults before any change, after a complete SIMD tile, before the final scalar tile, and after that scalar tile's store.

The previous profile sampled an earlier Object at two periods. Its A publication loop accounted for 13.90% and 14.10% of warm compact-entry samples. The guarded baseline retains the corresponding 20-instruction loop at offsets 11,848–11,927 with equivalent instructions, and emitted work confirms the copied bytes above. Those historical sample shares are not time measurements of this trial.

Run `python3 verify.py` to reconstruct the evidence from native results, compiler records and independent ordered reference arithmetic. On arm64 macOS, `python3 verify.py --replay` also checks the archived actors against their raw process output. The archive contains both source forms, linked native actors, exact inputs and outputs, compile/build records, the implementation snapshot, native tests, and the predeclared physical prediction.
