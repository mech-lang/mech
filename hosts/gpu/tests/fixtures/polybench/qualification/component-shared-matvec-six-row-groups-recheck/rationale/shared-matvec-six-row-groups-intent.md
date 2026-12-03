# Keep six forward sums across a complete column traversal

Compare the current paired compact schedule with a smaller row-oriented
schedule on complete even-width rectangles whose height admits six-row
groups. The generated guard compares auxiliary factor and partial-result
traffic before selecting it. The first group seeds the reverse sum in
registers. Subsequent groups reload its checked private partial. Three SIMD
accumulators retain forward results for the whole width. Each numerical
output observes positive zero and the original ordered rounded terms.

The previous sixteen-row experiment reached spills. The six-row schedule
uses three packed sums and no per-column first-panel branch. Count the
reached memory operations and check for spills on the current actors.
