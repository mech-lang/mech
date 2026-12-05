# Delay inherited triangular writes and overlap shared-input cache fills

The private projection traversal fully computes the upper triangle, and no numeric step reads the inherited lower triangle. A complete traversal can move the lower copy after the numerical phase, when shared destination cache lines have already been written. A partial traversal still seeds the complete bank. A failed complete traversal can discard its private banks before copying the inherited cells. Both successful forms perform the same ordered arithmetic and publish the same bits.

Independently, issue read hints for the first matrix and two factor cache lines of the proved paired matrix-vector operation before the shared result reservation. This gives the machine time to bring those needed input lines into cache before the numerical path reads them. Shape and output ownership stay the same.

Compare the unchanged source programs with the published compiler and fresh strict C. Confirm the code and output for each program separately before choosing either change.
