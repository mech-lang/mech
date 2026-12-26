# Measuring two Draft 16 optimizations

Run on 26 December 2026 with commit `2606b87d88`, based on `2c084ec712`. The machine was an Apple M3 running macOS 27.2.1 on arm64 with Rust 1.96.0-nightly (ec818fda3). The **reference evaluator** used the **resident CPU kernel**. The measurements predate graph lowering. Separate conformance tests exercise the interpreter, resident, Cranelift JIT and hardware GPU. The [raw CSV](draft16-apple-m3.csv) includes every batch, work counters and startup measurements.

## Which work changed?

**The finite callback contract supports an eight-slot admission decision.** The [sensor handler](../../../examples/draft16/sensors.mec) makes eight calls through a replaceable slot. The client checks against the [relay](../../../examples/draft16/relay.mec) interface after encoding and decoding. Both variants install the same logger, use the same provider, and deliver the eight one-byte strings in order. Only the advertised slot changes. With `limited` a fixed-capacity host can prove eight actions suffice before entering the handler. With `writer` the count is unknown. The replacement test installs `twice` in that slot and observes sixteen actions. The bounded slot rejects that replacement.

| Per warmed turn | Limited off | Limited on | Open off | Open on |
| --- | ---: | ---: | ---: | ---: |
| Proved upper bound | 8 | 8 | unknown | unknown |
| Planned action slots | 0 | 8 | 0 | 0 |
| Queue capacity growths | 2 | 0 | 2 | 2 |
| Intents moved at commit | 8 | 0 | 8 | 8 |
| Allocation requests | 754 | 752 | 754 | 754 |
| Requested bytes | 157,107 | 150,771 | 157,107 | 157,107 |
| Staged / delivered actions | 8 / 8 | 8 / 8 | 8 / 8 | 8 / 8 |

The first bounded turn grows the queue once. Thereafter the turn can borrow a drained outbox allocation and return it at commit or abort. The current policy skips planning for an unknown or zero count, more than 1,024 slots, insufficient action budget, a pending outbox or a failed reservation. Ordinary checks remain in place. A second test runs out of bytes or actions after seven sends and confirms the retained state and outbox are unchanged. The small time difference also appears in the open control. The result worth relying on is the static ceiling and the **6,336 fewer requested bytes** in this implementation. General-purpose queues could also reuse empty buffers.

**Matching rows save repeated planning.** Add two live rows of 1,080 elements. A single arithmetic plan is sufficient for matching normalized kinds and fixed shape. The optimizer verifies the inputs and still executes all lanes and checks the results. Different scales require conversion before addition and take the original path.

| Case | Plans off → on | Executed lanes | Allocation requests off / on | Requested bytes off / on |
| --- | ---: | ---: | ---: | ---: |
| Plain f64 | 1,080 → 1 | 1,080 | 60 / 60 | 6,467,923 / 6,467,923 |
| Meters + meters | 1,080 → 1 | 1,080 | 60 / 60 | 6,467,923 / 6,467,923 |
| Meters + feet | 1,080 → 1,080 | 1,080 | 3,213 / 3,213 | 6,518,371 / 6,518,371 |

The [full-width conformance test](../../../hosts/gpu/tests/draft16_conformance.rs) runs the matching and mixed rows together, updates the left input and repeats. Across interpreter, resident, native and Apple M3 Metal, each lane matched the independent expected bits in both modes. For each tick the three kernel backends executed 2,160 lanes and prepared 2,160 plans with optimization disabled or 1,081 when enabled. The interpreter used the host arithmetic path.

The two homogeneous variants have equal gross allocation counts and sizes. Both modes share immutable dimension maps. This comparison does not establish identical generated machine code or peak memory. Cloning the checked host values and retained state is still expensive. The [plan](../draft16-implementation-plan.md) calls for measuring a dense representation and using pinned readers as a counterexample to unsafe storage reuse.

## Timing

For **fixed-kernel** the resident primitive stays optimized in both arms. This isolates the work before dispatch. For **full** the ordinary Mech optimization switch also changes the primitive's implementation. Both comparisons use the same release executable. Numbers are medians with the 25th and 75th percentiles of the per-turn times. Paired change is the median of (on − off) / off for the matched batches. A negative change means less time. Faster pairs count how often the on sample took less time.

