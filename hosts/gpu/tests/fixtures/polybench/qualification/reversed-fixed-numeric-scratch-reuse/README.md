# Reuse fixed-size numeric backing in compact loops

Previous compiler `6c21f192819361058ea58c80c11c86b5dcc2a41b`. The compact emitter recognizes repeated allocations whose checked constant extent fits the reusable 4 KiB class. The helper uses a separate lazy bank with four slots. Releasing a live numeric owner returns its slot for later requests in the same invocation. Both allocation paths use the existing checked geometry, zeroing and bounded workspace accounting.

| ADI complete-call work | Previous | Current |
| --- | ---: | ---: |
| System allocation calls | 204 | 43 |
| Gross bytes requested from system allocator | 352,072 | 105,368 |
| 3,200 B payload requests to system allocator | 101 | 20 |
| Separate 48 B owner requests | 81 | 0 |
| Logical peak payload bytes | 16,160 | 16,160 |

The lazy bank reserves 16,384 B. ADI still records 141 logical requests and the same output bits and allocator counters for logical initialization and copies. The compiler selects 12 fixed-extent sites in each source form. [Allocation census](allocation-work.json)

| ADI, four matched sweeps with the same runtime | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.0279× | 0.9257× | +11.05% | +9.14% to +12.57% |
| Compiled entry | 1.0224× | 0.9306× | +9.86% | +8.11% to +11.61% |

ADI beats strict C on both clocks in every matched sweep. The two full optimization sweeps change only ADI's Objects and timing workers. [Pooled ADI results](pooled.json) · [Matched scores](scores.json)

| Full optimization sweep | Complete call / C | Compiled entry / C | Complete-call wins | Compiled-entry wins |
| --- | ---: | ---: | ---: | ---: |
| First match | 0.8436× | 0.8389× | 14/15 | 14/15 |
| Second match | 0.8473× | 0.8323× | 14/15 | 15/15 |
| Delivery comparison | 0.8512× | 0.8552× | 13/15 | 14/15 |

The delivery comparison links the former and current runtimes separately under matching timer and adapter sources. It verifies each runtime against its own host manifest and checks the same C controls. [Host fingerprints](delivery-hosts.json) · [Delivery comparison plan](runtime-delivery-confirmation/plan.json)

The preliminary experiment rewrote loop allocations for thirteen optimization Objects. Its TRMM worker retained the same 2,488 bytes of unit-upper kernel instructions and had slower full-sweep timings. Narrowing eligibility to proved class-sized allocations restores the exact TRMM Object and preserves ADI's measured reduction. [Preliminary comparison](preliminary-scope.json)

All 30 original and decoded programs pass strict C validation and match the preceding Mech output bits. ADI passes the linked changed-input, nonfinite, alias, bounded and allocation-refusal cases. [Suite qualification](qualification.json) · [ADI edge qualification](phase-edges.json) The standalone runtime passes 31 default-storage checks and 44 checks with twelve caller owner records.

The parity holdout remains at its frozen December 5 reference of 15/15 on both clocks. [Frozen reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

## Nine fresh optimization sweeps

The nine schedules and actors were pinned together before timing. Each clock used 24 matched triples per program per sweep. Per-program results pool the nine ratios of medians with an equal-weight geometric mean. Complete-call ties use integer clock ticks. Compiled-entry results retain the recorded strict C precision. [Predeclared plan](parity-confirmation/plan.json) · [Pooled results](parity-confirmation/pooled.json)

The optimization set reaches **15/15 complete-call wins** and **14/15 compiled-entry wins**. LUDCMP is the remaining compiled-entry gap.

| Benchmark | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| fdtd-2d | 0.9973× | 0.9733× |
| jacobi-2d | 0.9889× | 0.8860× |
| gemver | 0.9704× | 0.7184× |
| floyd-warshall | 0.9451× | 0.9504× |
| adi | 0.9393× | 0.9217× |
| ludcmp | 0.9014× | 1.0261× |
| heat-3d | 0.8810× | 0.8430× |
| symm | 0.8704× | 0.8653× |
| jacobi-1d | 0.8448× | 0.8359× |
| trisolv | 0.7765× | 0.9691× |
| gesummv | 0.7399× | 0.8944× |
| trmm | 0.7279× | 0.6223× |
| syr2k | 0.7146× | 0.8354× |
| syrk | 0.7082× | 0.7579× |
| lu | 0.6849× | 0.6982× |
| **Geometric mean** | **0.8391×** | **0.8457×** |
