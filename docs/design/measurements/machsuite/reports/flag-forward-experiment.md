# Flag forwarding in native scalar choices

Three Mech revisions ran in one fresh 48-block comparison against strict Clang 23.1.4 C with identical linked Merge Sort entry addresses. The checked-read compiler remains selected.

| Size | Complete call Mech/C | Speedup | Compiled entry Mech/C | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Small | 7.306× → 7.355× | -0.7% | 7.285× → 7.312× | -0.4% |
| Stock | 6.607× → 6.627× | -0.3% | 6.616× → 6.639× | -0.3% |
| Large | 6.494× → 6.388× | +1.7% | 6.388× → 6.431× | -0.7% |

All six incremental confidence intervals include zero speedup. The follow-up lowers the scratch-value choice to a conditional select and leaves the checked cursor updates in their selected arms. Only Merge Sort binaries change in the optimization set. The retained compiler carries forward the successful checked-read measurements.

All 30 optimization cases matched C from original and decoded artifacts. The 359 focused tests, 78 checked-read comparisons and 48 Merge Sort allocation and recovery comparisons passed.
