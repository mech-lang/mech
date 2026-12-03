# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.259× | 1.828× | +23.57% | +11.98% to +29.74% |
| bicg | screen | whole | 1.087× | 1.011× | +7.51% | -3.89% to +16.69% |
| mvt | screen | entry | 1.314× | 1.134× | +15.82% | +2.32% to +28.04% |
| bicg | screen | entry | 1.186× | 1.043× | +13.68% | +5.11% to +25.75% |
| mvt | confirm | whole | 2.121× | 1.759× | +20.62% | +5.31% to +27.47% |
| bicg | confirm | whole | 1.232× | 1.093× | +12.79% | -0.02% to +20.83% |
| mvt | confirm | entry | 1.324× | 1.089× | +21.60% | +10.55% to +33.80% |
| bicg | confirm | entry | 1.126× | 0.943× | +19.38% | +10.39% to +33.30% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The focused paired allocation delivered a real BiCG compiled-entry win and improved both programs. The full integration was not retained after replaying identical GEMM and Doitgen Objects against the previous and revised compact hosts. The runtime-only crossover reproduces both complete-call regressions.

## Paired results and the runtime crossover

The paired allocation requests 1,024 physical allocator bytes for each measured call. The previous requests were 22,080 bytes for BiCG and 22,096 bytes for MVT. Both paths account for 640 logical payload bytes. The outputs have distinct owner descriptors, survive release of either sibling and recover from injected allocation denial.

The focused comparisons link both Mech arms against the same compact runtime and use fresh strict C samples.

| Program and boundary | Previous Mech/C | Current Mech/C | Speedup |
| --- | ---: | ---: | ---: |
| BiCG complete | 1.159× | 1.045× | +10.87% |
| MVT complete | 2.097× | 1.722× | +21.83% |
| BiCG entry | 1.120× | 0.964× | +16.17% |
| MVT entry | 1.323× | 1.088× | +21.60% |

The full optimization evaluation measured BiCG at 1.012× C on complete calls and 0.957× C at compiled entry. GEMM and Doitgen complete-call ratios also rose after the runtime was relinked. The follow-up paired the original and relinked runtimes with byte-identical compiler Objects, unchanged measured boundaries, and fresh strict C controls.

| Runtime and boundary | Previous Mech/C | Relinked Mech/C | Speedup |
| --- | ---: | ---: | ---: |
| Combined allocation, GEMM complete | 0.812× | 1.111× | -26.90% |
| Combined allocation, Doitgen complete | 0.806× | 1.102× | -26.84% |
| Combined allocation, GEMM entry | 0.970× | 1.055× | -8.07% |
| Scratch-owned allocation, GEMM complete | 0.815× | 0.848× | -3.83% |
| Scratch-owned allocation, Doitgen complete | 0.811× | 0.977× | -16.99% |
| Scratch-owned allocation, GEMM entry | 0.968× | 1.502× | -35.55% |
| Existing scratch slots, GEMM complete | 0.812× | 1.121× | -27.54% |
| Existing scratch slots, Doitgen complete | 0.821× | 1.175× | -30.09% |
| Existing scratch slots, GEMM entry | 0.985× | 1.381× | -28.68% |

Using scratch ownership restored the two complete-call measurements below C in the runtime-only crossover and still slowed the GEMM entry. The version that directly reused the existing scratch slots also lost both complete-call wins in the crossover. The change in linked runtime is enough to reproduce the regressions. The physical cause inside the resulting executables remains open.

The branch keeps its published private-projection compiler. This experiment's measurements used the optimization set throughout. The local paired allocation gain and its ownership proof are saved for a later integration.
