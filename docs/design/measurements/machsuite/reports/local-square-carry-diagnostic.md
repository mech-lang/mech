# Backprop register accumulator diagnostic

The trial keeps the ordered row sum in a register and transfers its bits at row exit. This removed 2,048 stack accesses and 4,096 steady instructions per example. The qualification and 628 focused tests passed. The three changed programs matched every output in both forms and storage modes. All other optimization executables were identical.

The evidence did not support promoting this trial. All apparent gains have intervals including zero. The confirmed losses persisted at a changed link placement with the hot loop itself at the same address. The profile confirms where the work changed but cannot explain the slowdown from instruction counts alone. The previous pushed compiler remains the comparator. The holdouts were not timed for the trial.

| Case | Boundary | Previous | Trial | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| small | Complete call | 1.116× | 1.127× | -0.9% | -2.6% to +11.3% |
| small | Compiled entry | 1.354× | 1.118× | +21.1% | -1.7% to +23.1% |
| stock | Complete call | 1.049× | 1.099× | -4.5% | -4.8% to -4.2% |
| stock | Compiled entry | 1.051× | 1.093× | -3.8% | -4.2% to -0.1% |
| large | Complete call | 1.345× | 1.098× | +22.4% | -4.0% to +23.1% |
| large | Compiled entry | 1.044× | 1.091× | -4.3% | -4.5% to -3.9% |

## Code address diagnostic

Both placements used 48 blocks with all six execution orders. The aligned loop used a private link copy with only the Mach-O section alignment field changed. Every generated instruction and all tested outputs matched.

| Case | Matching address | Previous | Trial | Speedup | Paired 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| large, entry | entry | 1.037× | 1.088× | -4.7% | -6.1% to -3.4% |
| large, entry | loop | 1.035× | 1.071× | -3.4% | -5.0% to -2.5% |
| stock, whole | entry | 1.058× | 1.102× | -4.0% | -4.5% to -3.2% |
| stock, whole | loop | 1.059× | 1.103× | -4.0% | -4.8% to -3.5% |
