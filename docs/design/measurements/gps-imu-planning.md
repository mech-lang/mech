# Memory planning for resident turns

The [combined comparison](gps-imu-planning-combined-apple-m3.csv) on an Apple M3
reduced planning time by **32.65%** and full replay time by **21.55%**. All
31 pairs favored the revised planner. The same [GPS/IMU program](../../../examples/draft16/gps-imu.mec)
ran on the resident CPU with packing and the [validation change](gps-imu-turns.md)
enabled in both builds. The experiment measures warm turns. It excludes
compilation, activation and the cost of building the index.

## Independent changes

Each row measures the change from the preceding build in a separate
31-pair experiment. The last row compares the two endpoints directly.
The percentages cannot be added. Links give the individual observations.

| Change | Revisions | Before µs | After µs | Paired replay change | Fewer requests per replay |
|---|---|---:|---:|---:|---:|
| [Select allocation families at activation](gps-imu-planning-selection-apple-m3.csv) | `12a4203f7c` → `89466003bd` | 988.082 | 960.958 | −2.57% | 334 |
| [Borrow the provisional call and reuse unchanged placements](gps-imu-planning-refinement-apple-m3.csv) | `89466003bd` → `ab3c863cca` | 962.751 | 882.085 | −8.22% | 2,768 |
| [Share validated type and schema data](gps-imu-planning-sharing-apple-m3.csv) | `ab3c863cca` → `cbcc09b0ad` | 882.375 | 808.166 | −8.25% | 2,082 |
| [Derive port requirements when binding the operation](gps-imu-planning-contract-apple-m3.csv) | `cbcc09b0ad` → `55c2cc0152` | 808.082 | 776.666 | −3.98% | 768 |
| [Combined](gps-imu-planning-combined-apple-m3.csv) | `12a4203f7c` → `55c2cc0152` | 987.750 | 776.044 | −21.55% | 5,952 |

The [allocation index](../../../src/engine/src/memory_planner/turn.rs)
stores sorted positions for each call. Index construction checks sizes and
reserves metadata against the existing accounts. Finite managed accounts
keep the full selection path. A turn still measures the actual input and
published footprints. Each candidate gets its own allocation list.
Refinement borrows the provisional call. A change in capacity, alignment
or payload block capacity forces fresh placement. The planner recomputes
demand, storage peaks and violations for the candidate. A packed candidate
cannot change the fallback call's implementation.

The [descriptor](../../../src/core/src/type_system/resolved_value.rs)
shares immutable evidence connecting a resolved type and schema. It
validates each new shape independently. In the Rust API, `schema()` and
`resolved_type()` now borrow shared data and are no longer `const fn`.
The [bound call](../../../src/core/src/function/specialization.rs)
retains the operation's requirements for its arity. Contract replacement
recomputes these requirements while retained calls keep their originals.
Storage capabilities, aliases, publication stages, measured work and
resource limits still undergo the ordinary checks. No materialization
permit or provider grant is cached.

## Where the time went

The CPU profile uses exclusive scopes. The planning subtotal sums the
three scopes per replay before computing medians. Independent medians may
differ from their sum. Timing and allocation counting use separate warmed
instances. Each pair runs in two fresh processes. Order alternates by
round. Each replay covers 12 attempted turns with one deliberate abort
and a retry. The driver checks the committed rows, retained reader,
numeric results, effect order and dispatches against the oracle.

| Phase | Before µs | After µs | Paired change | Faster pairs | Allocation requests | Requested bytes |
|---|---:|---:|---:|---:|---:|---:|
| admission | 22.455 | 22.292 | -0.38% | 21/31 | 584 → 584 | 60,492 → 60,492 |
| grants | 51.459 | 51.041 | +0.08% | 14/31 | 608 → 608 | 40,128 → 40,128 |
| validation | 86.666 | 85.583 | -1.49% | 29/31 | 2,075 → 2,081 | 214,226 → 215,474 |
| scheduling | 11.630 | 11.750 | +0.16% | 14/31 | 0 → 0 | 0 → 0 |
| footprint | 49.955 | 48.293 | -3.18% | 31/31 | 1,032 → 1,032 | 174,736 → 174,736 |
| derivation | 245.917 | 179.369 | -27.08% | 31/31 | 5,128 → 3,366 | 637,336 → 480,776 |
| refinement | 259.424 | 146.256 | -43.61% | 31/31 | 7,718 → 3,522 | 1,218,376 → 761,432 |
| Planning subtotal | 555.415 | 374.144 | -32.65% | 31/31 | 13,878 → 7,920 | 2,030,448 → 1,416,944 |
| history | 66.904 | 54.792 | -18.04% | 31/31 | 172 → 172 | 122,752 → 122,752 |
| filter | 34.293 | 31.253 | -11.68% | 31/31 | 99 → 99 | 37,026 → 37,026 |
| execution | 110.826 | 98.945 | -10.83% | 31/31 | 564 → 564 | 272,694 → 272,694 |
| staging | 20.794 | 20.664 | -0.76% | 24/31 | 282 → 282 | 18,473 → 18,473 |
| publication | 11.794 | 11.791 | -0.37% | 19/31 | 0 → 0 | 0 → 0 |
| delivery | 3.164 | 3.124 | -2.62% | 22/31 | 27 → 27 | 1,107 → 1,107 |
| other | 11.206 | 10.833 | -3.76% | 28/31 | 48 → 48 | 3,780 → 3,780 |
| replay | 987.750 | 776.044 | -21.55% | 31/31 | 18,337 → 12,385 | 2,801,126 → 2,188,870 |

