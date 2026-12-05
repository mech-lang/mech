# Complete-call parity components

Deriche omits 1,792 scalar scratch stores. The paired-generator proof admits only fully written private results and borrowed row inputs. Gram–Schmidt uses a conditional backedge for each of its 98 four-column tiles, saving 98 unconditional branches and 98 repeated zero-vector initializations while preserving loads, stores and arithmetic.

| Benchmark and boundary | Previous Mech/C | New Mech/C | Speedup | 95% Mech/C interval |
| --- | ---: | ---: | ---: | ---: |
| Deriche complete call | 0.978× | 0.972× | +0.70% | 0.965× to 0.978× |
| Deriche compiled entry | 0.981× | 0.975× | +0.62% | 0.969× to 0.982× |
| Gram–Schmidt complete call | 0.986× | 0.980× | +0.63% | 0.963× to 0.997× |
| Gram–Schmidt compiled entry | 0.938× | 0.943× | −0.48% | 0.930× to 0.958× |

The matched intervals for the speedups span zero. The absolute complete-call intervals are below parity in these focused comparisons. Each row pools four independent confirmations using the original optimization split. The same source data, strict C controls and compact timing boundaries apply to both compiler arms.

- [Deriche comparisons](deriche/README.md)
- [Gram–Schmidt comparisons](gramschmidt/README.md)

The widened generator clear and the paired projection loads were timed as separate alternatives. Their archive records the complete-call ratios of 0.985× and 1.006× C. The published compiler uses the proven first writes and the single projection backedge.

The exact source and decoded edge checks cover alternate geometries, changed input, signed zeros, replay, and constrained storage. The existing shared-seed subtraction diagnostic returns the same compiler verifier failure in both arms. All 30 benchmark programs qualify in original and decoded form.

## Follow-up full comparisons

The three full sweeps testing the single-backedge and Deriche changes put Deriche's complete call at 0.985× C. Gram–Schmidt moved from 1.036× to 1.018× C with the single backedge and gave a 1.78% matched speedup. Its compiled entry was 0.931× C.

The smaller packet removes nine staged geometry words and brings the private packet from 17 to 8 words. Gram–Schmidt moved from 1.012× to 0.992× C in the focused complete-call comparison, a 1.95% speedup. Its absolute interval of 0.973× to 1.005× crosses parity.

The three full sweeps testing deferred first-column publication gave 1.024× to 1.040× C on Gram–Schmidt, a 1.54% slowdown, so the branch restored the smaller-packet compiler. Outlining the inherited triangular copy cut the dynamic transfer to 210 packed copies and 15 scalar copies. The numerical phase bytes were identical. That alternative measured 0.993× to 1.004× C for complete calls and was also set aside.

The preserved stage profile places the smaller-packet compiler's publication at 0.096× of strict C complete-call time. That is diagnostic instrumentation. Both the small-focused and full-suite comparisons use their original ordinary compact boundary and the same strict C controls.
