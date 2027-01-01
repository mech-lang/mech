# Pair independent forward rows inside the existing column tiles

The sixteen-row register panel regressed both entries. Instrumenting the actual Objects counts 1,778 floating-point stack words transferred for BiCG and 2,032 for MVT in the new entries. The accepted entries have no floating-point stack reloads. The predicted savings of 138 BiCG words and 80 MVT words disappear in the spills.

Retain the eight-column traversal, factor reuse, reverse sums and bias pass. On AArch64, process two rows at a time inside the full column tile. The pair's forward sum travels in two independent F64 lanes. Each reverse sum adds the first row and then the second row, and each forward lane adds the two column terms in sequence. Positive-zero initialization and the existing scalar remainder are required. Verify the actual instruction and spill counts, then time both optimization cases against the same accepted compiler.
