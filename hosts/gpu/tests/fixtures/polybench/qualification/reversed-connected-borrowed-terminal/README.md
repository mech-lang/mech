# Publish connected products through a borrowed terminal entry

A connected rank update and its two ordered products can bind incoming arrays directly when the complete region consumes the input packet and returns the sole untouched result slot. The entry checks each borrowed matrix's geometry and span. The existing allocator checks the input spans against inline owner storage, reserves a fully overwritten result, and publishes its owner after the unchanged helper completes. Owned inputs, mismatched geometry and allocation refusal use the existing checked native entry.

| Reached work, GEMVER | Previous | Current |
|---|---:|---:|
| Entry code bytes | 27,592 | 1,356 |
| Entry stack bytes | 976 | 176 |
| Logical final payload requests | 1 | 1 |
| Logical final payload bytes | 320 | 320 |
| System allocations in the complete call | 1 | 0 |

The numerical helper is byte-identical in both original and decoded Objects. The allocation census links both Objects with the same inline-capable runtime. A separate complete-call comparison with that same linkage moved GEMVER from 1.4138× to 1.0095×, a +40.05% speedup. [Machine code](reached-work.json) · [Allocation census](allocation-census.json) · [Same-runtime measurement](same-runtime-result.json)

## Fresh matched GEMVER timings

| Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval | Below C |
|---|---:|---:|---:|---:|---:|
| Complete call | 1.3429× | 1.0573× | +27.01% | +20.54% to +32.77% | 1/6 |
| Compiled entry | 0.9902× | 0.7204× | +37.46% | +29.04% to +42.97% | 6/6 |

Both Mech versions and strict C were timed afresh on the existing complete and compiled-entry clocks. Each pooled estimate equally weights the matched ratios of medians. [Pooled estimates](pooled-timings.json) · [Matched results](scores.json)

| Full optimization run | Arm | Complete-call geomean | Entry geomean | Complete-call wins | Entry wins | Both |
|---|---|---:|---:|---:|---:|---:|
| First | Previous | 0.9569× | 0.9169× | 12/15 | 12/15 | 11/15 |
| First | Current | 0.9433× | 0.8707× | 12/15 | 13/15 | 12/15 |
| Repeat | Previous | 0.9438× | 0.9105× | 12/15 | 11/15 | 11/15 |
| Repeat | Current | 0.9112× | 0.8990× | 12/15 | 12/15 | 11/15 |

GEMVER is the sole changed Object and timing worker. The December 5 parity holdout measured 15/15 at both boundaries. [Frozen reference](../complete-and-compiled-entry-parity/README.md)

### Optimization set, full repeat

| Program | Complete call / C | Compiled entry / C |
|---|---:|---:|
| jacobi-1d | 1.9040× | 1.5483× |
| adi | 1.3741× | 1.3633× |
| fdtd-2d | 1.0119× | 0.9971× |
| gemver | 0.9894× | 0.7690× |
| jacobi-2d | 0.9720× | 0.9048× |
| floyd-warshall | 0.9536× | 0.9399× |
| ludcmp | 0.9082× | 1.0199× |
| heat-3d | 0.8900× | 0.8643× |
| syr2k | 0.8505× | 0.8444× |
| syrk | 0.8269× | 0.5611× |
| trmm | 0.8107× | 0.7115× |
| symm | 0.7916× | 0.9299× |
| trisolv | 0.7298× | 0.9027× |
| lu | 0.7031× | 0.6837× |
| gesummv | 0.5457× | 0.8629× |

All 30 programs passed strict C qualification and reproduced the previous Mech bits in original and decoded form. The linked checks cover owned inputs, occupied owner storage, aliases, invalid dimensions, bounded denial, signed zeros, and nonfinite values. A separate rectangular case varies the shape of the same connected computation. The observed original and decoded Objects match the previous compiler. [Source-work identity](source-work-object-identity.json) · [Output qualification](qualification.json) · [Linked checks](phase-edges.json) · [Rectangular witness](rectangular-witness.json)
