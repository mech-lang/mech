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
