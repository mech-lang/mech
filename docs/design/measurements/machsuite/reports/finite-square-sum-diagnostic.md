# Backprop completed-square validation experiment

Previous compiler `9e412bf69c` and trial `5a446e5770` against strict Clang 23.1.4 C on Apple M3.

The trial validates the completed sum of squares before publication. A finite sum with positive-zero initialization proves that every squared term was finite. Overflow from finite data uses checked replay. The proof preserves ordering, signed zero, errors, and private publication.

Each case and boundary used all 48 interleaved matched blocks. All 30 optimization cases produced the expected outputs. Only the three Backprop cases emitted new executables. All 628 focused tests and 16,920 direct comparisons passed. The linked recovery tests also passed under automatic and bounded storage.

The verified four-cell loop took 28 instructions instead of 33, saving 5,120 continuing instructions per example. It retained the running sum stack load and store and added one branch per loop iteration. Independent warm profiles reached those exact loop bytes on all three sizes. The extra branch and different register allocation can affect scheduling. These diagnostics do not isolate the cause of the entire slowdown.

All six Backprop point estimates were slower. The compiler remains at the previously pushed revision. Selection stopped before any holdout checks or timing for this trial.

| Case | Boundary | Previous Mech/C | Trial Mech/C | Speedup | Speedup 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| Small | Complete call | 1.095× | 1.365× | -19.8% | -21.5% to -2.9% |
| Small | Compiled entry | 1.112× | 1.306× | -14.9% | -19.8% to +21.5% |
| Stock | Complete call | 1.048× | 1.351× | -22.4% | -23.0% to -21.4% |
| Stock | Compiled entry | 1.054× | 1.315× | -19.8% | -22.4% to -1.7% |
| Large | Complete call | 1.143× | 1.331× | -14.1% | -21.4% to +28.1% |
| Large | Compiled entry | 1.043× | 1.343× | -22.3% | -22.7% to -1.6% |
