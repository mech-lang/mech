# Load and replicate lowering in ordered product blocks

The exact selected 2mm profile puts 2,171 of 2,213 entry samples in the arithmetic function, with both ordered matrix products contributing. The two trials advance four terms in each admitted four-row vector reduction. They preserve each output's positive-zero start, multiplication operands, accumulation order and pointwise epilogue.

The first trial fixes each broadcast at its scalar load. The lowered code still emits separate instructions throughout the four-term blocks. The second trial makes explicitly placed splats roots in lowering's use analysis. That preserves the scalar load's single use independently of the accumulator and lets the existing AArch64 rule combine it.

| Reached reduction work per 2mm call | Selected | Placement only | Materialized broadcast |
| --- | ---: | ---: | ---: |
| Single-term body executions | 1,704 | 216 | 216 |
| Four-term body executions | 0 | 372 | 372 |
| Ordered vector products | 6,816 | 6,816 | 6,816 |
| Combined load and replicate | 6,624 | 672 | 6,624 |
| Vector stack accesses | 0 | 0 | 0 |
| Reached instructions | 37,704 | 38,508 | 34,044 |

The materialized broadcast restores every combined replicate load and reduces reached reduction-body instructions by 9.71%. Original and decoded executions match 600 edge invocations per variant. The nine-program scope check shows only 2mm Objects and timing workers changed. The placement-only trial remained untimed after the physical check.

## Matched comparisons

Two independent 24-block confirmations use the selected compiler and fresh strict C timing.

| Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.372× | 1.701× | -19.35% | -24.92% to -12.86% |
| Compiled entry | 1.578× | 2.013× | -21.59% | -24.57% to -18.20% |

The same-address controls relink both arithmetic bodies into one function placement with identical surrounding executable text. The production workers above supply the selection measurements.

| Boundary | Selected body / C | Candidate body / C | Speedup | Paired 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.413× | 1.769× | -20.09% | -26.75% to -1.96% |
| Compiled entry | 2.352× | 2.198× | +7.00% | -5.95% to +15.01% |

The selected body alone moved from 1.682× to 2.352× C at compiled entry in the candidate layout (-28.49%, 95% interval -33.33% to -17.14%). At that same address the candidate's complete-call loss persists and its entry effect is inconclusive. The production comparisons support retaining the selected compiler. Selection did not use holdout measurements.
