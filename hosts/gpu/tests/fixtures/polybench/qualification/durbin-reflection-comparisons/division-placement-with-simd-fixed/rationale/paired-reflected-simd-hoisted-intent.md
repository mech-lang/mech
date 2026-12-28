# Retain the shared coefficient division at its source definition

The scalar and the first paired-SIMD objects repeat the captured coefficient division inside the reached reflected update loop. Reuse the compiler's existing source placement for divisions captured by a proved compact reflected update. Keep the exact source quotient definition, ordered SIMD arithmetic, scalar residual cases and unchanged cold recovery.
