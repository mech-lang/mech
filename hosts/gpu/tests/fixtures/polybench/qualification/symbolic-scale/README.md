# Compact numerical compilation across problem sizes

The revised compiler preserves ordered prefix updates and repeated stencil windows when larger private matrices no longer fit on the stack. All 60 MINI and SMALL programs built through the public CLI and produced the same Mech outputs as the starting compiler. The previous 15×–25× slowdowns at SMALL fell to 1.064× or less. Heat 3D still trails Clang at SMALL. Neither development suite has 30 confirmed wins.

[Current public timings](PUBLIC.md) · [Suite intervals and regressions](PUBLIC-SUMMARY.md) · [Numerical workers and validation samples](RESULTS.md) · [Design and limitations](DESIGN.md) · [Eligibility and storage](ELIGIBILITY.md) · [Host investigation](HOST.md) · [Reproduction](REPRODUCE.md)

## Public command-line compiler

These are fresh, paired comparisons between `aa64cf88d4` and [the final public host](https://github.com/mech-lang/mech/commit/f5693ab7288ba73c4f4c52acdcd7f416a5fd826a), following the [host-specific freeze](PUBLIC-FREEZE.md). Each mean weights all 30 programs equally. Lower Mech/Clang runtime is faster. An individual win needs the unrounded upper 95% limit below 1×. The joint count covers both timing boundaries of that dataset.

| Cohort | Boundary | Previous / C [95%] | Revised / C [95%] | Speedup [95%] | Individual | Joint |
|---|---|---:|---:|---:|---:|---:|
| Public MINI | Entry | 0.870× [0.859, 0.886] | 0.858× [0.846, 0.872] | +1.4% [+0.8, +2.2] | 25/30 | 20/30 |
| Public MINI | Complete | 0.932× [0.921, 0.947] | 0.893× [0.882, 0.906] | +4.4% [+3.9, +5.1] | 20/30 | 17/30 |
| Public SMALL | Entry | 1.101× [1.093, 1.128] | 0.710× [0.704, 0.727] | +55.2% [+54.9, +55.4] | 23/30 | 21/30 |
| Public SMALL | Complete | 1.110× [1.078, 1.121] | 0.714× [0.694, 0.722] | +55.4% [+55.2, +55.6] | 23/30 | 22/30 |

The [executable identity checks](public-identity.json.gz) show that 25 MINI and 24 SMALL executables exactly match the starting revision. Those cases share every measurement. Five direct-output executables match the first candidate. Six contain revised numerical objects. All 60 still reject an incorrect input shape. The reported speedups use unrounded ratios. The confidence intervals and all other comparisons, including ties and losses, appear in the [complete table](PUBLIC.md).

### SMALL programs whose public executables changed

| Program | Entry before → after | Speedup | Complete before → after | Speedup |
|---|---:|---:|---:|---:|
| Heat 3D | 15.352× → 1.063× | +1,343.8% | 15.329× → 1.064× | +1,340.8% |
| FDTD 2D | 3.438× → 0.942× | +265.1% | 3.359× → 0.935× | +259.0% |
| Jacobi 2D | 3.100× → 0.908× | +241.5% | 3.143× → 0.918× | +242.3% |
| MVT | 0.783× → 0.794× | -1.4% | 0.793× → 0.750× | +5.8% |
| LUDCMP | 24.624× → 0.484× | +4,991.9% | 18.053× → 0.355× | +4,979.4% |
| LU | 16.738× → 0.286× | +5,745.6% | 16.800× → 0.289× | +5,713.1% |

All eleven changed public executables have a positive paired 95% speedup interval on complete calls. The sole negative point estimate was SMALL MVT entry at −1.4% [−5.7%, +3.1%]. Its interval includes zero.

LU now uses one allocation for its 115,200-byte matrix and a 128-byte numerical phase frame. The initial worker made 15,840 requests totaling 73,850,880 bytes. LUDCMP drops from 15,842 requests to three. Heat 3D uses two banks throughout, down from 80 requests. One repeated descriptor per update covers 18 interior planes at SMALL and 38 at MEDIUM. The joint interval for a SMALL Heat 3D complete call is [1.047, 1.081].

### MINI programs whose public executables changed

| Program | Entry before → after | Speedup | Complete before → after | Speedup |
|---|---:|---:|---:|---:|
| GEMVER | 1.037× → 0.988× | +5.0% | 1.200× → 1.035× | +15.9% |
| MVT | 0.916× → 0.834× | +9.9% | 1.173× → 0.966× | +21.4% |
| Gram–Schmidt | 1.018× → 0.976× | +4.3% | 1.134× → 0.915× | +24.0% |
| Jacobi 1D | 0.801× → 0.700× | +14.4% | 1.704× → 0.901× | +89.1% |
| Heat 3D | 0.836× → 0.748× | +11.7% | 0.840× → 0.761× | +10.4% |

Doitgen's ordinary packet executable is identical to the starting binary. It measured 0.674× entry and 0.663× complete. The matched comparison attributes zero change to these identical programs. The same rule removes an apparent benefit on an unchanged SYRK kernel when the public host changed.

The separate [worker comparisons](SUMMARY.md) moved from 0.833× to 0.829× on MINI entry and 0.825× to 0.821× on complete calls. At SMALL they moved from 1.093× to 0.703× and 1.118× to 0.719× respectively. The public and worker campaigns were timed separately. Their absolute ratios cannot identify the cost of the host by subtraction.

## Why the public executable changed twice

The [first campaign](SUMMARY.md) improved both MINI means but changed the linked text of every public app. Doitgen slowed from 0.667× to 0.972× at entry and 0.646× to 0.964× complete. SYRK appeared to improve from 0.633× to 0.445× at entry. Neither program had a new numerical object. SYR2K and Seidel also had negative marginal intervals. These first observations remain in the [full initial table](RESULTS.md).

The [host experiments](HOST.md) distinguish three mechanisms.

1. **Cache state.** Shifting the input by one double did not consistently improve performance. Touching the data again after the standard cache walk reduced 2mm and 3mm entry times to 0.692× and 0.738× of their aligned controls. The public compiler and all formal timing runs exclude those extra reads.
2. **Destination and return ABI.** In the same executable, calling the existing direct-result ABI instead of creating a compact owner, packet and heap reduced complete-call time to 0.865× for GEMVER, 0.784× for Gram–Schmidt, 0.665× for Jacobi 1D and 0.772× for MVT. The four direct/packet intervals exclude one. The unchanged entry path served as a negative control. Further aligning or shifting the direct output gave no consistent advantage. This experiment measures the combined lifecycle change. It cannot apportion savings exactly between allocation, binding and cleanup.
3. **Generated host.** Crossing old and new executables with both launch contexts reproduced the Doitgen loss on each path. The linked product code was identical over 4,224 bytes at image offset 254,464. The invocation function grew from 1,516 to 1,536 bytes. The new host had to distinguish the two entry modes during warm-up even when only a packet was available. The crossover isolates a binary effect. It does not establish a microarchitectural cause for the entire difference.

The [host correction](PUBLIC-FREEZE.md) limits the mode-dependent warm-up to builds exposing the direct ABI. It removes that change everywhere else, including programs that appeared faster on the first link. The correction uses no program name or size. Executable identity on all unaffected builds resolves the original regression without selecting a preferred link from noisy results. The original packet path still checks input lengths, shapes and capacities. The direct path binds the inputs and creates a fresh, bounded destination inside the complete call. Failure discards its unpublished bytes and uses the ordinary checked compact entry. Prepared entry always measures the packet.

## Does the schedule model predict performance?

The [cost and instruction evidence](DESIGN.md#schedule-selection) supports the wider streamed-column schedule for the interference application. The independent [product-width check](RESULTS.md#product-width) also shows why the model is provisional. It compares the earlier narrow ablation with the wide schedule already present in the starting compiler. It is separate from the before/after scale comparisons.

The original links gave SYRK +115.7% entry and +17.5% complete. SYR2K gained 79.1% on the complete call but **lost 13.9%** on entry. Four-output schedules issue fewer inner loads and instructions. They also enlarge the code, move the selected function and increase the number of live values. These effects can move the measured result in opposite directions.

A [matched placement diagnostic](width-match.json.gz) subsequently linked both widths at each of two fixed offsets from the image base. The [first preflight](width-preflight.json) was rejected before timing because only the low address bits matched. The final test kept the same measured numerical objects, packet sources, call checks and strict arithmetic. Its 12 balanced blocks compare four outputs with two. Positive numbers indicate a speedup. Individual 95% intervals are in brackets.

| Program | Boundary | Offset 0x44400 | Offset 0x44c00 |
|---|---|---:|---:|
| SYRK | Entry | −3.8% [−29.1, +8.4] | +9.9% [+8.5, +12.8] |
| SYRK | Complete | −5.1% [−29.9, +4.0] | +6.9% [+0.6, +14.2] |
| SYR2K | Entry | 0.0% [−2.8, +8.9] | +23.7% [+18.6, +30.9] |
| SYR2K | Complete | −2.5% [−9.4, +5.1] | +21.6% [+16.6, +33.0] |

At the first placement all speedup intervals include zero. At the other, all four comparisons favor the wide schedule. Internal loop offsets still vary with body size. The results do not support a universal gain, a fixed penalty for the second product, or a claim that placement alone explains the original loss. Neither padding nor these addresses enter compiler selection.

## Frozen validation outside MINI and SMALL

The six MEDIUM cases and two LARGE cases are samples. They are not estimates for full 30-program suites at those sizes. These measurements use the unchanged worker host, including the same baseline and Clang controls within each comparison. [All individual limits and observations](RESULTS.md#medium) are included.

| MEDIUM program | Entry before → after | Speedup | Complete before → after | Speedup |
|---|---:|---:|---:|---:|
| Jacobi 1D | 2.890× → 2.890× | Shared | 2.993× → 2.993× | Shared |
| Jacobi 2D | 3.787× → 1.149× | +229.6% | 3.789× → 1.152× | +229.0% |
| Heat 3D | 13.266× → 1.132× | +1,071.8% | 13.244× → 1.135× | +1,066.8% |
| FDTD 2D | 2.617× → 1.082× | +142.0% | 2.618× → 1.088× | +140.7% |
| LUDCMP | 16.990× → 0.335× | +4,978.0% | 16.844× → 0.332× | +4,976.1% |
| LU | 13.753× → 0.262× | +5,141.4% | 14.166× → 0.271× | +5,131.8% |
| **Geometric mean** | **6.679× → 0.842×** | **+693.0%** | **6.741× → 0.852×** | **+691.2%** |

Only LU and LUDCMP beat strict C with joint 95% confidence in that sample. The unchanged LARGE workers give 1/2 wins at both boundaries. Durbin measures 0.818× entry and 0.819× complete. Jacobi 1D is 2.351× and 2.367×.

**No measured transfer to the external cases.** These are project-authored Mech and strict C translations of [Livermore loops 1, 7 and 12](https://netlib.org/benchmark/livermore), at lengths 257 and 1,024. The equations are hydro, equation of state and first difference. All six original/decoded and CLI outputs match an independent finite-data oracle bit for bit. The old and new compilers produced identical numerical objects and bindings in all six cases. Paired samples were shared across the two revisions. The six-case worker means are 6.090× entry and 3.747× complete, with zero wins at either boundary. These single-pass vector expressions exercise no recurrent private matrix or ordered column reduction. Extending efficient execution to such ordinary maps remains a separate compiler problem. The upstream source stays external. See the [port definitions](../../../../../../../scripts/numeric-scale/external.py) and [measurements](RESULTS.md#livermore).

## Qualification and scope

The starting compiler was [aa64cf88d4](https://github.com/mech-lang/mech/commit/aa64cf88d49ad98f6de77fc01eb8eb4acd4fb6bc). The [candidate](https://github.com/mech-lang/mech/commit/de8fe4993183db6a67620d683c88095cf0a058bc) and [evaluation protocol](https://github.com/mech-lang/mech/commit/4cd40868d55d75a06b5c66da9a786bafbc6f278a) were frozen before the larger or external evaluations. The subsequent [public-only change](PUBLIC-FREEZE.md) affects the template for ordinary packet calls. It leaves the numerical compiler and validation workers untouched. The reviewed workers and CLI were built at source-equivalent revisions, as detailed in [reproduction](REPRODUCE.md). Every timing in the primary comparison is fresh.

- Apple M3, arm64, macOS 27.2.1, Apple Clang 15.0.0 (clang-1500.3.9.4). PolyBench/C 4.2.1-beta uses double precision, the corresponding dataset macro, `-O3 -ffp-contract=off -fno-fast-math -DPOLYBENCH_TIME`. The C controls are reference loops with the qualification wrappers. They include no hand-tuned libraries.
- The compiled-entry clock spans a prepared numerical invocation, including allocations made by that entry. The public complete-call clock includes input binding, storage and heap setup when needed, execution, and release of owned resources. C includes its corresponding output and working-storage lifecycle. Both exclude building the source inputs, text transport, display and oracle comparison. Both use the established cache walk. An executable's process launch time is outside the measured intervals.
- Every case used one campaign of 24 randomized blocks for each timing boundary. All actors occupied every position once in each block. Three actors give 72 samples per actor. An unchanged worker under the same host and packet shares a launch, giving 48 samples per distinct actor. The public binaries all differed in their linked text. Results use the ratio of medians, with speedup calculated from the unrounded ratios. The per-program intervals and geometric-mean intervals use 5,000 matched resamples of whole blocks. A max standardized log-ratio statistic provides the joint band on revised ratios across both boundaries within each cohort. The joint counts are conditional on this workload and machine.
- Revised and prior Mech output digests match on both boundaries in all 68 PolyBench size/program cases. Source, decision-enabled and decoded numerical objects match for each candidate. Public CLI objects and results match all 60 MINI and SMALL workers. Against the C references the checks use absolute tolerance 1e-9 and relative tolerance 1e-10. Nineteen programs at each development size had zero recorded maximum absolute error. The largest errors were about 1.37e-12 on MINI and 1.75e-10 on SMALL. The six MEDIUM and two LARGE checks reached at most 5.16e-14. Matching older Mech bits is a stricter check of changes to these programs than floating-point tolerance alone.
- The filtered native tests had 558 passes and six ignored tests. The 30 PolyBench integration tests, 12 CLI tests and one runtime configuration test passed. All 32 independent geometry cases, 47 rewrite and transfer cases, ten reduction-group cases and 24 retained transformation checks passed. All 60 public programs rejected an altered matrix shape. The separate contract exercise covers two source builds, bytecode, twelve malformed packets, three invalid builds and five resource caps.
- MINI and SMALL were development data. The larger cases were selected before timing and cover two sizes only in part. The Livermore examples are project-authored ports of unfamiliar external equations with generated data. They measure portability on these equations. They do not demonstrate performance on all Livermore loops, third-party Mech programs or other processors.
