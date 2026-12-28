# Carried addresses in ordered dot products

The compiler shares the existing one-term register tile. It carries each checked operand address through the dot loop, loads the common right operand once per term, and preserves the original separate multiplier and accumulator updates for each output.

The executed loops on ATAX, Covariance, Doitgen, and 3mm eliminate their integer address multiplies. Multiplication of the floating-point operands and the number of dot-loop iterations match the original compiler. These four cases exercise both compiled forms of a composed matrix/vector product, a symmetric product, a tensor contraction, and a chain of matrix products.

The generated numerical body occupies 972 bytes in Doitgen and 2,956 bytes in 3mm. The earlier two-term experiment occupied 1,516 and 4,604 bytes. The one-term variant still executes separate broadcasts in both kernels.

The archive contains both score Objects and workers, the selected opcode probes, and raw output. Run `python3 verify.py` to match the observed per-site counts to the pinned AArch64 Object bytes and to check every returned word. The nine-program scope and 30-program correctness census in the same study are independent of these four detailed physical measurements.
