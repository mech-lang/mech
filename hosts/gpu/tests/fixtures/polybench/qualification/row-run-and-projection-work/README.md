# Native work in Seidel-2D and Gram–Schmidt

Each diagnostic counted instructions reached by the ordinary compiled program for two consecutive calls and checked every returned word against strict C. Original and decoded forms agreed. The scored complete-call and compiled-entry executables, and their linked Objects, match across the isolated and integrated candidates.

| Seidel-2D per complete call | Accepted | Row run |
| --- | ---: | ---: |
| Matrix load instructions | 259,920 | 91,212 |
| Tagged sweep dispatches | 29,659 | 1,541 |
| Numerical updates | 28,880 | 28,880 |
| Private numerical updates | 28,878 | 28,878 |
| Native instructions on a continuing interior cell | 73 | 24 |

The new worker admitted 760 rows. Six seed loads per row and three new loads on each private cell supplied 91,194 matrix loads. Two ordinary cells added 18. The stored floating-point result feeds the middle-left term of the next cell across all 28,118 within-row continuations. The pinned strict C trace uses 19 instructions with the same three new loads, eight ordered additions, one division and one store.

| Gram–Schmidt selected long vector blocks per complete call | Accepted | Carried range proof |
| --- | ---: | ---: |
| Executed instructions | 78,008 | 60,956 |
| Load instructions, including spills | 18,816 | 20,174 |
| Store instructions, including spills | 8,036 | 4,116 |

The accepted dot and residual blocks each ran 196 times. The candidate executed a single 303-instruction block 196 times and a 112-instruction range-scan block 14 times. Its fallback dot and residual blocks were never reached on MINI. Counts cover basic blocks containing at least eight vector multiplies, subtractions, mask comparisons or bitwise-and operations. They exclude scalar tails, the short factor checks, runtime and other blocks. Independent source-observed execution recorded 1,120 range-operand reads, 29 certificates and 27 reuses.

Run `python3 verify.py` to check the portable archive. It verifies both source forms, native Object and matched actor identities, all 1,600 or 2,100 output words per call, native probe counts and straight-line block weighting. The archive retains full native disassemblies, source-linked counting receipts, instrumentation source and the separate strict C profiles at two sampling periods. These instruction counts have no elapsed-time observations.
