# Validate a private group of ordered row corrections once

The SIMD prefix schedule preserves the original multiplication and
addition order in each lane. The complete four-cell correction stays private
until every correction is available. A nonfinite final prefix cannot become
finite through the original subtraction and division. Fold the absolute
corrections with a NaN-propagating maximum and test that value before the
group's first store. A failed check still resumes at the first cell of the
same group, with earlier groups already committed.

Compare complete calls and compiled entries with fresh runs of the current
published compiler and the unchanged strict C controls. Count the checks
in the shared prefix and correction, and exercise late checked replay.
