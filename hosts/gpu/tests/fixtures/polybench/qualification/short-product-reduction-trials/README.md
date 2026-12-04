# Bounded ordered matrix product reductions

The prior 2mm profile located roughly 98% of sampled compiled-entry time in the numerical function. Strict C expands its short reductions at compile time. The native experiments preserve the original term order, runtime dimensions, and compact entry. They apply to complete four-row SIMD tiles in an admitted product with fused epilogues.

The bounded sequences enter at the first active term and use the existing compact reduction for longer extents. Both small loops carry one left and one right address. The conditional backedge sends the new sums to either the loop body or the exit. Sending the sums through a shared loop header first preserves load-and-replicate lowering.

| 2mm numerical function | Code bytes | Frame bytes | Integer stack accesses | Integer multiplies | Integer comparisons | Combined load-and-replicate |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Selected | 1,956 | 8,256 | 14 | 2,496 | 1,928 | 6,624 |
| Indexed bounded sequence | 11,052 | 9,616 | 4,819 | 892 | 356 | 6,624 |
| Address carries in bounded sequence | 8,404 | 8,288 | 24 | 84 | 356 | 6,624 |
| Conditional backedge with address carries | 2,040 | 8,288 | 22 | 84 | 1,844 | 0 |
| Shared loop header with address carries | 1,976 | 8,288 | 24 | 84 | 1,928 | 6,624 |

The conditional backedge emits 6,624 separate scalar loads and broadcasts in place of the combined operations. The shared-header variant restores all combined operations with 2,412 fewer reached integer multiplies than the selected program. It regresses at both timing boundaries. Each variant matches the selected live-out bits from the same 6,960 vector multiplies and 6,816 ordered vector additions. Targeted original and decoded executions cover the bounded sequence limit, zero and odd extents, signed zero, distinct NaN payloads, invalid shape, and allocation denial. The other 29 programs retain the same compiled Objects and timing workers.

## Same-address arithmetic comparison

The diagnostic links both exact arithmetic bodies into the candidate executable at its original address. It verifies that the surrounding executable text is byte-identical and that the untouched candidate body relinks with the original text. It then measures both ordinary timing boundaries with the same output bits.

At complete call, swapping the selected body for the candidate body in this layout moves 2mm from 1.434× to 1.893× C, a -24.24% speedup with a paired interval from -30.43% to -1.77%. At compiled entry, the selected body alone moves from 1.827× to 2.609× C when linked at the candidate location, a -29.97% speedup with a paired interval from -39.52% to -23.35%. In that shared layout the candidate reaches 2.379×, a +9.67% change with a paired interval from -0.93% to +28.09%. The complete-call loss persists with the same outer text. The compiled-entry comparison also varies with the executable layout.

## Current MVT complete-call attribution

The unmodified worker for the selected terminal-owner Object measures 1.234× C with a 95% interval of 1.070× to 1.322× in this diagnostic. The sampled whole call retains source input binding and output cleanup. The separate linked and instrumented worker reproduces every result bit. Its measured total is 1.076× the unmodified worker with an interval of 0.988× to 1.189×. Each slice below uses the entire strict C call as its denominator. The medians are calculated independently.

| MVT slice | Share of one strict C complete call |
| --- | ---: |
| Argument binding and heap setup | 0.157× |
| Compiled admission | 0.109× |
| Terminal pair reservation | 0.078× |
| Numerical body and both bias passes | 0.781× |
| Output descriptor publication | Below marker resolution |
| Owner release and cleanup | 0.156× |

Selected compiler source commit `40d26c5ca4c976b3cb1c3bdc0183902736eba104`. Each component uses at least two independent 24-block confirmations with fresh strict C measurements. Targeted edge invocations compared original and decoded forms on variable geometry, exceptional terms, signed zero, bounded storage, and allocation denial. The scope audit qualified all 30 original and decoded programs per arm. Component timing covered changed optimization actors.

| Candidate | Program | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval | Candidate/C 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Index terms in the bounded sequence | 2mm | Complete call | 1.354× | 2.037× | -33.53% | -37.69% to -28.15% | 1.912× to 2.213× |
| Index terms in the bounded sequence | 2mm | Compiled entry | 1.613× | 2.453× | -34.26% | -37.84% to -32.26% | 2.359× to 2.601× |
| Carry addresses inside the bounded sequence | 2mm | Complete call | 1.332× | 1.708× | -22.02% | -29.13% to -11.22% | 1.239× to 1.916× |
| Carry addresses inside the bounded sequence | 2mm | Compiled entry | 1.927× | 2.158× | -10.73% | -26.84% to +4.99% | 1.743× to 2.423× |
| Retain one conditional reduction backedge | 2mm | Complete call | 1.422× | 1.495× | -4.88% | -9.49% to +12.88% | 1.402× to 1.571× |
| Retain one conditional reduction backedge | 2mm | Compiled entry | 1.581× | 2.110× | -25.08% | -29.27% to -20.19% | 2.000× to 2.227× |
| Carry addresses through a shared loop header | 2mm | Complete call | 1.455× | 1.848× | -21.27% | -26.00% to -16.05% | 1.742× to 1.924× |
| Carry addresses through a shared loop header | 2mm | Compiled entry | 1.521× | 2.120× | -28.24% | -31.07% to -24.25% | 2.042× to 2.254× |

Run `python3 verify.py` to check the preserved artifacts and recompute the intervals.
