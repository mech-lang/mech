# Group independent rows in shared-column products

A pair of output rows now keeps four ordered sums over the shared input column. A single contiguous column load supplies all four dot products per two terms. Products are shuffled into lanes for independent rows and each lane adds the low term and then the high term to its original positive-zero accumulator. Odd output rows retain the one-row kernel. Each result receives the original pointwise epilogue.

On the recorded geometry, the shared column goes from 450 packed loads to 225. Matrix input loads and the single final payload request remain constant. The emitted arithmetic body grows from 248 to 460 bytes. In equal-count warm profiles, samples in that body moved from 2,067 to 1,659 and from 1,098 to 773 at the two sampling periods. The warm profiles are attribution evidence.

| GESUMMV run | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---:|---:|---:|
| Focused | Complete call | 0.641× | 0.618× | +3.67% |
| Focused | Compiled entry | 0.883× | 0.900× | -1.87% |
| Confirmation | Complete call | 0.645× | 0.645× | +0.00% |
| Confirmation | Compiled entry | 0.846× | 0.770× | +9.89% |
| All 15 | Complete call | 0.666× | 0.564× | +18.10% |
| All 15 | Compiled entry | 0.887× | 0.887× | +0.00% |
| Diagnostic | Direct arithmetic call | 0.831× | 0.800× | +3.88% |
| Optimization geometric mean | Complete call | 4.003× | 3.904× | +2.54% |
| Optimization geometric mean | Compiled entry | 4.043× | 4.044× | -0.02% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set | 3/15 | 2/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

The full run shows a complete-call gain. The compiled-entry median is unchanged in that run, and the single-program entry comparisons have intervals that span zero. The parity holdout has no new timing samples. Ratios and wins use fresh measurements and the unrounded score at each boundary.

GESUMMV is the only changed Object in the suite. All thirty original and decoded programs match the preceding compiler bit for bit and pass the strict C output checks. Edges include single and odd row counts, odd and empty contractions, zero rows, aliasing, malformed shapes, bounded allocation denial and special F64 inputs. Each timing stage uses 24 balanced observations per program per arm. Decompress observations alongside the recorded statistics to recompute the ratios with rows from scripts/report-polybench-boundaries.py.
