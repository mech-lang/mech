# Private matrix banks through terminal numeric states

A numeric state can drop managed fields when its exact tag cannot continue the recurrence. The projected layout keeps the physical bank private through the phase. Tag-flow and version proofs still restrict which fields each observation can read. The complete checked phase publishes its single returned array and releases every unreturned owned bank. A refusal or bounded heap takes the original checked source path.

Jacobi 1D and Heat 3D now use two payload requests each in place of forty. The original and decoded programs match the preceding compiler bit for bit and pass the strict C output checks. The only changed Objects across all thirty programs belong to these two cases.

| Program | Previous payload requests | Current payload requests | Previous requested bytes | Current requested bytes |
|---|---:|---:|---:|---:|
| Jacobi 1D | 40 | 2 | 9,600 | 480 |
| Heat 3D | 40 | 2 | 320,000 | 16,000 |

| Run | Benchmark | Boundary | Previous Mech/C | Current Mech/C | Speedup |
|---|---|---|---:|---:|---:|
| Focused | Heat 3D | Complete call | 9.876× | 9.351× | +5.62% |
| Focused | Jacobi 1D | Complete call | 12.406× | 8.753× | +41.74% |
| Focused | Heat 3D | Compiled entry | 9.928× | 9.381× | +5.83% |
| Focused | Jacobi 1D | Compiled entry | 10.286× | 7.190× | +43.06% |
| Full | Heat 3D | Complete call | 9.955× | 9.476× | +5.05% |
| Full | Jacobi 1D | Complete call | 10.952× | 7.618× | +43.76% |
| Full | Optimization geometric mean | Complete call | 4.194× | 4.100× | +2.30% |
| Full | Heat 3D | Compiled entry | 9.920× | 9.531× | +4.08% |
| Full | Jacobi 1D | Compiled entry | 10.609× | 7.156× | +48.25% |
| Full | Optimization geometric mean | Compiled entry | 4.260× | 4.173× | +2.07% |
| Full confirmation | Heat 3D | Complete call | 9.852× | 9.433× | +4.45% |
| Full confirmation | Jacobi 1D | Complete call | 11.641× | 7.992× | +45.67% |
| Full confirmation | Optimization geometric mean | Complete call | 4.243× | 4.111× | +3.23% |
| Full confirmation | Heat 3D | Compiled entry | 9.844× | 9.452× | +4.14% |
| Full confirmation | Jacobi 1D | Compiled entry | 10.547× | 7.348× | +43.53% |
| Full confirmation | Optimization geometric mean | Compiled entry | 4.285× | 4.217× | +1.61% |

| Set | Complete-call wins | Compiled-entry wins |
|---|---:|---:|
| Switched optimization set, full | 3/15 | 1/15 |
| Switched optimization set, full confirmation | 2/15 | 1/15 |
| Parity holdout, [frozen reference](../complete-and-compiled-entry-parity/README.md) | 15/15 | 15/15 |

A win requires the unrounded Mech/C median ratio to be below 1.0. GESUMMV measured 1.020× on both compiled-entry arms in the first full run. In the confirmation, Trisolv measured 1.00036× on complete calls and GESUMMV measured 1.03966× on compiled entry. Their timing executables are byte-identical between the comparison arms on both boundaries. The parity holdout has no new timing samples.

The edge checks exercise thirteen input variants per program and source form under system storage and three bounded storage configurations. They compare output bits, status, error origin, input immutability and bounded storage counters, including zero trips, alternate extents, aliasing and nonfinite inputs. Timing stages use 24 balanced observations each for the previous compiler, current compiler and strict C. Decompress observations in their stage directories to recompute ratios with rows from scripts/report-polybench-boundaries.py.
