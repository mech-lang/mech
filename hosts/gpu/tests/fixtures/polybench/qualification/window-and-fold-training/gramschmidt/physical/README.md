# Checked operand ranges for ordered projection updates

The compiler can prove that a complete fixed-row projection is finite before it writes the residual matrix. For an eligible call it checks that every normalized factor has magnitude below 2 and every relevant source cell has magnitude below 2^513. These checks use the IEEE-754 exponent bits and preserve signed zeros, finite subnormals and NaN payloads on fallback. Checked shape, ownership, nonoverlap, norm and source-replay rules still apply.

With at most 24 terms, each rounded product has magnitude at most 2^514. Even allowing each successive rounded addition to double this bound, the ordered sum remains at most 2^538. The scaled coefficient and subtraction remain bounded by 2^540. These representable bounds hold for all IEEE rounding directions. The original multiplication, addition and subtraction sequence still computes each result. Larger streamed shapes use the existing staged schedule. Fixed-row calls outside the operand ranges use the existing journal and finite checks.

| Gram–Schmidt MINI, ordinary entry | Previous | Candidate |
| --- | ---: | ---: |
| Completed fused projections | 29 | 29 |
| Projections accepting the range proof | 0 | 29 |
| Input words inspected by the proof | 0 | 8,960 |
| Residuals computed by the transition | 8,120 | 8,120 |
| Old residual bytes saved for rollback | 64,960 B | 0 B |
| Payload requests | 4 | 4 |
| Cumulative heap reservation | 17,056 B | 17,056 B |
| Emitted machine code | 40,628 B | 44,228 B |
| Object file size | 42,872 B | 46,472 B |
| Reported stack frame | 30,240 B | 30,224 B |

Of the 8,960 inspected inputs, 560 are factors and 8,400 are matrix words. A backwards SIMD scan can conservatively examine the neighboring word immediately left of an odd-length suffix. That word is always in the same live row and never enters the dot or residual calculation. An empty suffix reads no factors or matrix cells. An accepted path avoids the per-lane finite masks for 406 coefficients and 8,120 residuals. The reported input counts and admissions come from executed source-work Objects. The number of finite checks bypassed follows from the ordered emitter and the measured selected geometry.

Source and decoded Objects match across the original and renamed geometries, changed data, shared input storage, partial runs, and checked failure and retry. The high-magnitude finite case and late overflow still exercise the previously accepted journaled path. It saves and restores 4,160 bytes on late overflow, after which ordinary execution recovers the exact earlier bits for all 2,100 outputs. The focused native JIT checks both sides of the magnitude thresholds, odd and even widths, signed zero, subnormals, NaN, infinity, and an empty suffix with no readable factors. Eighty bounded calls compare exact result, error origin and storage accounting against the preceding compiler.

Run `python3 verify.py` to recompute the work counts and independent ordered reference from the archived observations. On Darwin arm64, `python3 verify.py --replay` reruns the archived workers and checks raw output byte for byte. Compilation source, test and build logs, both emit modes, original and decoded native Objects and actors, data and qualification scripts accompany the raw results. The executions in this package are untimed.
