# gemm comparison

The compiler routes a terminal product with a complete pointwise epilogue through the existing borrowed F64 ABI. The exclusive heap reuses its inline result backing when it fits. The original numerical body and checked compact replay are retained.

gemm compiled entry moved from 0.976× to 0.627× C (+55.71%, 95% interval +50.00% to +61.83%). Complete calls moved from 0.796× to 0.681× C (+16.91%, 95% interval +13.85% to +21.97%).
