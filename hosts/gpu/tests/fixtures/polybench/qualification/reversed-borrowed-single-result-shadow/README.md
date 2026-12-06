# Bind single-result private phases through the borrowed entry

The compiler follows the existing copy-only prefix and terminal result proof to bind one returned private array. It allocates the same stage banks and calls the same numerical function through the small native entry. The checked source handles owned inputs, unavailable staging, changed geometry and a failed phase. The successful path releases unreturned banks before publishing the result.

| Program | Previous entry code bytes | Current entry code bytes | Previous entry stack bytes | Current entry stack bytes |
|---|---:|---:|---:|---:|
| floyd-warshall | 7,892 | 592 | 1,280 | 224 |
| heat-3d | 14,912 | 824 | 2,112 | 256 |
| jacobi-1d | 6,040 | 960 | 864 | 480 |
| jacobi-2d | 79,784 | 972 | 3,840 | 272 |
| lu | 11,632 | 596 | 2,016 | 224 |

The numerical phase was byte-identical on all five programs in original and decoded form. The entry sizes describe the admitted functions. Checked replay is also present in the Objects. [Machine code evidence](reached-entry-work.json)

## Matched results

| Program | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval | Below C |
|---|---|---:|---:|---:|---:|---:|
| floyd-warshall | Complete call | 0.9422× | 0.9483× | -0.64% | -1.15% to +0.30% | 6/6 |
| floyd-warshall | Compiled entry | 0.9461× | 0.9413× | +0.51% | -0.44% to +1.20% | 6/6 |
| heat-3d | Complete call | 0.8742× | 0.8627× | +1.34% | +0.26% to +2.35% | 8/8 |
| heat-3d | Compiled entry | 0.8554× | 0.8573× | -0.22% | -1.28% to +0.72% | 8/8 |
| jacobi-1d | Complete call | 2.3911× | 2.0176× | +18.51% | +12.36% to +26.60% | 0/8 |
| jacobi-1d | Compiled entry | 1.4705× | 1.4326× | +2.65% | -3.48% to +7.10% | 0/8 |
| jacobi-2d | Complete call | 0.9902× | 0.9721× | +1.87% | +0.60% to +3.19% | 7/8 |
| jacobi-2d | Compiled entry | 0.8874× | 0.8903× | -0.33% | -1.39% to +1.01% | 8/8 |
| lu | Complete call | 0.6954× | 0.6807× | +2.17% | -0.78% to +3.72% | 6/6 |
| lu | Compiled entry | 0.6689× | 0.6733× | -0.65% | -2.30% to +1.77% | 6/6 |

Each comparison times both Mech versions and strict C afresh. Each pooled estimate equally weights the ratios of the corresponding matched medians. [Matched observation results](scores.json) · [Pooled estimates](pooled-timings.json)

| Full optimization run | Arm | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---|---:|---:|---:|---:|---:|
| First | Previous | 0.9538× | 0.9137× | 12/15 | 11/15 | 11/15 |
| First | Current | 0.9482× | 0.9060× | 11/15 | 12/15 | 10/15 |
| Repeat | Previous | 0.9894× | 0.9200× | 12/15 | 11/15 | 11/15 |
| Repeat | Current | 0.9611× | 0.8999× | 12/15 | 12/15 | 11/15 |

The December 5 parity holdout measured 15/15 at both boundaries, with geometric means of 0.8116× and 0.8511× C. [Frozen reference](../complete-and-compiled-entry-parity/README.md)

### Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 2.2952× | 1.3640× |
| adi | 1.3964× | 1.4075× |
| gemver | 1.2827× | 0.9894× |
| jacobi-2d | 0.9889× | 0.9101× |
| fdtd-2d | 0.9879× | 0.9729× |
| floyd-warshall | 0.9505× | 0.9459× |
| syr2k | 0.9180× | 0.8486× |
| symm | 0.8942× | 0.8714× |
| ludcmp | 0.8758× | 1.0071× |
| heat-3d | 0.8733× | 0.8436× |
| syrk | 0.8309× | 0.6886× |
| trisolv | 0.8108× | 0.8998× |
| trmm | 0.7463× | 0.6476× |
| lu | 0.6866× | 0.6927× |
| gesummv | 0.6663× | 0.7407× |

All 30 programs passed strict C qualification and reproduced the previous output bits in original and decoded form. Linked tests cover owned input retention, occupied heap storage, changed geometry, aliases, signed zeros, nonfinite values and bounded allocation. The ten observed Objects are byte-identical. [Output qualification](qualification.json) · [Linked edge checks](phase-edges.json) · [Source-work identity](source-work-object-identity.json)
