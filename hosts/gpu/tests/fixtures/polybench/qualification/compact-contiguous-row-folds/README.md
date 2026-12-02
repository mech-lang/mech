# Compact Cholesky row-prefix folds

A private numeric phase already held the progressively updated matrix in a unique bank. Across two independent signal sampling periods, that phase accounted for 98.55% and 98.43% of one warm complete compact entry with its input descriptors and heap prepared. The scalar dot-loop header alone accounted for 33.39% and 32.51%. Its body rebuilt the two row addresses and handled one multiplication per iteration. Compiling more of the host or allocating a different matrix would leave this measured work in place.

The compiler now recognizes a closed dot expression over two contiguous matrix rows. It checks the current fixed geometry, one-based rows, column interval, pointer span and original fold limits before reading. The existing resident SIMD kernel multiplies two adjacent terms at a time and feeds the result lanes, low then high, through the same ordered scalar sum. The new route returns the scalar directly to the enclosing phase. A failed guard or nonfinite sum takes the original checked continuation. The general path remains available for other index expressions and is used by the first materializing pivot as needed.

| Native quantity per ordinary call | Previous | Candidate |
|---|---:|---:|
| Scalar FMUL instructions reached | 10,660 | 400 |
| Two-lane FMUL instructions reached | 0 | 5,130 |
| Total scalar products represented | 10,660 | 10,660 |
| Numeric phase machine code | 2,716 B | 1,088 B |
| Numeric phase stack | 1,456 B | 112 B |

The two source sites are 35 and 78. Their 780 nonempty row prefixes at the MINI dimensions keep every required term and its accumulation order. Strict C subtracts each product directly from A in its original in-place Cholesky loop. The Mech program starts its sum at +0 and subtracts the whole sum once. The two operations can round differently, so comparison with strict C uses the established suite tolerance. Both Mech compilers returned identical bits for all 1,600 output cells in both source forms and both calls.

The 7×7 fixture exercises 19 cases per original and decoded form in each compiler. An independent scalar oracle checked finite changes, both prefix parities and zero to seven pivots. NaN payloads, infinity after arithmetic overflow, zero diagonal and a short live width reproduced the previous output and status bit for bit. Three bounded allocations failed at origin 98 with an unchanged visible output. A single exact-fit record with 392 bytes sufficed. An out-of-range pivot failed at origin 52. All input matrices remained unchanged and retry returned the expected result.

The instruction trace used a separate diagnostic binary for each compiler. The probe redirects the selected native FMUL instructions from both the ordinary root and the numeric helper, counts each execution, executes the displaced instruction with the original registers and resumes. Restoring the redirected instruction words reconstructs the original measured numerical text. The traced and untraced calls returned identical complete stdout. Hardware term counts are independent of the analytic size formula. The paired complete-call and compiled-entry campaign reports fresh timings separately. Run `python3 verify.py` to check term counts, numerical identities, stack and code sizes, sampled shares and generic witnesses.
