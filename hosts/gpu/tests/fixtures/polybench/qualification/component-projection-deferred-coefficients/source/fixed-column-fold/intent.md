# Fold an admitted fixed-column square directly

A small, fixed-height sum of squares over one column of a staged matrix
can retain the original ordered sum in registers. Prove the exact source
map and range, exact F64 bank, and current column extent. Bounds are
admitted once and each reached row is loaded once. The full phase still
falls back on a nonfinite sum. Compare this route with the published
packed-projection compiler on both timing boundaries.
