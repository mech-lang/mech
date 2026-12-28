# Deriche timing boundaries

Each observation uses a fresh process, one warm-up and one measured call on the same 64 × 64 input. The stage estimator takes the median for each of three actors over 24 balanced blocks, then divides the Mech median by its C control median. Screen and confirmation use independent schedules. This receipt covers Deriche only.

| Actor | Ready before the clock starts | Inside the timer | After computation |
| --- | --- | --- | --- |
| Pinned strict C kernel | Initialized scalar and input, allocated imgOut/y1/y2, snapshots restored after warm-up, cache preparation | The published coefficient calculation, four causal/anti-causal filters and two image combines | Timer stops before inspection. The measured invocation has no charged allocation or release. |
| Mech prepared ordinary entry | Restored input and bound packet, owner storage, system heap, result descriptor, cache preparation | One complete `mech_compact_closed_v2` call, including required internal storage, result creation and publication | Timer stops before inspection, returned-owner release and heap cleanup. |
| Strict C complete call | Initialized scalar and input image, cache preparation | Allocate imgOut and both scratch images, then execute the same strict kernel. A second timed interval frees all three images. | All 4,096 pixels are checked between the two timed intervals. The input remains caller-owned. |
| Mech complete call | Caller’s restored scalar and image, cache preparation | Bind input packet, set up result descriptor, owner storage and system heap, execute the same ordinary Object, then separately time returned-owner release and heap cleanup | All 4,096 pixels are checked between the timed computation and cleanup intervals. The input remains caller-owned. |

The whole comparison gives both implementations the input and scalar and charges each for producing and disposing of the result. C calls the kernel with ordinary pointers and three aligned allocations. Mech constructs its ABI descriptors, maintains owners and may choose different scratch storage. The prepared comparison gives C all four image buffers before its timer, while Mech’s ordinary entry still creates its returned matrix and any internal storage. This ratio includes that residual storage and ownership difference.

Both languages scan 32,770 KiB of zeroed doubles before the timed call. C uses `calloc`, a sequential sum and `free`. Rust uses a zeroed `Vec`, a sequential sum guarded by `black_box`, and drops it. This matches the intended cache-preparation workload. Actual cache residency and allocator reuse are unmeasured. Process startup, input ingress, cache preparation and numerical validation are outside the measured intervals. C uses `CLOCK_UPTIME_RAW` on this host, the pinned C adapter subtracts double-precision timestamps, the complete C adapter uses integer nanoseconds, and the Mech host uses Rust `Instant`.

The strict C kernel is 1,892 bytes. Its full 473-instruction sequence and call targets match the pinned baseline. The displacement words of three calls to `exp` and one call to `exp2` change with linked layout. Candidate and previous Mech use identical host sources, compile flags, packets and runtime. Their full checksums are recorded in `timing-binding.json`.

## Source locations

- `scripts/polybench_compact/deriche-complete.c` lines 12–20 and 38–46 contain the C complete clock, allocation, kernel and cleanup.
- `scripts/prepare-polybench-c.py` generates the pinned baseline adapter. The emitted `raw-c/deriche.c` in each evidence archive shows warm-up and snapshot restoration at lines 46–56, cache preparation and timing at lines 62–68, and inspection starting at line 70. The recorded command passes the single argument `1`, leaving its optional fresh-allocation branch disabled.
- `scripts/polybench_compact/deriche.rs` line 34 flushes before the ordinary whole call. `scripts/polybench_compact/automatic.rs` lines 69–86 and 98–113 enclose its two timed intervals.
- `scripts/polybench_compact/durbin.rs` contains the prepared helper shared by Deriche. Lines 7–22 construct the heap/result packet, flush the cache and time the native entry. Lines 23–46 inspect and release its returned image.
- `scripts/polybench_compact/worker.rs` line 47 and `upstream/utilities/polybench.c` line 112 in the C evidence describe cache preparation. `assembly-audit.json` records the strict C instruction and call checks.

## Restoring the native runner evidence

Run `python3 compact-evidence.py restore --bundle raw-stages.tar.xz --out restored` from this directory. It verifies and reconstructs the four native stage archives byte for byte, including the score actors, C control, pinned C binary, raw stdout and stderr, and their original timing plans. Each archive hash matches the corresponding `result.json`. The separate `qualification/checked-calls.tar.xz` contains the untimed original/decoded checks, changed-input, retry and retained-result feedback witnesses.
