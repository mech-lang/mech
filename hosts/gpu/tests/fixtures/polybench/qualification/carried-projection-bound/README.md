# Checked operand ranges for ordered projection updates

The compiler can prove that a complete fixed-row projection is finite before it writes the residual matrix. For an eligible call it checks every fresh normalized factor has magnitude below 2. A first traversal can seed a bound of 2^513 on the relevant source cells. These checks use the IEEE-754 exponent bits and preserve signed zeros, finite subnormals and NaN payloads on fallback. Checked shape, ownership, nonoverlap, norm and source-replay rules still apply.

For a source cell bound S and at most m = 24 products, the ith ordered partial sum has magnitude at most 2iS. Each such upper bound is exactly representable throughout the admitted exponent range. Scaling and subtraction leave each residual at most (4m+1)S, below 128S. Each certified update consumes seven exponent bits. Each checked tail header consumes the previous fact. Only a committed residual transported through a proved six-word carrier field can reissue it. An empty suffix, omitted transition, or failed journaled route cannot refresh the bound. A larger suffix or depleted exponent budget needs a new seed.

| Gram–Schmidt MINI, ordinary entry | Previous | Candidate |
| --- | ---: | ---: |
| Completed fused projections | 29 | 29 |
| Projections accepting the range proof | 0 | 29 |
| Input words inspected by the proof | 0 | 1,120 |
| Residuals computed by the transition | 8,120 | 8,120 |
| Old residual bytes saved for rollback | 64,960 B | 0 B |
| Payload requests | 4 | 4 |
| Cumulative heap reservation | 17,056 B | 17,056 B |
| Emitted machine code | 40,628 B | 44,272 B |
| Object file size | 42,872 B | 46,512 B |
| Reported stack frame | 30,240 B | 30,208 B |

Of the 1,120 input words inspected, 560 are fresh q factors and 560 are A words from the first matrix scan. The remaining 27 nonempty transitions reused that bound. The final empty suffix made no reads. Against the previous repeated-scanning experiment, the change removed 7,840 A inspections. Against accepted journaled execution it removes the 64,960 B backup traffic and the finite masks for 406 coefficients and 8,120 residual cells. Input and reuse counts are measured. The bypassed-mask count follows from the source-proved selected geometry.

The native same-backing source variant skipped one outer iteration, entered a fresh header and reseeded the A bound. Both source forms recorded 25 reuses and 1,620 input inspections. Adding a branch after the projection kept its existing journaled transition at site 48 and disabled the carried-bound optimization. Swapping the outgoing tuple field or replacing the banks on an alternate arm failed the underlying projection prerequisite. Those two refused variants emitted byte-identical Objects to the accepted compiler. Every modified program matched all 2,100 output words against that compiler. The targeted JIT regression also checks suffix expansion and exhaustion of exponent headroom.

Source and decoded Objects match across the original and renamed geometries, changed data, shared input storage, partial runs, and checked failure and retry. The high-magnitude finite case and late overflow still exercise the previously accepted journaled path. It saves and restores 4,160 bytes on late overflow, after which ordinary execution recovers the exact earlier bits for all 2,100 outputs. The focused native JIT checks both sides of the magnitude thresholds, odd and even widths, signed zero, subnormals, NaN, infinity, and an empty suffix with no readable factors. Eighty bounded calls compare exact result, error origin and storage accounting against the preceding compiler.

Run `python3 verify.py` to recompute the work counts and independent ordered reference from the archived observations. On Darwin arm64, `python3 verify.py --replay` reruns the archived workers and checks raw output byte for byte. Compilation source, test and build logs, both emit modes, original and decoded native Objects and actors, data and qualification scripts accompany the raw results. The executions in this package are untimed.
