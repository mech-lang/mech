# Ordered first terms and borrowed terminal products

The two-row kernel computes its first ordered term before entering the steady loop. Each accumulator starts with the original addition to +0. The generated compiled entry has no copies from the shared zero vector into the initial accumulators.
The compiler routes a terminal product with a complete pointwise epilogue through the existing borrowed F64 ABI. The exclusive heap reuses its inline result backing when it fits. The original numerical body and checked compact replay are retained.

2mm compiled entry moved from 1.024× to 0.988× C (+3.67%, 95% interval -0.54% to +7.18%). Complete calls moved from 0.831× to 0.803× C (+3.43%, 95% interval -1.15% to +6.62%).
gemm compiled entry moved from 0.976× to 0.627× C (+55.71%, 95% interval +50.00% to +61.83%). Complete calls moved from 0.796× to 0.681× C (+16.91%, 95% interval +13.85% to +21.97%).

A separate product-chain witness adds a matrix to the producer epilogue at a different shape. The preceding fixed-layout entry read bias rows from the first band on later bands. The correction rebases the producer's matrix leaves at each band. The witness goes from 80 different output words to zero in both source forms. The two benchmark timing actors are byte-identical before and after the correction.

All thirty source and decoded programs pass live-out qualification. The other 28 programs have byte-identical Objects and timing workers.

The four matched comparisons put 2mm at 0.988× C on compiled entry, with an absolute interval of 0.950× to 1.034×. GEMM is 0.627× C, with an absolute interval of 0.610× to 0.639×.
