# Reuse each left term across four dense output columns

The wider four-row tile has two packed accumulators per row and two right-vector loads per source term. It reuses each left broadcast for four output columns. The original term loop retains fused broadcast loads, positive zero and the same ordered arithmetic.

The schedule is selected for automatic dense product chains with private storage, no transpose and no fused epilogue. It enters only where four rows and four columns are admitted. The existing row and column fringes handle the remainder. Check dynamic source and decoded results, reached four-column work, both 2mm hashes and fresh matched timings for 3mm.
