# Gram–Schmidt and shared matrix-vector follow-up

The published compiler remains at source `7bb37abc712b13ced52a873a964a7a29d158e540` for these comparisons. Its last complete-call results put Cholesky at 0.979× C and Durbin at 1.246× C. Ten of the fifteen optimization programs were below C. These experiments timed only optimization programs and used fresh strict C controls. The fixed holdout results remain in the preceding report. [Published parity check](../retained-build-parity-recheck/README.md) · [Frozen holdout](../complete-and-inner-shared-matvec-six-row-groups/README.md)

| Experiment | Benchmark | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Keep twelve residual rows in registers and carry the column address | Gram–Schmidt | Complete call | 1.920× | 2.049× | −6.28% | −12.69% to +0.47% |
| Keep twelve residual rows in registers and carry the column address | Gram–Schmidt | Compiled entry | 1.587× | 1.495× | +6.12% | +2.06% to +10.84% |
| Keep twelve residual rows in registers | Gram–Schmidt | Complete call | 1.892× | 2.073× | −8.71% | −12.48% to −1.33% |
| Keep twelve residual rows in registers | Gram–Schmidt | Compiled entry | 1.611× | 1.853× | −13.06% | −16.09% to −9.71% |
| Defer factor validation to residual publication | Gram–Schmidt | Complete call | 1.941× | 2.049× | −5.26% | −10.56% to −0.24% |
| Defer factor validation to residual publication | Gram–Schmidt | Compiled entry | 1.623× | 1.773× | −8.47% | −14.08% to −3.01% |
| Apply the forward bias at the result store | MVT | Complete call | 1.722× | 1.702× | +1.17% | −7.74% to +7.25% |
| Apply the forward bias at the result store | MVT | Compiled entry | 1.351× | 1.330× | +1.58% | −7.56% to +10.36% |
| Share aligned backing for two independently owned outputs | MVT | Complete call | 1.773× | 1.686× | +5.19% | −2.40% to +14.01% |
| Share aligned backing for two independently owned outputs | MVT | Compiled entry | 1.298× | 1.137× | +14.15% | +4.38% to +22.19% |
| Share aligned backing for two independently owned outputs | BiCG | Complete call | 1.062× | 0.989× | +7.37% | −0.50% to +12.15% |
| Share aligned backing for two independently owned outputs | BiCG | Compiled entry | 0.914× | 0.874× | +4.55% | −3.68% to +11.53% |
| Use the existing register-return allocation ABI | MVT | Complete call | 1.850× | 1.834× | +0.89% | −3.69% to +7.11% |
| Use the existing register-return allocation ABI | MVT | Compiled entry | 1.409× | 1.452× | −2.95% | −7.64% to +2.82% |
| Use the existing register-return allocation ABI | BiCG | Complete call | 0.971× | 1.118× | −13.10% | −20.80% to −7.65% |
| Use the existing register-return allocation ABI | BiCG | Compiled entry | 1.028× | 0.986× | +4.26% | −4.68% to +9.47% |

Gram–Schmidt's paired projection dominated the sampled numeric phase. Register retention and carried addresses reduced that loop's matrix vector loads from 8,400 to 5,880 and its executed instructions from 43,680 to 28,140. Both retained-row schedules slowed the complete call. Deferring validation removed 300 comparisons and introduced additional vector stack traffic. The final zero-norm witness matched the original source replay.

The row-group layout moved all 20 of MVT's forward vector bias additions to final stores, removed 80 separate result word transfers and cut numerical-loop address instructions from 640 to 240. Complete-call confirmations pointed in opposite directions.

## Paired allocation and Doitgen

The aligned paired reservation used two physical allocations and releases in each measured call, down from four. Both programs retained two logical requests for 640 bytes. Separate lifetime, sibling release, same-heap reuse, and allocation denial checks passed. Both forms matched exact outputs in the dynamic-input checks. Each standalone runtime storage configuration passed 33 tests.

The main paired-allocation comparisons link both compiler arms against the revised runtime. A second experiment used the same accepted Objects and changed only the linked runtime. Doitgen moved from 0.836× to 1.113× C on complete calls, a 24.88% reduction in speed. Compiled entry moved from 0.741× to 1.171× C, a 36.70% reduction in speed. Both repetitions confirmed the slowdown at both boundaries. GEMM stayed below C on complete calls.

