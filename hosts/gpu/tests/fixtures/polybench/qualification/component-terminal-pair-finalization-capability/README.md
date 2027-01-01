# Complete invocation teardown for terminal F64 pairs

The compiler exports a lifetime capability when its shared matrix-vector plan returns two terminal F64 results. A complete-call consumer can close the invocation after consuming both views. The runtime checks the two inline owner records, clears their registrations and accounts for their full backing in one retirement. The ordinary teardown serves other heaps and partial use. Independent release of each result remains available.

The qualification probe runs the actual scored Objects with instrumentation outside scoring. Both programs reclaim the pair through one heap close, with zero physical allocations. The previous host executes two individual owner releases and two general discards. Numerical body bytes, outputs, source errors and logical storage agree. The prepared-entry executables are byte-identical in both artifact forms. The standalone runtime passed 40 tests in the terminal configuration and 38 in the legacy configuration.

| Program | Boundary | Previous / C | Trial / C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| mvt | Complete call | 1.081× | 1.085× | -0.35% | -5.46% to +3.75% |
| mvt | Compiled entry | 0.867× | 0.849× | +2.15% | -5.97% to +8.58% |
| bicg | Complete call | 0.611× | 0.535× | +14.29% | +7.79% to +24.04% |
| bicg | Compiled entry | 0.646× | 0.622× | +3.78% | -2.62% to +9.75% |

Four fresh balanced strict C comparisons support the complete-call gain for BiCG. The complete-call effect for MVT remains inconclusive. Both complete clocks charge all argument binding, execution and reclamation.

[Earlier allocator-entry trial](../terminal-pair-allocator-trial/README.md)
