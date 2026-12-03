# Reuse forward partial sums across larger shared matrix-vector tiles

The compact forward and transposed matrix-vector outputs share their matrix
traversal. The ordered eight-column tile writes its forward partial sum for
each row, reloads that sum at the next tile, and walks the reverse-factor
vector again. The AArch64 emitter can combine two full tiles in one pass
using the existing two-row SIMD body and eight reverse accumulator pairs.
At the BiCG and MVT training shapes this removes two full forward partial
write/read passes and two reverse-factor passes with unchanged matrix
reads and arithmetic. The existing eight-column, pair and singleton
schedules handle the remaining columns. Publication and the runtime are
unchanged. Use fresh accepted-compiler and strict C measurements.
