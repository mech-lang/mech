# Initialize a proved complete triangular solve in its final backing

The compiler starts the first row from the checked positive-zero sum and reuses the ordered paired-row kernel. The proof follows the source state transitions and verifies that each row reads only the solved prefix. The ordinary inline owner capacity stays the same. The compiler publishes the result only after every cell succeeds. Bounded storage and numerical misses resume the checked source computation.

| TRISOLV executed storage work | Previous | Current |
|---|---:|---:|
| Payload requests | 1 | 1 |
| Peak live payload | 320 B | 320 B |
| Initialized seed bytes copied | 320 B | 0 B |

Both compilers use the same compact runtime source, linkage features and frozen strict C controls. The only changed timing workers run TRISOLV. [Executed storage and identities](executed-work.json)

## Eight fresh matched TRISOLV comparisons

| Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval |
|---|---:|---:|---:|---:|
| Complete call | 0.8231× | 0.7335× | +12.21% | +6.49% to +16.34% |
| Compiled entry | 1.1142× | 0.9150× | +21.77% | +16.21% to +28.21% |

TRISOLV came in below C on both clocks across all eight planned matches. The estimates pool each run's ratio of medians. [Pooled estimates](pooled-trisolv.json) · [Matched observations](scores.json)

## Full optimization-set comparisons

| Run | Arm | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---|---:|---:|---:|---:|---:|
| First | Previous | 1.0002× | 0.9137× | 11/15 | 11/15 | 10/15 |
| First | Current | 0.9781× | 0.9036× | 11/15 | 10/15 | 10/15 |
| Repeat | Previous | 0.9874× | 0.9114× | 10/15 | 11/15 | 9/15 |
| Repeat | Current | 0.9882× | 0.9128× | 10/15 | 11/15 | 10/15 |

Fourteen optimization programs keep byte-identical timing workers in both arms. The parity holdout's frozen December 5 tally is 15/15 on both clocks, with geometric means of 0.8116× and 0.8511× C. [Frozen reference](../complete-and-compiled-entry-parity/README.md)

### Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.3337× | 1.3654× |
| adi | 1.4035× | 1.3678× |
| gemver | 1.3139× | 1.0209× |
| jacobi-2d | 1.1722× | 1.0108× |
| fdtd-2d | 1.0000× | 0.9761× |
| floyd-warshall | 0.9321× | 0.9516× |
| ludcmp | 0.9224× | 0.9702× |
| syr2k | 0.9209× | 0.8415× |
| symm | 0.9119× | 0.8821× |
| heat-3d | 0.9054× | 0.8993× |
| syrk | 0.8612× | 0.6730× |
| trmm | 0.8344× | 0.5642× |
| gesummv | 0.7281× | 0.9027× |
| lu | 0.7094× | 0.6679× |
| trisolv | 0.6838× | 0.9587× |

All 30 benchmark programs pass strict C qualification and match the previous outputs bit for bit in original and decoded form. Linked checks cover alternate bounds, unchanged first cells, aliases, signed zeros, exceptional arithmetic and bounded refusal. An eleven-row solve matches an independent ordered calculation. The compact runtime passed 41 tests in the measured layout, including the checked inline reservation's overlapping-input case. [All benchmark outputs](qualification.json) · [Checked boundary cases](phase-edges.json) · [Alternate extent](alternate-solve.json)
