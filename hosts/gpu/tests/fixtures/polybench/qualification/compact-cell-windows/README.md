# Checked rectangular reads in compact numerical code

The compiler recognizes a pure expression whose matrix reads share a current view and constant row and column offsets. It proves a rectangular footprint for the reads and the intermediate integer calculations. At runtime it checks that footprint, forms a common origin and loads each value in the original arithmetic order. Inputs that miss the check execute the original source operations from the first affected site.

In Seidel-2D, one interior update went from 108 to 73 AArch64 instructions along the successful path. The conditional branches guarding arithmetic, reads and the store fell from 12 to 2. The nine data loads and eight ordered additions remain. The independent complete-call confirmation went from 2.464× to 2.399× strict C (+2.72%). The compiled entry went from 2.472× to 2.418× (+2.23%).

Both compilers ran a separate 5-by-7 source with nonfinite inputs, updates that read a neighbor just written, out-of-range rows and columns, a late bounds error and immediate retries. The two compilation forms and three storage limits agreed on every returned bit, status and error origin. Run `python3 verify.py` here to verify the matched results from the archive. From the repository root, `python3 hosts/gpu/tests/fixtures/polybench/qualification/compact-cell-windows/edges.py /tmp/unique-output /path/to/polybench_qualification` repeats the linked checks on a local compiler.

[Steady-path instruction counts](instruction-trace/README.md) · [Fresh screen and confirmation](../window-and-fold-training/seidel-2d/README.md)