A diagnostic link placed Doitgen's three generated functions at common addresses for both runtime versions. Its prepared-entry comparisons moved from 0.820× to 0.869× C and from 0.786× to 0.823× C, with both intervals spanning zero. Complete-call results in this layout varied more broadly. The results leave the specific execution cost open and keep the existing runtime for release.

The existing register-return ABI retained separate allocations and exact replay on denial of either request. The matched complete-call regression in BiCG kept that ABI change out of release.

The archive contains the measured patches, qualification summaries, physical counts, and confirmed process observations. The diagnostic link placements are recorded separately from the ordinary measurements. [Evidence archive](evidence.tar.gz)

## Shared operand column proof

Reusing the checked matrix axes removed four checked dimension products from MVT. The broader proof moved BiCG from 0.970× to 1.008× C on complete calls. Restricting the proof to expressions with additional distinct operands restored both BiCG executable hashes and kept both MVT hashes from the broad trial. All 30 programs qualified in their original and decoded forms.

Across six fresh comparisons of the same MVT actors, complete calls moved from 1.819× to 1.821× C (−0.11%, 95% interval −3.93% to +3.21%). Compiled entry moved from 1.282× to 1.238× C (+3.60%, interval −0.62% to +7.15%). The published compiler keeps the existing column validation schedule. [Column-proof evidence](column-evidence.tar.gz)

## Dense product chains

Warm compiled-entry profiles of 2mm and 3mm put 97.6% to 99.3% of Mech samples in generated arithmetic. The strict C complete-call and entry executables contained identical copies of their arithmetic kernels. C unrolled the inner products and used fixed-offset loads. The Mech four-row tile rebuilt addresses and executed two branches per term.

| Trial | Benchmark | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| One conditional backedge, both dense chains | 2mm | Complete call | 1.356× | 1.782× | −23.88% | −30.28% to −19.61% |
| One conditional backedge, both dense chains | 3mm | Complete call | 1.597× | 1.419× | +12.52% | +0.44% to +33.00% |
| One conditional backedge, 2mm restored | 3mm | Complete call | 1.757× | 1.522× | +15.42% | −2.03% to +27.35% |
| One conditional backedge, 2mm restored | 3mm | Compiled entry | 1.936× | 2.044× | −5.28% | −13.10% to −2.26% |
| Four carried row addresses | 3mm | Complete call | 1.536× | 1.346× | +14.15% | −1.96% to +38.39% |
| Four carried row addresses | 3mm | Compiled entry | 1.837× | 1.925× | −4.56% | −9.43% to −0.25% |

The scoped backedge trial kept 29 of the 30 compiled Objects byte-identical. Its four matched 3mm confirmations reused the exact same executable for each role at each boundary. The carried-address trial kept both 2mm executables byte-identical and preserved all 168 targeted dynamic input checks, including both compiled forms, exceptional values, and allocation denial. In 3mm the four-row body executed 2,568 fewer branches and 5,136 fewer integer address multiplications. The compiler still emitted four scalar loads followed by four broadcasts per term. [Strict C profiles and backedge evidence](dense-evidence.tar.gz) · [Carried-address evidence](carried-evidence.tar.gz)

## Paired term and lane broadcast trials

| Trial | Boundary | Previous 3mm Mech/C | Candidate 3mm Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Load two adjacent terms together | Complete call | 1.910× | 2.291× | -16.63% | -34.43% to +10.48% |
| Load two adjacent terms together | Compiled entry | 1.810× | 2.004× | -9.69% | -15.67% to -7.07% |
| Broadcast each packed lane directly | Complete call | 1.986× | 1.422× | +39.63% | +6.60% to +62.84% |
| Broadcast each packed lane directly | Compiled entry | 1.746× | 2.848× | -38.69% | -43.65% to -31.02% |

The first paired-term variant cut reached branches from 5,136 to 1,284, with six 128-bit loads replacing ten loads per pair of terms. Its second term still used a lane move followed by a broadcast. The direct shuffle removed 5,136 reached moves from those loops and kept the same load count. The two timing boundaries moved in opposite directions. Both variants retained the exact 2mm workers and passed 168 targeted dynamic calls. The four-column schedule was then measured separately. [Paired-term comparison evidence](paired-term-evidence.tar.gz)

## Applying four-column tiles to fused epilogues

