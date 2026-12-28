# Stage a shared stencil literal once

When the two admitted stencil maps use one shared binary64 literal, the compiler stores its duplicated lanes in a 16-byte private phase slot. The paired sweep reloads this value instead of reconstructing the literal. The lane seam values come from the existing inputs. Each output uses the original ordered additions and multiplication.

| Jacobi 1D numeric work | Previous | Current |
|---|---:|---:|
| Reached loop body instructions per step | 103 | 97 |
| Paired additions per step | 56 | 56 |
| Paired multiplies per step | 28 | 28 |
| Numeric phase code bytes | 5,512 | 5,352 |
| Numeric phase stack bytes | 240 | 256 |

The reached loop removes 120 instructions over the recorded 20 steps. Its invariant load and lane assembly replace repeated integer literal instructions and scalar lane moves. Counts come from the exact qualified native Objects. [Reached work](executed-work.json) · [Previous profile](previous-profile.json) · [Current profile](current-profile.json)

## Eight fresh matched comparisons

| Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval |
|---|---:|---:|---:|---:|
| Complete call | 2.2120× | 2.3186× | -4.60% | -10.66% to +2.58% |
| Compiled entry | 1.4995× | 1.3265× | +13.04% | +4.71% to +19.30% |

The compiled entry improved in all eight matches. The complete-call point estimate is slower and its interval includes zero. The compiler retains the matched entry gain. Both clocks remain above C. [Pooled timing](pooled-jacobi.json) · [Matched observations](scores.json)

The warm attribution diagnostic rebuilds binding and the heap for each call, invokes the exact qualified Objects, and releases their outputs. Binding and reclamation account for 215 previous samples and 216 current samples. The invocation has 2,007 previous samples and 1,922 current samples. The diagnostic uses warmed runs, so the cause of the cold complete-call movement remains unresolved. [Warm attribution](warm-complete-call-profile.json)

## Full optimization-set comparisons

| Run | Arm | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---|---:|---:|---:|---:|---:|
| First | Previous | 0.9596× | 0.9546× | 10/15 | 9/15 | 8/15 |
| First | Current | 0.9555× | 0.9285× | 11/15 | 11/15 | 10/15 |
| Repeat | Previous | 0.9742× | 0.9171× | 10/15 | 9/15 | 9/15 |
| Repeat | Current | 0.9621× | 0.9150× | 10/15 | 9/15 | 8/15 |

Only Jacobi 1D changed Objects and timing workers. The parity holdout's frozen Dec 5 reference remains 15/15 at both boundaries with geometric means of 0.8116× and 0.8511× C. [Frozen reference](../complete-and-compiled-entry-parity/README.md)

### Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.3337× | 1.2736× |
| gemver | 1.4031× | 1.0111× |
| adi | 1.3815× | 1.3851× |
| jacobi-2d | 1.1458× | 1.0027× |
| fdtd-2d | 1.0059× | 0.9756× |
| floyd-warshall | 0.9426× | 0.9464× |
| heat-3d | 0.9093× | 0.8897× |
| syr2k | 0.8988× | 0.8307× |
| ludcmp | 0.8916× | 1.0230× |
| trisolv | 0.7921× | 1.0587× |
| syrk | 0.7866× | 0.7308× |
| symm | 0.7850× | 0.8835× |
| trmm | 0.7425× | 0.5750× |
| lu | 0.7092× | 0.6660× |
| gesummv | 0.6072× | 0.8072× |

All 30 benchmarks passed strict C qualification and reproduced the previous output bits in original and decoded forms. The final compiler reproduced all 60 measured-build Objects and all 30 timed executables byte for byte. Linked alternate stencils cover both shared and distinct literals, row and column layouts, counter changes, nonfinite values, signed-zero behavior and bounded refusal. [Qualification](qualification.json) · [Final Object and worker identity](final-compiler-identity.json) · [Phase checks](phase-edges.json) · [Alternate stencils](alternate-stencils.json)
