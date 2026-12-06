# Load consecutive rank-update coefficients together

The AArch64 connected rank-update kernel uses the existing nonnegative finite factor proof. For an admitted even row extent, it loads adjacent row coefficients into two SIMD lanes. Each column accumulator receives the two separately rounded terms in source row order. The private updated matrix retains its existing layout for the forward product.

| Reached GEMVER rank-update loop | Previous | Current |
|---|---:|---:|
| Rows per iteration | 1 | 2 |
| Iterations per call | 200 | 100 |
| Coefficient loads per call | 600 | 300 |
| Executed instructions per call | 7,200 | 6,500 |
| Generated helper bytes | 1,664 | 1,792 |

The linked Object geometry gives five eight-column tiles across forty rows. Each reached loop executes the same 2,400 SIMD multiply instructions and 2,400 SIMD add instructions per call. [Machine-code counts](executed-work.json)

## GEMVER matched comparisons

| Boundary | Previous / C | Current / C | Speedup | 95% speedup interval |
|---|---:|---:|---:|---:|
| Complete call | 1.3649× | 1.3131× | +3.95% | +0.21% to +6.93% |
| Compiled entry | 0.9424× | 0.9584× | -1.67% | -4.82% to +3.91% |

Both compilers and strict C were timed afresh in eight balanced comparisons. GEMVER complete calls improved in seven. The compiled-entry change is inconclusive, and all eight current compiled-entry point estimates are below 1× C. [Pooled GEMVER estimates](pooled-gemver.json) · [Matched results](scores.json)

## Full optimization-set results

| Run | Arm | Complete-call geomean | Compiled-entry geomean | Complete-call wins | Compiled-entry wins | Both |
|---|---|---:|---:|---:|---:|---:|
| First | Previous | 0.9912× | 0.9408× | 10/15 | 10/15 | 8/15 |
| First | Current | 0.9762× | 0.9322× | 10/15 | 11/15 | 8/15 |
| Repeat | Previous | 0.9492× | 0.9008× | 11/15 | 10/15 | 9/15 |
| Repeat | Current | 0.9640× | 0.9200× | 10/15 | 10/15 | 8/15 |

GEMVER is the sole changed Object and timing worker. FDTD 2D's complete-call ratio crossed 1× in the repeat with byte-identical workers. The frozen parity set measured 15/15 on both boundaries with geomeans of 0.8116× and 0.8511× C. Its timing remains the Dec 5 reference. [Frozen parity measurements](../complete-and-compiled-entry-parity/README.md)

### Full repeat by program

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.2303× | 1.6013× |
| adi | 1.3767× | 1.4036× |
| gemver | 1.3333× | 0.9348× |
| jacobi-2d | 1.1456× | 1.0243× |
| fdtd-2d | 1.0059× | 0.9759× |
| floyd-warshall | 0.9461× | 0.9501× |
| syr2k | 0.9432× | 0.7894× |
| heat-3d | 0.9168× | 0.8604× |
| ludcmp | 0.8817× | 1.0232× |
| trmm | 0.8320× | 0.5448× |
| syrk | 0.8231× | 0.7259× |
| symm | 0.7799× | 0.8699× |
| trisolv | 0.7332× | 1.0211× |
| gesummv | 0.6611× | 0.8520× |
| lu | 0.6543× | 0.6902× |

All 30 programs passed strict C and exact previous-output qualification in original and decoded form. Linked checks cover occupied and bounded storage, aliases, bad geometry, signed zeros and positive subnormal factors, invalid rank inputs, and nonfinite contraction operands with valid rank factors. An independently compiled 12 by 13 rectangle exercised paired rows and a singleton column tail. [Qualification](qualification.json) · [GEMVER checks](phase-edges.json) · [Rectangular witness](alternate-shape.json)