| Comparison | Case | Off µs [IQR] | On µs [IQR] | Median paired change | Faster pairs |
| --- | --- | ---: | ---: | ---: | ---: |
| fixed-kernel | Limited | 27.65 [27.48, 27.76] | 27.37 [27.28, 27.69] | -0.7% | 23/27 |
| fixed-kernel | Open | 27.60 [27.52, 27.68] | 27.55 [27.41, 27.59] | -0.3% | 23/27 |
| fixed-kernel | Plain | 1121.74 [1114.96, 1128.17] | 901.71 [896.68, 908.45] | -19.6% | 27/27 |
| fixed-kernel | Meters | 1142.60 [1137.81, 1147.85] | 917.12 [913.78, 922.57] | -19.7% | 27/27 |
| fixed-kernel | Mixed | 3980.54 [3957.22, 4129.18] | 3981.28 [3955.25, 4125.69] | -0.0% | 14/27 |
| full | Limited | 27.79 [27.75, 27.91] | 27.63 [27.56, 27.67] | -0.7% | 26/27 |
| full | Open | 27.82 [27.70, 27.90] | 27.78 [27.56, 27.84] | -0.2% | 23/27 |
| full | Plain | 1144.21 [1140.15, 1145.83] | 910.79 [907.15, 914.61] | -20.3% | 27/27 |
| full | Meters | 1165.31 [1161.31, 1167.69] | 930.53 [924.61, 932.68] | -20.2% | 27/27 |
| full | Mixed | 4158.96 [4048.06, 4235.97] | 4152.14 [4036.14, 4224.65] | -0.2% | 19/27 |

For the matching meter rows, the median paired reduction was **19.7% with the kernel held fixed**. All 27 paired batches improved. Plain numbers benefited similarly. Mixed-unit results were essentially unchanged. These comparisons measure planning over known homogeneous kinds in the same revision. They do not estimate a speedup over a prior compiler or a different device.

Separate client startup measurements follow, in microseconds. Each cell is the median of three observations in the fixed-kernel runs. Compilation includes checking and linking the client and excludes setup of the relay. Initialization always runs off first, so these single-shot measurements are descriptive only.

| Case | Compile and link off / on | Activate off / on |
| --- | ---: | ---: |
| Limited | 51 / 34 | 5 / 3 |
| Open | 29 / 26 | 2 / 2 |
| Plain | 3,323 / 3,259 | 2,865 / 2,844 |
| Meters | 3,124 / 3,100 | 2,831 / 2,808 |
| Mixed | 3,119 / 3,121 | 2,844 / 2,839 |

## Reproduce

Run these commands from the repository root. Keep compilation and other heavy jobs out of the measurement window.

```sh
cargo build --locked --release -p mech-engine --features compiler,serde,resident-artifact --example draft16_measure
python3 scripts/benchmark-draft16.py /tmp/draft16.csv
python3 scripts/benchmark-draft16.py --read docs/design/measurements/draft16-apple-m3.csv
```

The [runner](../../../scripts/benchmark-draft16.py) starts three processes per comparison. Each [probe](../../../src/engine/examples/draft16_measure.rs) warms both modes for three turns, then alternates which mode goes first for nine pairs of batches. A callback batch contains 200 turns including dispatch to an in-memory sink. A numeric batch contains three turns. Each turn includes state management. Results are checked against an independent numeric expression after every batch. The probe checks action order, count and bytes on every turn. An extra untimed turn counts gross requests to the Rust system allocator, including the full new size on reallocations. It excludes compiler and activation work. Process samples are correlated and were gathered on one machine without CPU isolation. Use the counters for regression tests and repeat timing on deployment hardware.

## Indexed filter regression check

The [filter regression](../../../src/engine/tests/draft16_numbers.rs) measures
the reference evaluator with a 2,048-element unrelated retained row. It
indexes the input twice per selected element. A half-budget turn aborts after
32, 64 or 128 visits, respectively, with the previous empty output intact.
The retry gets a full budget and returns every input in order.

Measured on Apple M3 in the unoptimized Rust test profile with debug symbols
disabled. The switch below controls Mech's reference passes. Allocation
requests include temporary data. Snapshot bytes count logical numeric payload
copies. Neither column measures peak memory.

| Passes | Width | Charged steps | Allocation requests | Requested bytes | Snapshot bytes copied |
| --- | ---: | ---: | ---: | ---: | ---: |
| Off | 64 | 65 | 695 | 1,065,956 | 16,896 |
| Off | 128 | 129 | 1,336 | 1,237,924 | 17,408 |
| Off | 256 | 257 | 2,617 | 1,581,860 | 18,432 |
| On | 64 | 65 | 687 | 72,356 | 0 |
| On | 128 | 129 | 1,327 | 133,732 | 0 |
| On | 256 | 257 | 2,607 | 256,484 | 0 |

With either setting, doubling the width approximately doubles the increase
in allocation volume above the fixed cost. The step charge is one per visit
plus one statement. This test guards against reintroducing a copy of the
whole environment on each iteration. It makes no latency claim.

```sh
CARGO_PROFILE_TEST_DEBUG=0 cargo test --locked -p mech-engine \
  --features full_compiler,serde,resident-artifact,mech-core/full \
  --test draft16_numbers indexed_filter_scaling_and_step_budget_rollback -- --nocapture
```
