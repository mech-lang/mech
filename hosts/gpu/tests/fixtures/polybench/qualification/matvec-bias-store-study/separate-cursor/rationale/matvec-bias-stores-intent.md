# Apply the two vector biases at their completed result stores

A completed reverse output is final when its ordered tile reaches the last row. Apply its proved bias there. Peel the last forward tile while keeping the original tile groups and reduction order, then apply the forward bias before each final row store.

The original separate bias passes load and store both completed product vectors. Fusing into the final stores removes those two walks, including 80 reads and 80 additional stores on the MVT workload. The same input bias words and ordered additions are still used. Compare the independent change against the accepted first-tile seed, with both signed-zero and nonfinite handling tested from the same source.
