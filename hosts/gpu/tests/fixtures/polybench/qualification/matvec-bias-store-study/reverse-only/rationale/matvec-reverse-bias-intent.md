# Apply the reverse matrix-vector bias where its tile completes

The shared product keeps the reverse sums in SIMD registers. Use the private original input view to add the bias in source operand order before the existing reverse result stores. The forward result keeps its completed two-lane bias pass and the existing column schedule. Count 40 eliminated result reads and 40 stores for MVT. Verify the exact original and decoded finite and exceptional behavior, then compare against the published register-seeded compiler.
