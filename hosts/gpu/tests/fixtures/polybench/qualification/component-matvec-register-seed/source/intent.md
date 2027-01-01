# Seed shared forward matrix-vector sums in registers

For each admitted pair of ordered forward and transposed matrix-vector products, the first column tile starts every forward sum at positive zero and stores the completed partial sum. Later tiles read those stored partial sums. The paired, scalar and full-tile paths retain the exact multiply and add order and initialize the entire forward output before any read. The automatic compact entry can reserve its final output banks without a zero fill.

Count removed heap zero writes and first-tile loads for BiCG and MVT. Check signed zeros, shared inputs, native source replay, the single-column route, and widths around both the pair and eight-column boundaries. Measure both programs using fresh compiler A/B and strict C controls after verifying the five existing complete-call winning executables. MVT's separate bias loops remain part of this experiment's controls.
