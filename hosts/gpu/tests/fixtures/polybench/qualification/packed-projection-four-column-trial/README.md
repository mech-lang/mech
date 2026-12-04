# Four columns with packed projection factors

The compiler handles two adjacent column pairs at once in an admitted private phase. The pair sums use the existing packed factors, with the same by-element multiplies and the same per-lane term order. Bounds cover both pairs. Only phases which can replay the entire private computation use the wider tile.

The first build hoisted many matrix loads into the same live range. The selected revision retains one tile column base and the ordered additions at their source placements. The reached four-column and pair counts are 98 and 14, down from 210 pair visits. There are still 15 scalar tails. The original and decoded Objects have matching live-outs, exact error continuation, and allocation-denial recovery.

| Phase work per call | Previous | Four columns | Scheduled four columns |
|---|---:|---:|---:|
| By-element paired multiplies | 8,400 | 8,400 | 8,400 |
| Paired additions | 4,200 | 4,200 | 4,200 |
| Paired subtractions | 4,200 | 4,200 | 4,200 |
| SIMD stack loads | 255 | 5,621 | 285 |
| SIMD stack stores | 270 | 1,707 | 270 |
| Compiled phase frame | 720 B | 1,056 B | 720 B |
| Compiled phase code | 3,168 B | 5,304 B | 4,844 B |

| Boundary | Previous Mech/C | Selected Mech/C | Speedup | 95% interval |
|---|---:|---:|---:|---:|
| Complete call | 1.503× | 1.491× | +0.82% | -3.77% to +4.88% |
| Compiled entry | 1.392× | 1.320× | +5.46% | +1.55% to +8.62% |

The compiled-entry gain supports selecting the revision. The complete-call effect is inconclusive. The wider schedule preserves the existing complete-call and compiled-entry contracts.

[First matched experiment](first/README.md) · [Independent confirmation](recheck/README.md)
