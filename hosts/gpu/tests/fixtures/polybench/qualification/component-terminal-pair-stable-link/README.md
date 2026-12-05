# Complete invocation teardown for terminal F64 pairs

The compiler exports a lifetime capability when its shared matrix-vector plan returns two terminal F64 results. A complete-call consumer can close the invocation after consuming both views. The runtime checks the two inline owner records, clears their registrations and accounts for their full backing in one retirement. The ordinary teardown serves other heaps and partial use. Independent release of each result remains available.

The qualification probe runs the actual scored Objects with instrumentation outside scoring. Both programs reclaim the pair through one heap close, with zero physical allocations. The previous host executes two individual owner releases and two general discards. Numerical body bytes, outputs, source errors and logical storage agree. The prepared-entry executables are byte-identical in both artifact forms. All 28 unrelated complete-call executables match the previously published workers byte for byte. The standalone runtime passed 40 tests in the terminal configuration and 38 in the legacy configuration.

| Program | Boundary | Previous / C | Trial / C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| mvt | Complete call | 1.074× | 1.038× | +3.44% | -1.56% to +6.55% |
| mvt | Compiled entry | 0.807× | 0.814× | -0.76% | -5.44% to +3.76% |
| bicg | Complete call | 0.597× | 0.561× | +6.54% | +2.17% to +13.45% |
| bicg | Compiled entry | 0.625× | 0.619× | +0.87% | -3.60% to +6.17% |

Eight fresh balanced strict C comparisons verify the repaired worker performance. The preceding capability-only comparison established a BiCG gain before the ordinary worker repair. Both complete clocks charge all argument binding, execution and reclamation.

[Capability-only comparisons and relink crossover](../complete-and-inner-terminal-pair-finalization-capability/README.md) · [Earlier allocator-entry trial](../terminal-pair-allocator-trial/README.md)
