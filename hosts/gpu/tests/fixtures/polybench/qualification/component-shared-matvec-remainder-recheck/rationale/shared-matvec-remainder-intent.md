# Batch the remainder of shared matrix-vector products

For a row-major matrix shared by forward and transposed products, the existing eight-column schedule keeps the reverse sums in registers and carries forward sums through memory. After the full tiles it revisits every row separately for each remaining pair. Use one tile containing all remaining pairs after the seed tile. Its two-row SIMD schedule keeps each forward sum in registers across those pairs, and keeps reverse terms in the original row order. The scalar odd column retains its existing order and accesses. Signed zero, exceptional values, aliasing, and replay need to match the current compiler.

The optimization-set case with six remaining columns currently makes three tail sweeps of 42 rows. The proposed schedule makes one sweep of 21 row pairs. A fresh matched comparison covers both affected optimization cases and both measured boundaries.
