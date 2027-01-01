# Packed row bands and epilogues for ordered product chains

The compiler packs each admitted four-row left band by reduction term. Each SIMD lane remains one independent output in its original operand and accumulation order. The scalar producer epilogue keeps this private layout for the sole left consumer. Matrix leaves in the final epilogue use normal column lanes after the transpose. The wider version gives the packed path its own short-lived scratch and retains source geometry and allocation admission.

All variants matched 852 edge invocations across 2mm and 3mm, source and decoded artifacts, and ordinary, bounded, and denied heaps. The witnesses include odd shapes, minimum and maximum packed extents, distinct NaNs on the reached packed path, signed zero, exact output, and direct-entry canaries.

| Reached 2mm body | Numerical reads | Numerical writes | Integer multiplies | Integer compares | Instruction bytes | Frame bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Previous compiler | 8,472 | 336 | 2,496 | 1,928 | 1,956 | 8,256 |
| Packed row bands | 3,592 | 512 | 8 | 92 | 3,916 | 8,288 |
| Same packed body, aligned | 3,592 | 512 | 8 | 92 | 3,916 | 8,288 |
| Outlined eight-column tiles | 2,984 | 512 | 8 | 92 | 3,548 | 2,176 |

Each ordinary comparison pools four independent 24-block confirmations with fresh strict C measurements.

| Trial | Boundary | Previous Mech/C | Trial Mech/C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Packed row bands | Complete call | 1.408× | 1.177× | +19.59% | +12.32% to +24.40% |
| Packed row bands | Compiled entry | 1.651× | 1.859× | -11.19% | -16.06% to -8.77% |
| Same packed body, aligned | Complete call | 1.420× | 1.640× | -13.42% | -17.37% to -6.14% |
| Same packed body, aligned | Compiled entry | 1.658× | 1.984× | -16.41% | -19.85% to -12.20% |
| Outlined eight-column tiles | Complete call | 1.495× | 1.634× | -8.49% | -11.76% to -0.84% |
| Outlined eight-column tiles | Compiled entry | 1.658× | 2.082× | -20.36% | -31.27% to -16.12% |

The alignment-only comparison uses the same arithmetic bytes. Complete calls moved from 1.135× to 1.586× C (-28.42%). Compiled entry moved from 1.965× to 1.989× C (-1.18%). The function crossed an executable page in the first entry layout. Its reached floating-point work was on a single page in both versions. The broader layout changes preclude attributing the timing to one boundary.

The first packed variant is retained for its confirmed complete-call improvement. Its compiled entry is slower across the same four confirmations. The alignment control and outlined wider tiles did not recover this regression, and the experiments leave its cause unresolved. Full qualification verified that only 2mm's generated Object and timing workers changed across the 30 programs.

Each confirmation includes a verifier for its actor fingerprints, process outputs, ratios, and intervals.
