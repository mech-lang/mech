# Compiler-assigned product storage

The measured candidate is `0863d1177777bb20ad4c00a52118aa1615a7a228`. Its freshly measured comparator is `1c3247242d7e854b3d60b52a79c6303332e475c5`. Compile the unchanged source from either its original or decoded form. The ordinary compact v2 entry takes the existing input and output descriptors. The direct entry takes a valid synchronous typed input packet, a writable final destination, and its capacity in F64 cells. Users supply no intermediate matrices or layout.

## Independent confirmation

Ratios express Mech time divided by the matched strict C time. Speedup is 100 × (previous ratio / new ratio − 1). Every comparison used 24 balanced blocks and a fresh process per observation. The screen and confirmation used independent schedules. None of these measurements use a caller-supplied workspace.

| Program | Previous complete call | New complete call | Speedup | Paired 95% speedup interval | Direct kernel / C | 95% interval for kernel / C |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 3mm | 1.698× | 1.463× | +16.0% | −2.6% to +32.1% | 1.322× | 1.187× to 1.555× |
| Doitgen | 1.217× | 0.771× | +57.8% | +29.5% to +68.1% | 0.702× | 0.648× to 0.769× |

Doitgen beat C on both boundaries. 3mm's complete-call improvement was inconclusive on confirmation. Its screen measured +29.3% with a 95% interval of +5.0% to +47.7%. The previous compiler had no equivalent final-destination entry, so only the current direct-kernel ratio is available. The separate prepared-system series uses an existing heap and excludes reclamation. Its results are in `prepared-system/`.

The complete-call timers include compact packet binding, heap setup, required storage, all arithmetic, output release and final cleanup. Both C and Mech pause between computation and cleanup to inspect the actual result. C uses its published allocations, including E, F and G for 3mm and the per-call sum buffer for in-place Doitgen. For the kernel comparison the caller prepares the input and visible destination. Mech checks geometry and assigns scratch during the timed call. The direct-output ABI receives the caller's destination extent. The ordinary ABI returns output dimensions.

## Placement and coverage

For MINI 3mm the plan derives 2,304 B for E and 3,168 B for F. Their lifetimes overlap. Both reside in the arithmetic function's stack frame. The 5,472 B of live intermediate payload fits the 8,192 B scratch tier. The complete arithmetic frame is 8,240 B. The 2,816 B final result is the sole ordinary heap payload. Measured ordinary system allocations fell from six to one and direct execution made zero. Doitgen has one escaping result and no internal product matrix. Ordinary execution used one 7,680 B allocation with both compilers. Direct execution made zero. Doitgen's time gain therefore cannot be attributed to removing an ordinary heap allocation.

Selection used two optimization-set programs. The other thirteen optimization Objects were byte-identical. All thirty unchanged programs passed ordinary complete-output checks in source and decoded forms on both compiler versions. Independent geometry witnesses cover strict accumulation, lifetime reuse, fanout, aliases, zero axes, source errors, retries and a shape above the stack tier. For the large shape the ordinary v2 entry completes via its previous dynamic path. The direct entry refuses before writing. Mixed product/elementwise graphs currently retain their earlier implementation. Both scored entries use the same generated arithmetic function for a selected program.

Retain the automatic storage change on the optimization evidence. These are two individual results. The full optimization and holdout partitions have no timing estimate on the new boundaries. The stored archives and `files.json` cover both timing stages, complete outputs, object hashes, allocation diagnostics, linked machine code and native tests. These measurements are pinned to the compiler revision at the top of this record.
