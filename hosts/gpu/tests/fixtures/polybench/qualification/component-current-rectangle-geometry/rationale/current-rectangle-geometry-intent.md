# Compact lowering for current rectangular ranges

Compact Mech can write a proved rectangular map in row-major order when the inner count is a literal. The source planner already proves a second form whose two inner range endpoints are current values defined outside the outer comprehension. The shared numerical map emitter supports that form. The compact adapter currently declines it, causing each column to build and transpose an intermediate row before the final block builder.

Bind the current endpoints once at the fresh outer header. Check the same inclusive/exclusive limits, the total element extent, and use one private canonical result bank. The body observes immutable source views until complete. A miss frees the private result before replay. Bounded storage retains the source allocation sequence.

The optimization-set Correlation program contains a current rectangle. Its accepted specialized diagonal path still has priority. A related shape-and-arithmetic witness exercises the general path, including non-unit starts, non-square geometry, failure late in evaluation, same-heap retry and bounded denial. Original and decoded outputs, standalone work counters and the full optimization set will establish impact before any holdout timing.
