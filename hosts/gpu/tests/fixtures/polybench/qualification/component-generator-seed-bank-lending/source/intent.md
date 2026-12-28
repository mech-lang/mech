# Reuse a generator's private state-seed bank

Deriche's closed generator builds both state seeds in private banks, then copies each seed into a writable child bank before running the recurrence. In the MINI geometry the two orientations run 256 child initializations, each with 64 F64 cells. A proved bank transfer can remove 16,384 copied words. It preserves the initialized values even if a child retains or reads seed cells.

Find the matrix through exact frame packing, unique identity copies, a generator-local producer and a single source use. The generated entry checks that the current seed points to its compiler-planned private bank. The prior clone stays available when ownership, provenance or use proof fails. Work accounting and the ordinary bounded path keep their source obligations.