Planning removed 5,958 requests. Sharing descriptors added six requests
and 1,248 bytes to validation, including one extra request per IMU-only
turn. The footprint scan did the same amount of allocation work. Changes
in other phase timings include the effects of releasing plans outside the
planner's scope. Requested bytes include reallocation traffic and do not
measure peak live memory.

| Event | Planning requests before → after | Planning bytes before → after |
|---|---:|---:|
| IMU only | 0 → 0 | 0 → 0 |
| Empty GPS row | 1,453 → 828 | 211,698 → 147,650 |
| 1,080 rejected | 1,453 → 828 | 211,698 → 147,650 |
| 1,080 accepted | 1,453 → 828 | 211,698 → 147,650 |
| Both sensors, full row | 1,453 → 828 | 211,698 → 147,650 |
| Both sensors, abort | 801 → 468 | 125,166 → 88,094 |

These counts were identical in all 31 rounds. Most remaining planning
work still depends on the number of graph operations. A separate trial
allowed reuse when a dynamic output exactly matched the provisional
witness. It removed no allocation requests on this workload and was
discarded.

## Release build across four executors

The [release run](gps-imu-planner-graph-apple-m3.csv) used `97c62530d3`
without profiling. The driver rotated eleven configurations over eleven
rounds per executor. The oracle agreed on 5,808 attempts, including 5,324
commits and 484 deliberate aborts. Each replay staged ten actions and
delivered nine. The failed attempt contributed one staged action and
no delivery.

The resident graph handles admission, filtering, history and transactions
in all four configurations. The executor controls eligible floating-point
kernels. Native used Cranelift JIT and the GPU used Apple M3 Metal. These
runs leave standalone AOT execution unmeasured.

All modes include the revised memory planner and host validation. Only the
paired profiles above isolate planner changes. `off` disables all seven
passes and optimized numeric kernels. `baseline` turns on the optimized
kernels. `prior` also enables the six earlier passes. `on` adds packing.
The last two configurations share the same 35-node, 10-constant,
20,787-byte graph. The table shows medians per 12-event replay and
the median paired ratio for adding packing.

| Executor | Off ms | Baseline ms | Prior ms | On ms | Prior / on |
|---|---:|---:|---:|---:|---:|
| Interpreter | 72.809 | 72.806 | 51.665 | 0.879 | 58.77× |
| Resident CPU | 72.755 | 72.735 | 51.599 | 0.746 | 69.16× |
| Native JIT | 72.481 | 72.570 | 51.553 | 0.746 | 69.20× |
| Metal | 439.767 | 293.888 | 143.528 | 93.631 | 1.53× |

Packing improved 44 of 44 comparisons. On the resident CPU the
optimized replay made 12,385 allocation requests for 2,188,870 bytes,
matching the profiled run. The unoptimized replay made 1,162,340 requests
for 390,171,004 bytes.

### Individual passes

These are the median paired changes in replay time relative to `baseline`
with a single pass enabled. Negative values mean less time. The
[summary script](../../../scripts/summarize-gps-imu.py) reports the middle
50%, paired wins, allocator counters and load timings.

| Pass | Interpreter | Resident CPU | Native JIT | Metal |
|---|---:|---:|---:|---:|
| Initializer folding | −0.26% | −0.09% | +0.06% | −0.29% |
| Unit tagging | −28.12% | −28.25% | −28.25% | −6.05% |
| Capacity reservation | −0.39% | −0.32% | −0.31% | −0.46% |
| History sharing | −0.64% | −0.15% | +0.09% | −0.51% |
| Effect staging | −0.14% | +0.05% | +0.07% | −0.03% |
| Lane batching | −0.29% | +0.01% | +0.01% | −45.33% |
| Packed comprehension | −98.41% | −98.59% | −98.58% | −24.45% |

Packing gave the largest CPU benefit. Lane batching reduced GPU work.
Capacity reservation alone removed 130,206,356 requested bytes on the
resident CPU while the general builder was in use. Staging saved 11
requests. The small changes in warm time for initializer folding give
little information about its effects at load time.

## Reproduction

The tests ran on macOS 27.2.1 arm64 with Rust 1.96.0-nightly
(`ec818fda3`). From the repository root on an idle machine, build the
five instrumented versions and collect the comparisons separately.

```sh
set -eu
probe_dir=$(mktemp -d)
for revision in 12a4203f7c 89466003bd ab3c863cca cbcc09b0ad 55c2cc0152; do
  git worktree add --detach "$probe_dir/src" "$revision"
  (cd "$probe_dir/src" && cargo build --locked --release -p mech-gpu \
      --features gps-imu-profile --bin draft16-gps-imu --target-dir "$probe_dir/build")
  cp "$probe_dir/build/release/draft16-gps-imu" "$probe_dir/$revision"
  git worktree remove "$probe_dir/src"
done

measure_planner_pair() {
  python3 scripts/profile-gps-imu.py collect "$probe_dir/$1" "$probe_dir/$2" \
    --samples 31 > "$3.csv"
  python3 scripts/profile-gps-imu.py report "$3.csv"
}
measure_planner_pair 12a4203f7c 89466003bd selection
measure_planner_pair 89466003bd ab3c863cca refinement
measure_planner_pair ab3c863cca cbcc09b0ad sharing
measure_planner_pair cbcc09b0ad 55c2cc0152 contract
measure_planner_pair 12a4203f7c 55c2cc0152 combined
```

Use the ordinary release build at `97c62530d3` for the four executors.
The command requires a working GPU.

```sh
cargo build --locked --release -p mech-gpu --features gps-imu --bin draft16-gps-imu
MECH_REQUIRE_GPU=1 target/release/draft16-gps-imu --backend all --samples 11 > graph.csv
python3 scripts/summarize-gps-imu.py graph.csv
```
