# Preserve reduction coefficient placement

Keep each ordered mean and final normalization coefficient at its existing definition. Each coefficient serves all rows of the same column or SIMD column pair. Keep the shared scalar square root at its original definition before broadcasting. Preserve each ordered sum, per-cell division, threshold selection, NaN handling, and signed-zero behavior. Measure ordinary complete calls and compiled entry against the published compiler and fresh strict C.
