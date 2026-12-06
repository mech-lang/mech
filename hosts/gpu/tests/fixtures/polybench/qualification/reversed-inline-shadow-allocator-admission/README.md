# Admit small shadow results in the inline allocator

A borrowed shadow entry with a sole inline-sized result already uses an allocator that rejects bounded backing before reservation. The compiler now relies on that refusal path for a phase whose other writable banks fit in private caller storage. The same static condition selects the reservation and omits the preceding storage mode query. Bounded replay retains source-order allocation failures.

| Jacobi 1D work | Previous | Current |
|---|---:|---:|
| Entry code bytes | 680 | 652 |
| Entry stack bytes | 240 | 240 |
| Separate storage mode queries | 1 | 0 |
| Result reservations | 1 | 1 |
| Numerical phase code bytes | 976 | 976 |

The numerical phase matches byte for byte in original and decoded Objects. [Entry evidence](entry-work.json)

## Fresh Jacobi 1D comparisons

| Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval |
|---|---:|---:|---:|---:|
| Complete call | 1.6054× | 1.4745× | +8.88% | -0.64% to +16.93% |
| Compiled entry | 1.0322× | 0.9753× | +5.84% | -0.09% to +15.62% |

Eight fresh comparisons time both compilers and strict C at each boundary. The first four comparisons included the two full optimization runs. Their speedup intervals included zero, so four more focused comparisons were run. The pooled estimate gives each comparison equal weight. Complete calls improved in seven of eight matches. Compiled entry improved in six of eight and finished below C in six. Both pooled intervals still include zero. [Pooled timings](pooled-jacobi.json) · [Matched results](scores.json)

| Full optimization run | Arm | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---|---:|---:|---:|---:|---:|
| First | Previous | 0.9088× | 0.8589× | 11/15 | 13/15 | 11/15 |
| First | Current | 0.8806× | 0.8594× | 12/15 | 13/15 | 12/15 |
| Repeat | Previous | 0.9331× | 0.8573× | 11/15 | 12/15 | 10/15 |
| Repeat | Current | 0.9014× | 0.8671× | 11/15 | 13/15 | 10/15 |

Jacobi 1D is the sole changed Object and timing worker. The frozen December 5 parity holdout measured 15/15 at both boundaries. [Frozen parity holdout](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

### Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 1.2986× | 0.9105× |
| adi | 1.2900× | 1.2678× |
| gemver | 1.1643× | 0.8044× |
| fdtd-2d | 1.0030× | 0.9786× |
| jacobi-2d | 0.9720× | 0.8798× |
| syr2k | 0.9476× | 0.8116× |
| floyd-warshall | 0.9421× | 0.9477× |
| ludcmp | 0.9224× | 0.9982× |
| trmm | 0.8864× | 0.6248× |
| heat-3d | 0.8689× | 0.8455× |
| syrk | 0.7968× | 0.6260× |
| trisolv | 0.7643× | 1.0228× |
| symm | 0.7337× | 0.8708× |
| lu | 0.7093× | 0.6791× |
| gesummv | 0.5511× | 0.9587× |

All 30 programs pass strict-C qualification and reproduce the prior output bits in original and decoded form. The linked checks compare bounded and automatic allocation, zero steps, signed-zero results, NaNs, aliases and incorrect shapes. [Qualification](qualification.json) · [Replay checks](phase-edges.json)
