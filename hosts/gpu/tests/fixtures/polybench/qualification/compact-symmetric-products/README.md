# Symmetric ordered products on the compact entry

The covariance and correlation programs both compute a 28 × 28 product of a transposed 32 × 28 matrix with itself. Compact's previous shared four-row kernel computed all 784 ordered dots. A source proof now identifies the identical physical operand before lowering and computes 406 dots, one for each diagonal or unordered pair. The triangular kernel reuses the existing ordered SIMD dot emitter. A NaN in a value destined for reflection resumes the ordinary product in the same private output buffer, preserving operand-order-dependent payloads. The output is published after completion.

| Independently checked quantity | Covariance | Correlation |
|---|---:|---:|
| Strict C multiply terms in this product, from its unchanged loops | 12,992 | 12,096 |
| Previous compact multiply terms per call, counted natively | 25,088 | 25,088 |
| New compact multiply terms per call, counted natively | 12,992 | 12,992 |
| Verified unchanged output words per call | 784 | 784 |
| Lower bound on previous warm entry time in the product, sampling period 127 / 223 µs | 70.36% / 71.42% | 35.04% / 34.83% |

Strict C correlation sets each diagonal to one without a dot. The Mech source computes those 28 dots before a later map sets the diagonal. Each ordered dot uses increasing source row order, separate rounded multiply and add, and the same initial zero. Samples describe the complete prepared ordinary entry with a hot, repeated invocation. Each diagnostic validates the same finite inputs and output against the qualified fixture. Timed speedups are reported separately by the paired boundary campaign.

Both original and decoded forms produced the same Object within each compiler. The original and decoded workers returned identical complete output bits to the comparator on both warm and actual calls. The general machine-kernel differential covered sizes 0 through 11 and inner dimensions 0, 1, 2, 5 and 17. It included mixed finite values, signed zero, denormals, distinct quiet/signaling NaNs, infinities, overflow, private result canaries and unchanged inputs. The source selection test additionally exercised distinct operands and a transpose escaping to the caller.

`before` and `after` contain SHA-bound source maps, original Objects, native disassembly, and per-instruction execution counts. `count-terms.py` links each unmodified Object against the ordinary worker and dormant counter stubs. The counted diagnostic redirects only four-byte product FMUL instructions to private stubs. Each stub preserves live integer and SIMD state, executes the displaced instruction and resumes at the next original PC. The script checks instruction identity, checks that restoring the displaced words reproduces the identical full linked function, and requires complete stdout equality across the untouched qualified worker, the dormant-counter control, and the instrumented worker. The measured workers contain none of these probes. All successful primary numerical checks are in the arm receipts. The physical count covers original and decoded through their identical Object hash. General synthetic numerical and source-selection test results are in `selected-tests.txt`.

Attribution of correlation includes its untagged load at byte offset 10,496, the target of the product loop's backedge at 10,656. The raw source-map share is only 11.42% / 11.22%. The separately retained tight-loop disassembly proves which native operation owns those samples; other untagged PCs are excluded. Use `python3 verify.py` to recalculate term totals and sample fractions from this package.
