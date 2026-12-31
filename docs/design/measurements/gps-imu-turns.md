# Where the resident GPS/IMU turn spends its time

26 December 2026 · Apple M3 · [Paired phase data](gps-imu-turns-apple-m3.csv) · [Four-executor data](gps-imu-admission-apple-m3.csv)

**Validating the input packet once cut median paired replay time by 7.01%.**
All 31 paired runs improved. The resident CPU spent 563 µs of the remaining
996 µs on resource planning. The packed comprehension took 34 µs over the
same twelve events. Draft 16 was opt-in for this measurement.

## What changed

The external coordinator used to convert each host update into a canonical
value and check it against every matching observation. After reserving a
turn, capture repeated the conversion and schema binding. The coordinator
now carries the validated values through [one admission](../../../src/runtime/src/runtime/program/external/coordinator/mod.rs).
Capture consumes that admission. It cannot receive a different packet.

Every observation still checks its own schema, including the actual shape
of a variable-width row. An absent source stays absent. Repeated sources
and malformed packets fail before reservation. The change keeps the live
grant checks, input ledger, staged effects, rollback and retry behavior.
It applies to ordinary resident host packets too.

## Exclusive costs on the resident CPU

The [profile driver](../../../hosts/gpu/src/bin/draft16_gps_imu/main.rs) ran
the same optimized [program](../../../examples/draft16/gps-imu.mec) before
(`01db139b7a`) and after (`4c6289a72b`) changing admission. Each of the 31
pairs used two new processes, with the order reversed on even rounds.
Within each process, one warmed instance measured allocation traffic and
a separate warmed instance measured elapsed time. Each measurement covered
twelve attempts, including a failing turn and its retry. The driver
verified the values, retained rows, effect order and dispatch counters
after each attempt.

The table reports medians of per-replay sums. Paired changes use the median
of the individual after/before ratios. Independently computed medians need
not sum to the total. Requested bytes include reallocations and measure
allocator traffic. Peak live memory was outside this experiment.

| Phase | Before µs | After µs | Paired change | Faster pairs | Allocation requests | Requested bytes |
|---|---:|---:|---:|---:|---:|---:|
| admission | 22.586 | 22.586 | +0.23% | 14/31 | 584 → 584 | 60,492 → 60,492 |
| grants | 50.666 | 50.878 | +0.16% | 13/31 | 608 → 608 | 40,128 → 40,128 |
| validation | 161.751 | 86.461 | -46.51% | 31/31 | 4,144 → 2,075 | 422,594 → 214,226 |
| scheduling | 11.748 | 11.914 | -0.04% | 16/31 | 0 → 0 | 0 → 0 |
| planning | 563.147 | 562.952 | -0.02% | 16/31 | 13,878 → 13,878 | 2,030,448 → 2,030,448 |
| history | 66.584 | 67.210 | +0.53% | 11/31 | 172 → 172 | 122,752 → 122,752 |
| filter | 34.204 | 33.792 | -1.47% | 23/31 | 99 → 99 | 37,026 → 37,026 |
| execution | 110.916 | 112.280 | +1.01% | 8/31 | 564 → 564 | 272,694 → 272,694 |
| staging | 20.790 | 21.126 | +1.00% | 4/31 | 282 → 282 | 18,473 → 18,473 |
| publication | 11.872 | 11.960 | +0.35% | 15/31 | 0 → 0 | 0 → 0 |
| delivery | 3.249 | 3.248 | +0.03% | 13/31 | 27 → 27 | 1,107 → 1,107 |
| other | 10.871 | 11.043 | +1.98% | 10/31 | 48 → 48 | 3,780 → 3,780 |
| replay | 1068.874 | 995.670 | -7.01% | 31/31 | 20,406 → 18,337 | 3,009,494 → 2,801,126 |

Validation accounts for all 2,069 eliminated allocation requests and
208,368 fewer requested bytes. A GPS-only packet with all 1,080 readings
accepted fell from 97.833 to 94.959 µs and from 1,828 to 1,745 requests.
An IMU-only packet fell from 26.541 to 18.792 µs and from 496 to 290 requests.
The larger decrease on the IMU path coincides with removing the second
conversion of a three-lane floating matrix. The GPS row already uses
dense unsigned storage.
The rejected combined packet fell from 83.291 to 73.042 µs. The next
attempt still used the last committed history.

The [phase recorder](../../../src/engine/src/resident/turn_profile.rs) uses
nested, exclusive scopes on the turn thread. Entering a child pauses the
parent. The driver checks the sum of requests and bytes against a separate
whole-turn counter. Timing includes the cost of reading the clocks and
switching scopes. Small changes outside validation should be treated as
noise. The production build omits the probes.

| Scope | Work charged |
|---|---|
| Admission | Acquire authorized samples, construct the host packet, enqueue, match inputs and reserve the turn. |
| Grants | Revalidate the admission proof against the current grants. Additional checks inside acquisition and delivery stay with those phases. |
| Validation | Bind host values, capture observations and facts, install inputs and check constraints. |
| Scheduling | Choose triggers and run the scheduling loop outside the nested work below. |
| Planning | Derive live memory facts, plan the turn and refine operation resource budgets. |
| History | Execute retained state writers and steps with state capture, including abort cleanup. This includes state beyond the two GPS lags. |
| Filter | Run the comprehension and build its candidate result. |
| Execution | Execute the other graph operations, including numeric kernels. |
| Staging | Evaluate deferred operations, prepare effects and reserve outbox capacity. |
| Publication | Materialize and publish changed results, finalize the turn record and commit intents. |
| Delivery | Complete the provider protocol and drain the ordered outbox into the in-memory sink. |
| Other | Account for work outside those scopes, including return and error handling. |

