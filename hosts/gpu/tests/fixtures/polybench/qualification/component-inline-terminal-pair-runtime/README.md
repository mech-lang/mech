# Compact inline terminal pair lifecycle

Terminal paired F64 vectors use one aligned reservation when the ordinary heap is empty and its existing owner storage can hold both payloads. Each result keeps its original owner record, separate reference and independent release order. The existing Object and allocator ABI are preserved.

The reached allocator uses registers and has no stack frame. The published allocator used an 80-byte frame. By validating both positive extents up front, the new path can initialize the slots directly and update all logical request, byte and peak counters together. Inline retirement verifies the exact owner slot and clears it directly, bypassing the generic deallocator and layout check. Expanded registries, larger payloads, and bounded calls retain their checked paths.

The standalone suites passed 41 and 38 tests. The 2,296 dynamic invocations reproduced output bits, source origins and logical storage receipts for the original and decoded programs. They include both release orders, aliased and owned inputs, odd extents, expanded registries, signed zero, nonfinite input, bounded storage, denial and retry.

Selected runtime source commit `71df3d455b47bda6b256db827bc36a98bd0677aa`. The complete scope check reproduced all 60 original and decoded Objects. Only BiCG and MVT link different primary workers.

The first two alternatives also derived the data pointers in generated code. A crossover against the exact published workers did not reproduce the apparent MVT win from relinking the baseline with the experimental runtime. The retained change keeps the old entry code, then takes measurements against the exact published workers and fresh strict C.

| Program | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| MVT | Complete call | 1.194× | 1.138× | +4.94% | +1.38% to +15.29% |
| MVT | Compiled entry | 0.825× | 0.833× | -0.96% | -4.92% to +6.10% |
| BICG | Complete call | 0.701× | 0.626× | +11.93% | +4.69% to +19.94% |
| BICG | Compiled entry | 0.614× | 0.686× | -10.50% | -16.25% to -2.05% |

The independent 96-block comparison includes the same previous and retained workers, the earlier register-only variant using the same Object, and strict C.

| Program | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| MVT | Complete call | 1.206× | 1.147× | +5.14% | +2.40% to +13.49% |
| MVT | Compiled entry | 0.886× | 0.900× | -1.56% | -6.23% to +6.72% |
| BICG | Complete call | 0.740× | 0.600× | +23.36% | +13.81% to +31.08% |
| BICG | Compiled entry | 0.676× | 0.676× | +0.00% | -7.66% to +8.30% |

The crossover reproduced both complete-call gains. MVT's complete call remains above C. Both compiled entries stay below C. BiCG's entry slowdown in the pooled confirmations did not reproduce in the independent crossover.

Run `python3 verify.py` in either matched comparison directory to recompute its results and verify the pinned actors. No holdout timings entered the selection.
