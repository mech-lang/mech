# Remove dead literal seed stores in private generators

Reuse the existing proof that a materialized comprehension has a sole child seed consumer. Omit its stores only when every successful active traversal of the child writes its one-based vector cell, all cells are visited in unit steps before completion, and no child reads the old payload. Keep the source visit counts and charge, arithmetic order, and checked replay. The benchmark sources and timing host remain unchanged.

Deriche instantiates two complete opposite-direction recurrences for each row of each pass. The candidate should remove two seed stores per output cell and their traversal machinery. Time only the optimization-set Deriche after checking the reached replacement, strict live-outs, changed data, retained seed consumers, and allocation edges.
