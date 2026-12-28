# Pointer-carried SIMD for a reflected private update

An admitted reflected prefix represents disjoint two-cell components. Two neighboring low cells and the two reflected high cells can share the same vector iteration. Loading all four original cells before either store keeps every read simultaneous. The compiler carries low and high pointers, counts down the complete four-cell groups and uses the existing ordered scalar work for the remaining pair, center and endpoint.

The packed body preserves the addition operand order and uses separate multiplication and addition. A source scale on the left may move to the right when a one-time runtime check proves it finite. A nonfinite scale uses the original scalar arithmetic, which preserves the source selection of a NaN payload. Logical resource obligations and private publication follow the same source transaction.

Measure this schedule against the exact floating-point register-lane candidate with the scalar reflected update, using the same ordered dot, coefficient calculation, allocation and boundaries.
