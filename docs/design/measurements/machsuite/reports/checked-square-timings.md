# MachSuite timings for Mech `a5384ef0ef`

Thirty optimization cases cover ten kernels at small, stock, and large sizes. Nine stock cases form the frozen holdout. The recent comparator and the compiler from before the Backprop regression ran in the same fresh, 48-block comparison with strict Clang 23.1.4 on Apple M3.

All three Mech revisions used equal linked entry addresses at both Backprop boundaries. The 27 unchanged optimization workers used their original linked placement. Each speedup uses the previous Mech runtime divided by the new runtime, minus one. ✓ marks an upper 95% bound below 1×.

| Set | Complete call Mech/C | Speedup | Complete parity | Compiled entry Mech/C | Speedup | Entry parity |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Optimization | 3.058× → 2.977× | +2.7% | 1/30 | 3.431× → 3.355× | +2.3% | 1/30 |
| Frozen holdout | 3.538× → 3.564× | -0.7% | 1/9 | 3.514× → 3.506× | +0.2% | 1/9 |

## Optimization cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Merge Sort, small | 7.605× → 7.470× | +1.8% | 7.436× → 7.302× | +1.8% |
| Radix Sort, large | 6.868× → 6.862× | +0.1% | 7.136× → 7.170× | -0.5% |
| Radix Sort, small | 6.699× → 6.703× | -0.1% | 7.055× → 6.975× | +1.1% |
| Merge Sort, stock | 6.708× → 6.702× | +0.1% | 6.601× → 6.680× | -1.2% |
| Merge Sort, large | 6.589× → 6.420× | +2.6% | 6.558× → 6.469× | +1.4% |
| Radix Sort, stock | 6.406× → 6.402× | +0.1% | 6.844× → 6.841× | 0.0% |
| Needleman–Wunsch, small | 5.413× → 5.396× | +0.3% | 6.879× → 6.860× | +0.3% |
| Needleman–Wunsch, large | 5.225× → 5.228× | -0.1% | 5.482× → 5.540× | -1.1% |
| Needleman–Wunsch, stock | 4.816× → 4.842× | -0.5% | 5.461× → 5.529× | -1.2% |
| MD Grid, small | 4.633× → 4.757× | -2.6% | 4.385× → 4.451× | -1.5% |
| MD Grid, stock | 3.735× → 3.621× | +3.1% | 3.695× → 3.716× | -0.6% |
| MD Grid, large | 3.276× → 3.326× | -1.5% | 3.201× → 3.203× | -0.1% |
| SpMV ELLPACK, large | 3.326× → 3.320× | +0.2% | 4.217× → 4.265× | -1.1% |
| SpMV ELLPACK, stock | 3.270× → 3.101× | +5.4% | 3.283× → 3.374× | -2.7% |
| MD KNN, small | 2.949× → 2.963× | -0.5% | 2.907× → 2.876× | +1.1% |
| Stencil 2D, stock | 2.875× → 2.921× | -1.6% | 3.535× → 3.569× | -1.0% |
| MD KNN, large | 2.736× → 2.739× | -0.1% | 2.715× → 2.689× | +1.0% |
| SpMV ELLPACK, small | 2.628× → 2.600× | +1.1% | 2.965× → 3.088× | -4.0% |
| MD KNN, stock | 2.331× → 2.299× | +1.4% | 2.626× → 2.638× | -0.4% |
| SpMV CRS, stock | 2.218× → 2.243× | -1.1% | 2.830× → 3.060× | -7.5% |
| Stencil 2D, large | 2.014× → 2.007× | +0.3% | 2.418× → 2.414× | +0.2% |
| SpMV CRS, small | 1.907× → 1.907× | 0.0% | 1.999× → 2.095× | -4.6% |
| Stencil 3D, large | 1.848× → 1.843× | +0.2% | 1.875× → 1.870× | +0.2% |
| SpMV CRS, large | 1.572× → 1.707× | -7.9% | 2.551× → 2.536× | +0.6% |
| Backprop, small | 2.230× → 1.695× | +31.6% | 2.204× → 1.633× | +34.9% |
| Backprop, stock | 2.216× → 1.643× | +34.9% | 2.196× → 1.643× | +33.6% |
| Backprop, large | 2.161× → 1.637× | +32.0% | 2.167× → 1.653× | +31.1% |
| Stencil 2D, small | 1.146× → 1.214× | -5.6% | 3.295× → 3.061× | +7.7% |
| Stencil 3D, small | 1.031× → 1.039× | -0.8% | 1.514× → 1.594× | -5.0% |
| Stencil 3D, stock | 0.993× → 0.972× ✓ | +2.2% | 0.946× → 0.951× ✓ | -0.5% |

## Frozen holdout cases

| Case | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| FFT | 9.204× → 9.313× | -1.2% | 9.255× → 9.291× | -0.4% |
| Viterbi | 8.415× → 8.453× | -0.4% | 8.449× → 8.457× | -0.1% |
| AES | 8.504× → 8.446× | +0.7% | 9.541× → 9.398× | +1.5% |
| FFT Transpose | 6.567× → 6.613× | -0.7% | 6.457× → 6.380× | +1.2% |
| BFS Queue | 3.700× → 3.681× | +0.5% | 3.650× → 3.566× | +2.4% |
| BFS Bulk | 2.987× → 3.099× | -3.6% | 2.714× → 2.759× | -1.6% |
| GEMM Blocked | 3.020× → 3.031× | -0.4% | 2.835× → 2.811× | +0.8% |
| KMP | 2.185× → 2.201× | -0.7% | 2.219× → 2.269× | -2.2% |
| GEMM Cubic | 0.276× → 0.277× ✓ | -0.6% | 0.272× → 0.271× ✓ | +0.5% |

## Backprop against the compiler before the regression

| Size | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Small | 2.115× → 1.695× | +24.8% | 1.991× → 1.633× | +21.9% |
| Stock | 2.067× → 1.643× | +25.9% | 2.110× → 1.643× | +28.4% |
| Large | 2.099× → 1.637× | +28.2% | 2.049× → 1.653× | +23.9% |

## Compiler and verification evidence

The six normalization loops in Backprop validate a contiguous input span once and pass it to a shared native fold. Each paired loop iteration has one packed load, one packed square, and two scalar additions in source order. The loop body has zero stack accesses. The stock entry frame shrinks by 112 bytes, from 5,552 to 5,440.

All three Backprop binaries change in both artifact forms. The other 27 optimization binaries and all nine holdout binaries are byte-identical. Holdout timing started after the selection was frozen. The stock Stencil 3D complete-call upper bound is below 1× before rounding to three decimal places.

All 39 original and decoded cases qualify against the audited C outputs. All 358 focused tests pass. The checked-span probes match 80 exact outcomes, including signed zero, NaN payload order, short spans, and original failure origins. Backprop matches 114 allocation-denial, output, and retry outcomes.

New Merge Sort profiles capture the next bottleneck across all three sizes. Stock Mech checks and reloads the chosen scratch cell after both operands have already passed checked reads. The two extra bound checks are its two hottest sampled instructions. Strict C keeps those two loaded values through its select and store.

[Compiler draft PR](https://github.com/mech-lang/mech/pull/1020)
