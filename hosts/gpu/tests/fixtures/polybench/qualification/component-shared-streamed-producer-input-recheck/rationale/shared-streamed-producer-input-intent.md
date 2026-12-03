# Share the input vector in paired streamed producer dots

Complete-call ATAX parity now uses two completed source rows per destination update. Both producer dots currently traverse the same right-hand vector in separate loops. Advance both left pointers and a single right pointer through one paired-term loop. There are still two independently ordered sums. Each vector pair supplies the original two multiply results and ordered scalar additions to each sum, including the positive-zero initial accumulators and the single-term tail.

The shared load should remove 378 reached vector reads from the right-hand input in the fixed optimization case. It also halves the producer loop countdown and branches for these eighteen two-row batches. The established destination update and all allocation, packet and validation work stay the same in this component comparison.
