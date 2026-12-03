# Ordered adjacent updates in a certified row

The accepted Seidel interior loop uses three matrix loads, eight ordered additions, one division and one store per continuing update. It also has five floating-point copies, four induction operations and two branches. Strict C uses two copies, three induction operations and one branch with the same numerical work.

Keep the same checked window and execute two adjacent cells under one backedge using shared row origins. The second cell receives the first cell's updated left neighbor. Preserve the original arithmetic, endpoint checks, single-cell and odd tails, and ordinary source fallbacks. Count reached scalar additions, divisions, data loads, stores, loop control and carry moves on both Objects. Run fresh paired complete-call and prepared-entry timings on the optimization set first.
