# Batch two completed producer dots per output pass

The admitted single-column streamed product already eliminates the intermediate array. Each completed producer dot then reads and rewrites the entire destination. Two consecutive producer rows can finish their existing ordered dots and share a destination pass. Each destination still observes the same initial zero and the same sequence of scalar products and additions.

The first contribution seeds the destination in registers. The remaining shared rows are paired, with an odd final row using the single-row path. This admits arbitrary checked geometry and uses existing pointers and output storage. The strict C executable also streams contribution rows, while its fixed output columns let it unroll each update. The prospective ATAX work reduction is 378 128-bit output loads and 378 128-bit output stores, with the same dot and update arithmetic.
