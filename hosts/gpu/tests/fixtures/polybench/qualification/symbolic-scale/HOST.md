# Diagnosing host effects

These follow-ups compare Mech with itself. Each bracket is a marginal 95% interval from resampling 12 balanced blocks. A ratio below one favors the numerator. The results have no weight in the [frozen suite](RESULTS.md).

## Input placement and cache state

One executable uses an aligned input, shifts the same input by eight bytes, or rereads the input after the standard cache walk. All four modes use identical numerical code. Every ratio uses the aligned input with the ordinary cache walk as denominator. The rereads are diagnostic only. The compiler and the qualification protocol do not use them.

| Program | Boundary | Input +8 B | Reread | Input +8 B and reread |
|---|---|---:|---:|---:|
| 2mm | Entry | 0.963× [0.901, 1.059] | 0.692× [0.648, 0.757] | 0.701× [0.654, 0.811] |
| 2mm | Complete | 1.017× [0.876, 1.096] | 0.798× [0.664, 0.925] | 0.807× [0.641, 0.886] |
| 3mm | Entry | 0.973× [0.816, 1.123] | 0.738× [0.684, 0.927] | 0.792× [0.743, 0.949] |
| 3mm | Complete | 1.140× [1.007, 1.224] | 0.897× [0.779, 1.074] | 0.919× [0.786, 1.000] |
| gemm | Entry | 0.971× [0.916, 1.014] | 0.838× [0.789, 0.882] | 0.845× [0.792, 0.868] |
| gemm | Complete | 0.894× [0.835, 1.000] | 0.777× [0.725, 0.865] | 0.800× [0.723, 0.899] |
| jacobi-1d | Entry | 1.000× [0.876, 1.140] | 0.689× [0.626, 0.800] | 0.628× [0.625, 0.751] |
| jacobi-1d | Complete | 1.090× [0.848, 1.182] | 0.956× [0.809, 1.092] | 1.002× [0.885, 1.094] |
| syr2k | Entry | 1.036× [0.988, 1.087] | 0.982× [0.931, 1.053] | 1.018× [0.963, 1.174] |
| syr2k | Complete | 1.005× [0.920, 1.078] | 0.964× [0.891, 1.032] | 0.953× [0.872, 1.027] |

[Raw orders, observations and link fingerprints](alignment.json.gz)

## Direct results on the same link

The denominator is the ordinary packet. The direct arms use the proved result entry, either in the regular stack slot, at 128-byte alignment or shifted eight bytes from that alignment. All three require success without replay. The entry rows are negative controls, with all flag values running the same prepared packet. Each variant preserves the original number of cache words.

| Program | Boundary | Direct | Aligned | Aligned +8 B |
|---|---|---:|---:|---:|
| gemver | Entry | 1.000× [0.927, 1.038] | 0.975× [0.929, 1.013] | 0.987× [0.929, 1.064] |
| gemver | Complete | 0.865× [0.812, 0.917] | 0.896× [0.865, 0.928] | 0.854× [0.800, 0.927] |
| gramschmidt | Entry | 1.012× [0.964, 1.038] | 0.988× [0.945, 1.013] | 0.994× [0.959, 1.025] |
| gramschmidt | Complete | 0.784× [0.752, 0.821] | 0.821× [0.784, 0.849] | 0.810× [0.777, 0.840] |
| jacobi-1d | Entry | 1.000× [0.803, 1.002] | 1.000× [0.998, 1.005] | 1.005× [0.998, 1.103] |
| jacobi-1d | Complete | 0.665× [0.583, 0.750] | 0.665× [0.519, 0.750] | 0.624× [0.517, 0.695] |
| mvt | Entry | 1.020× [0.850, 1.074] | 1.040× [0.867, 1.102] | 1.020× [0.883, 1.083] |
| mvt | Complete | 0.772× [0.722, 0.849] | 0.772× [0.681, 0.839] | 0.772× [0.730, 0.849] |

[Raw orders, observations and link fingerprints](destination.json.gz)

## Public binary and launch context

The full set of public regressions whose marginal paired interval excludes zero is included along with MINI SYRK as a positive control. The first two columns compare new and old binaries on one path. The next two change the launch context on one fixed binary. The last column crosses both. The context is the argument vector, working directory and file path. Input bytes and the cache walk are invariant. These results are post-selection diagnostics. The data cannot distinguish a path-length effect from another consequence of the changed launch context.