Resource planning still accounts for 13,878 requests per replay, or 75.7%
of all requests. Its median time accounts for 56.5% of the replay. The next
experiment should isolate repeated derivation of call layouts from checks
of current extents, retained readers and the live budget. A cached layout
would still need to pass those checks on the executed path.

## Release build across four executors

The second run used commit `820b18bfb7` without profiling, with the new
admission code enabled in every configuration. Eleven rounds rotated
eleven configurations over the same twelve events for each executor.
All 5,808 attempts matched the oracle, including 5,324 commits and 484
deliberate aborts. The GPU adapter identified itself as Apple M3 (Metal).
The graph uses the common resident coordinator, filter and history.
Only eligible floating arithmetic changes executor. The native row uses
Cranelift JIT. This experiment does not cover standalone AOT execution.

The table gives median milliseconds per replay. `off` disables all passes
and optimized numeric kernels. `baseline` enables those kernels alone.
`prior` enables the six earlier passes too. `on` also enables packing.
The last column is the median of paired `prior / on` ratios. The two
modes used identical 35-node, 10-constant, 20,643-byte graphs.

| Executor | Off ms | Baseline ms | Prior ms | On ms | Packing added to prior |
|---|---:|---:|---:|---:|---:|
| Interpreter | 104.502 | 104.916 | 76.035 | 1.091 | 70.04× |
| Resident CPU | 104.174 | 104.428 | 75.794 | 0.946 | 80.00× |
| Native JIT | 104.045 | 104.628 | 75.952 | 0.958 | 79.44× |
| Metal | 468.622 | 319.117 | 163.086 | 94.494 | 1.72× |

All 44 packing comparisons improved. The optimized resident replay made
18,337 requests for 2,801,126 bytes, matching the instrumented allocation
pass. The GPS-only packets accepting zero and 1,080 readings each made
1,745 requests. The empty packet made 1,741. The [earlier 74.4× measurement](gps-imu-packed.md)
used a different revision. Only the alternating profile above isolates
the effect of admission from other changes and run-to-run variation.

### Individual passes

Each cell gives the median paired change in replay time with a single
pass enabled relative to `baseline`. A negative value means less time.
The effects overlap, so adding these percentages would be misleading.
The [summary script](../../../scripts/summarize-gps-imu.py) also prints
the middle 50%, wins, allocation changes and separate load costs.

| Pass | Interpreter | Resident CPU | Native JIT | Metal |
|---|---:|---:|---:|---:|
| Initializer folding | +0.10% | +0.03% | −0.03% | +0.13% |
| Unit tagging | −26.53% | −26.56% | −26.54% | −6.80% |
| Capacity reservation | −0.39% | −0.31% | −0.24% | −0.05% |
| History sharing | −0.49% | −0.51% | −0.62% | −0.33% |
| Effect staging | −0.04% | −0.07% | −0.09% | +0.18% |
| Lane batching | +0.07% | −0.18% | −0.04% | −40.18% |
| Packed comprehension | −98.55% | −98.69% | −98.68% | −29.91% |

Packing had the largest CPU effect. Batching reduced GPU dispatch work.
Capacity reservation saved 130,152,230 requested bytes in the general
builder even though its timing effect was small. Staging removed 11
requests per replay. Folding operates during loading, so the turn
measurements give little evidence about its value.

## Reproduction

This run used macOS 27.2.1 on arm64 with Rust 1.96.0-nightly
(`ec818fda3`). Run the following from the repository root with an idle
machine and Metal available. The first loop builds the two probe binaries
in temporary worktrees. The ordinary release build has profiling disabled.

```sh
set -eu
probe_dir=$(mktemp -d)
for revision in 01db139b7a 4c6289a72b; do
  git worktree add --detach "$probe_dir/src" "$revision"
  (cd "$probe_dir/src" && cargo build --locked --release -p mech-gpu \
      --features gps-imu-profile --bin draft16-gps-imu --target-dir "$probe_dir/build")
  cp "$probe_dir/build/release/draft16-gps-imu" "$probe_dir/$revision"
  git worktree remove "$probe_dir/src"
done
python3 scripts/profile-gps-imu.py collect "$probe_dir/01db139b7a" \
  "$probe_dir/4c6289a72b" --samples 31 > turns.csv
python3 scripts/profile-gps-imu.py report turns.csv

cargo build --locked --release -p mech-gpu --features gps-imu --bin draft16-gps-imu
MECH_REQUIRE_GPU=1 target/release/draft16-gps-imu --backend all --samples 11 > graph.csv
python3 scripts/summarize-gps-imu.py graph.csv
```

For a single instrumented build, compile with `--features gps-imu-profile`
and run `draft16-gps-imu --profile --backend resident --mode on --samples 31 --check`.
The paired reporter expects the combined file generated by `collect`.
