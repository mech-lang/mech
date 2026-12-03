# Omit unused scalar diagonal dots

The selected same-source Gram product computes a scalar dot for the second diagonal of each adjacent pair. Reuse the existing exact same-cell overwrite proof to initialize that dead diagonal with its literal final F64 value. Keep the paired diagonal and off-diagonal schedule, the complete result ownership contract, and dense replay on a nonfinite reflected sum. No program or host changes.