| Program | Boundary | Binary on old path | Binary on new path | Path on old binary | Path on new binary | Both changed |
|---|---|---:|---:|---:|---:|---:|
| mini/doitgen | Entry | 1.398× [1.287, 1.500] | 1.517× [1.353, 1.609] | 0.978× [0.891, 1.078] | 1.061× [1.000, 1.095] | 1.484× [1.373, 1.545] |
| mini/doitgen | Complete | 1.315× [1.268, 1.435] | 1.400× [1.221, 1.577] | 0.972× [0.907, 1.130] | 1.035× [1.014, 1.113] | 1.361× [1.333, 1.534] |
| mini/seidel-2d | Entry | 1.001× [0.980, 1.004] | 1.004× [0.997, 1.023] | 0.997× [0.975, 1.004] | 1.000× [0.996, 1.021] | 1.001× [0.983, 1.009] |
| mini/seidel-2d | Complete | 0.997× [0.993, 1.004] | 1.002× [0.999, 1.015] | 0.995× [0.982, 0.999] | 1.000× [0.992, 1.005] | 0.997× [0.990, 1.003] |
| mini/syr2k | Entry | 1.009× [0.952, 1.065] | 1.031× [0.987, 1.064] | 1.037× [0.982, 1.080] | 1.059× [1.009, 1.092] | 1.069× [1.004, 1.109] |
| mini/syr2k | Complete | 1.072× [0.984, 1.120] | 0.992× [0.971, 1.029] | 1.017× [0.942, 1.040] | 0.941× [0.905, 1.004] | 1.008× [0.930, 1.051] |
| mini/syrk | Entry | 0.709× [0.667, 0.734] | 0.688× [0.655, 0.724] | 1.012× [0.950, 1.052] | 0.982× [0.947, 1.028] | 0.696× [0.667, 0.721] |
| mini/syrk | Complete | 0.713× [0.669, 0.741] | 0.678× [0.655, 0.709] | 1.034× [0.994, 1.071] | 0.984× [0.951, 1.051] | 0.701× [0.685, 0.725] |
| small/seidel-2d | Entry | 1.001× [0.999, 1.002] | 0.999× [0.996, 1.001] | 1.000× [0.999, 1.003] | 0.999× [0.997, 1.000] | 0.999× [0.998, 1.000] |
| small/seidel-2d | Complete | 1.000× [0.999, 1.001] | 1.001× [0.999, 1.002] | 0.999× [0.998, 1.001] | 1.000× [0.999, 1.002] | 1.001× [0.999, 1.002] |

[Raw orders, observations and link fingerprints](launch.json.gz)

## Linked code for the launch comparison

Each range runs from a visible text symbol to the next distinct text symbol and may include padding. Addresses are offsets from the image base. A shared digest and offset rule out different bytes or image-relative placement in that range. Dynamic cache state, heap layout and absolute virtual addresses can still differ.

| Program | Function | Offset before → after | Bytes before → after | Same bytes |
|---|---|---:|---:|---|
| mini/doitgen | Host invocation | 16,872 → 16,872 | 1,516 → 1,536 | No |
| mini/doitgen | f64_products | 254,464 → 254,464 | 4,224 → 4,224 | Yes |
| mini/seidel-2d | Host invocation | 18,664 → 18,664 | 1,528 → 1,548 | No |
| mini/seidel-2d | numeric_5 | 254,592 → 254,592 | 2,304 → 2,304 | Yes |
| mini/syr2k | Host invocation | 15,720 → 15,720 | 1,636 → 1,656 | No |
| mini/syr2k | closed_v2_selected_row_products_2 | 252,160 → 252,160 | 1,536 → 1,536 | Yes |
| mini/syrk | Host invocation | 22,760 → 22,632 | 1,600 → 1,620 | No |
| mini/syrk | closed_v2_selected_gram_2 | 259,072 → 259,072 | 1,024 → 1,024 | Yes |
| small/seidel-2d | Host invocation | 18,664 → 18,664 | 1,528 → 1,548 | No |
| small/seidel-2d | numeric_5 | 254,592 → 254,592 | 2,304 → 2,304 | Yes |