| 2mm schedule | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Both products | Complete call | 1.330× | 1.912× | -30.47% | -34.04% to -25.15% |
| Both products | Compiled entry | 2.218× | 2.188× | +1.35% | -2.61% to +7.23% |
| Private scratch product | Complete call | 1.236× | 1.811× | -31.72% | -34.65% to -28.14% |
| Private scratch product | Compiled entry | 2.245× | 2.181× | +2.91% | -1.84% to +7.78% |
| Final result product | Complete call | 1.276× | 1.441× | -11.45% | -20.08% to -1.40% |
| Final result product | Compiled entry | 2.121× | 2.165× | -2.02% | -6.55% to +3.82% |

Across the reached four-row loops, the combined schedule cut left-matrix loads from 6,624 to 3,488. The private-only and final-only variants used 5,216 and 4,896 left-matrix loads respectively. 3mm's Objects and both timing executables remained byte-identical in all three comparisons. Each variant matched all 168 dynamic checks in source and decoded forms. [Epilogue trial evidence](product-epilogue-evidence.tar.gz)

## Follow-up schedules for the published four-column tile

| 3mm schedule | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Carry stream bases through the four-column tile | Complete call | 1.054× | 1.088× | -3.16% | -13.76% to +1.27% |
| Carry stream bases through the four-column tile | Compiled entry | 1.733× | 1.729× | +0.25% | -3.48% to +4.96% |
| Share input loads across eight output columns | Complete call | 1.026× | 1.147× | -10.58% | -15.59% to -5.28% |
| Share input loads across eight output columns | Compiled entry | 1.725× | 2.906× | -40.65% | -43.89% to -37.16% |
| Share input loads across six output columns | Complete call | 1.054× | 1.456× | -27.62% | -34.81% to -22.70% |
| Share input loads across six output columns | Compiled entry | 1.743× | 2.828× | -38.36% | -40.93% to -28.75% |

Carrying the addresses removed 6,960 reached instructions, including 2,320 address multiplications. The three layouts reached the same ordered reductions. The six- and eight-column variants cut left-input loads from 5,632 to 3,648, with arithmetic frame sizes of 8,272 and 8,320 bytes alongside 8,240 bytes for the published tile. Both 2mm timing executables matched the published build in all three comparisons.

A separate sampler repeatedly invoked each exact Object on already-prepared inputs. Generated arithmetic accounted for 97.9% to 99.2% of samples. The six- and eight-column variants generated fewer arithmetic samples in this repeated-call diagnostic at both sampling periods. Their ordinary single-call comparisons showed the measured slowdowns above. The sampler references identical strict C kernel bytes across all workers. The published four-column tile remains selected. [Executed work, timing and repeated-call profiles](wide-product-followups.tar.gz)

## Private residual layout

| Gram–Schmidt schedule | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Contiguous residual column pairs | Complete call | 1.952× | 2.227× | -12.36% | -17.65% to -8.80% |
| Contiguous residual column pairs | Compiled entry | 1.513× | 2.000× | -24.33% | -26.09% to -20.56% |
| Contiguous pairs with carried addresses and retained rows | Complete call | 1.912× | 1.814× | +5.38% | -1.55% to +11.15% |
| Contiguous pairs with carried addresses and retained rows | Compiled entry | 1.526× | 1.900× | -19.68% | -23.56% to -15.71% |

The compiler proved compatible residual access across the ordered norm, normalization and projection. Each complete call entered and exited the private layout with 300 exact vector copies. Original and decoded Objects matched the retained build on dynamic correctness checks, including partial pivots, exceptional values and allocation refusal.
Contiguous residual column pairs executed 42,840 paired-projection instructions and 8,400 matrix vector loads, compared with 43,680 instructions for the published layout. The native phase stack changed from 720 to 5,536 bytes.
Contiguous pairs with carried addresses and retained rows moved the paired projection from 43,680 to 27,930 executed instructions and from 8,400 to 5,880 matrix vector loads. The native phase stack changed from 720 to 5,520 bytes.

A separate complete-call diagnostic timed binding, native entry and reclamation on the exact same Objects. The native slice recorded a 21.79% decrease in speed (95% interval -27.51% to -16.88%). The ordinary complete-call interval for the retained-row candidate spans zero, and its prepared-entry comparison shows a slowdown. The published compiler continues with the existing row-major projection.

[Benchmark and replay evidence](projection-layout-evidence.tar.gz)
