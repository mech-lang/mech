# Fixed dense F64 products on Doitgen

For a checked single dense product, the compiler can use the admitted geometry to keep a complete output row group in registers. The Doitgen shape admits four rows. Each right-hand vector load serves two independent SIMD row pairs. The bounded unroll keeps the original sequence of rounded products and additions. The ordinary product schedule handles other dimensions.

Both experiments collect 144 fresh matched blocks. The compiled-entry comparison uses the original naive LLVM Object and rebuilt upstream C with the same Clang 23.1.4 toolchain. The complete-call comparison uses the published strict C executable and includes call setup and cleanup.

| Reference | Previous Mech / reference | Candidate Mech / reference | Candidate 95% interval |
| --- | ---: | ---: | ---: |
| Naive Mech → LLVM, compiled entry | 1.911× | 0.754× | 0.724×–0.785× |
| C → Clang 23.1.4, compiled entry | 1.910× | 0.754× | 0.716×–0.776× |
| Published strict C, complete call | 0.663× | 0.861× | 0.779×–0.919× |

The candidate cut Mech compiled-entry runtime by 60.5%. The Mech complete call took 29.8% longer than the accepted build. Its interval remains below the published C control. An experiment that moved the fixed kernel into its own aligned function reached 1.169× naive LLVM at the compiled entry and 0.964× C for the complete call.

All 30 checked program images matched the accepted compiler. The other 29 native Objects were byte-identical. The original and decoded Doitgen Objects matched their checked outputs at the ordinary and direct boundaries. An independent geometry witness covered the shape-specialized path, shape changes, empty dimensions, signed zeros, nonfinite values, and direct-output refusals.

The archive retains the paired observations and measurement plans. The selected Object SHA-256 is `212b67ac4156cad7e6e821df5ebe6cd21712bf6fe052da288e7365971b21d2cd`.
