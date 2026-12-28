# 2mm comparison

The two-row kernel computes its first ordered term before entering the steady loop. Each accumulator starts with the original addition to +0. The generated compiled entry has no copies from the shared zero vector into the initial accumulators.

2mm compiled entry moved from 1.024× to 0.988× C (+3.67%, 95% interval -0.54% to +7.18%). Complete calls moved from 0.831× to 0.803× C (+3.43%, 95% interval -1.15% to +6.62%).
