# Select a ten-column kernel only for full SIMD rectangles

Five packs per tile stay in registers during the two-row traversal. Use the
wider kernel only if it covers the full admitted rectangle, at least two tiles
fit, and the row count is even. The wider leaf emits no partial rows or
columns. All other shapes keep the existing eight-column and remainder
schedule. Compare the same aligned-result compiler and the unchanged strict C
controls. Verify that the normal rectangular case stays on its previous
schedule and the square case still needs one fewer complete traversal.
