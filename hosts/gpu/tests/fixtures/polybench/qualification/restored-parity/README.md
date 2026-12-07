# PolyBench with the original optimization set restored

Compiler commit `c780a6bd9545e1691c375da8bde2d9124bf66d4d`. The original parity set was used to select the compiler. The other 15 programs were timed after the compiler and their schedules were pushed.

Both compiler arms and strict C were measured anew in each sweep. Each sweep used 24 balanced triples per program and boundary. The reported ratios pool each benchmark’s sweep medians geometrically. The aggregate gives each benchmark equal weight. A win has an unrounded Mech/C ratio below 1.0.

The complete-call clock includes binding, required storage preparation, computation and reclamation. The compiled-entry clock compares the prepared native entry with the original strict C kernel. Both arms use the same timing host and output validation.

| Set | Boundary | Previous wins | Current wins | Previous Mech/C | Current Mech/C | Speedup |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Optimization | Complete call | 13/15 | 15/15 | 0.8449× | 0.8121× | +4.03% |
| Optimization | Compiled entry | 14/15 | 15/15 | 0.8654× | 0.8481× | +2.04% |
| Holdout | Complete call | 15/15 | 14/15 | 0.8538× | 0.8524× | +0.16% |
| Holdout | Compiled entry | 15/15 | 15/15 | 0.8403× | 0.8321× | +0.98% |

Only Covariance and Doitgen changed Objects and timing executables. All 15 holdout executables were byte-identical across the two arms at both boundaries.

The compiler divides each distinct Covariance Gram result before mirroring it. The separate matrix-wide divide pass disappears and the number of divisions falls from 784 to 406. The compiler also reuses the four-column dense product kernel for standalone products. For Doitgen this halves left-matrix loads and reduces reached reduction-body instructions from 36,000 to 27,360.

All 30 original and decoded fixtures produce identical output bits to the previous compiler. The two changes passed 1,052 matched checks covering unchanged arithmetic order, signed zero, nonfinite values, geometry tails, borrowed inputs and bounded allocation behavior.

The snapshot includes the pinned plans and compressed observations. Run `python3 verify.py` to check the fingerprints and recompute the ratios. [Compiler work](executed-work.json) · [Artifact scope](full-scope.json) · [Holdout freeze](holdout/freeze.json)

## Optimization

9 matched sweeps, ordered by the current complete-call ratio.

| Benchmark | Previous complete | Current complete | Speedup | Previous entry | Current entry | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| seidel-2d | 0.9934× | 0.9943× | -0.08% | 0.9900× | 0.9893× | +0.07% |
| durbin | 0.9896× | 0.9838× | +0.59% | 0.9707× | 0.9818× | -1.13% |
| mvt | 1.0301× | 0.9828× | +4.81% | 0.7889× | 0.8101× | -2.62% |
| gramschmidt | 0.9650× | 0.9585× | +0.67% | 0.9718× | 0.9738× | -0.20% |
| cholesky | 0.9559× | 0.9445× | +1.20% | 0.8523× | 0.8547× | -0.28% |
| deriche | 0.9324× | 0.9348× | -0.26% | 0.9277× | 0.9272× | +0.05% |
| correlation | 0.8674× | 0.8844× | -1.93% | 0.9508× | 0.9600× | -0.96% |
| nussinov | 0.8838× | 0.8676× | +1.87% | 0.8842× | 0.8821× | +0.24% |
| 2mm | 0.8449× | 0.8447× | +0.02% | 0.9902× | 0.9959× | -0.58% |
| 3mm | 0.7591× | 0.7665× | -0.97% | 0.9707× | 0.9744× | -0.38% |
| atax | 0.6967× | 0.7120× | -2.15% | 0.8496× | 0.8332× | +1.96% |
| doitgen | 1.1092× | 0.6774× | +63.74% | 0.7352× | 0.6322× | +16.28% |
| gemm | 0.6639× | 0.6739× | -1.48% | 0.6244× | 0.6286× | -0.68% |
| covariance | 0.6547× | 0.5893× | +11.10% | 1.0094× | 0.8329× | +21.20% |
| bicg | 0.5548× | 0.5696× | -2.60% | 0.6173× | 0.6138× | +0.57% |

## Holdout

3 matched sweeps, ordered by the current complete-call ratio.

| Benchmark | Previous complete | Current complete | Speedup | Previous entry | Current entry | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| jacobi-2d | 0.9991× | 1.0038× | -0.47% | 0.8806× | 0.8824× | -0.21% |
| gemver | 0.9135× | 0.9843× | -7.19% | 0.7188× | 0.7333× | -1.99% |
| fdtd-2d | 0.9829× | 0.9780× | +0.50% | 0.9489× | 0.9549× | -0.63% |
| floyd-warshall | 0.9415× | 0.9428× | -0.14% | 0.9515× | 0.9534× | -0.19% |
| adi | 0.9245× | 0.9243× | +0.02% | 0.9289× | 0.9250× | +0.43% |
| jacobi-1d | 0.9611× | 0.9077× | +5.89% | 0.8586× | 0.7940× | +8.13% |
| heat-3d | 0.8812× | 0.8800× | +0.14% | 0.8500× | 0.8519× | -0.23% |
| symm | 0.8334× | 0.8543× | -2.44% | 0.8828× | 0.8639× | +2.19% |
| trisolv | 0.8488× | 0.8536× | -0.56% | 0.9598× | 0.9585× | +0.13% |
| ludcmp | 0.8448× | 0.8387× | +0.73% | 0.9278× | 0.9178× | +1.10% |
| trmm | 0.7874× | 0.7918× | -0.56% | 0.6199× | 0.5940× | +4.37% |
| gesummv | 0.7993× | 0.7747× | +3.17% | 0.8725× | 0.8737× | -0.14% |
| syrk | 0.7516× | 0.7316× | +2.74% | 0.7653× | 0.7718× | -0.84% |
| syr2k | 0.7206× | 0.7094× | +1.58% | 0.8481× | 0.8244× | +2.88% |
| lu | 0.6935× | 0.6963× | -0.40% | 0.6874× | 0.6862× | +0.18% |
