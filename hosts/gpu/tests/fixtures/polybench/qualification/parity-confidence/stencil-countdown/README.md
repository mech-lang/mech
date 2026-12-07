# Rotate a proved private stencil countdown

The private numerical loop evaluates the same nonzero test on each incoming value. Its repeating test becomes the conditional backedge. Every predecessor of the rotated header supplies a nonzero counter, so a second checked branch observing the same SSA word cannot reach the zero-counter path. Ordinary and caller-destination entries both retain the initial zero-visit check.

The qualified Jacobi 1D emits a single conditional branch per recurrence iteration at both boundaries. Its 28 packed multiplications and 56 packed additions per transition are unchanged. The normal seed check executes 35 instructions instead of 64. Seven paired loads and seven paired stores replace fourteen single vector loads and fourteen single vector stores. Both numerical loops fit within an executable page.

All 30 original and decoded programs qualified. Four direct shapes passed 184 original and decoded calls, including values one encoding step below and above the bound, signed zeros, infinity, NaNs, and malformed or overlapping inputs. Two further shapes kept their existing ordinary entries. Only the Jacobi 1D timing workers differ in the fixed comparison. Every other program uses the same executable in both Mech arms.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.799× | 0.801× | 29/30 | 27/30 |
| Compiled entry | 0.825× | 0.830× | 28/30 | 29/30 |

| Jacobi 1D boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.858× | 0.869× | -1.27% | 0.799×–1.002× | -13.67% to +13.72% |
| Compiled entry | 0.925× | 0.908× | +1.86% | 0.818×–1.054× | -9.49% to +13.54% |

The accepted compiler keeps the previously retained stencil lowering.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/stencil-countdown --study stencil-countdown
```
