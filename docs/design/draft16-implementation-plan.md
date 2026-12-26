# Draft 16 implementation and verification plan

The first demonstration asks whether a host can plan a turn with eight action slots while allowing separately compiled callbacks to change. The second asks how much work the checker can remove from 1,080 additions of same-unit readings. The [GPS/IMU replay](measurements/gps-imu.md) tests six passes independently across four numeric backends. Keep performance measurements and language conformance separate. A type error must have the same outcome with every optimization disabled.

The parent is `codex/clbg-native-unification` at `2c084ec712`. [Run the examples and conformance suites](type-system-draft16.md) or [inspect the measured results and raw samples](measurements/draft16.md).

## What the new guarantee buys

The client compiles against the serialized relay interface. The eight calls to the same replaceable slot are independent of which body the host will install next. An eight-slot host can ask whether `module.handler_writes("tick")` is at most `Bound::Finite(8)` before activation.

| Contract for the installed callback | Can install a logger? | Can replace it with a two-send function? | Can prove an eight-action ceiling? |
| --- | --- | --- | --- |
| `no-writes(writer)` | No | No | Yes, the ceiling is zero |
| `writes-at-most(writer, 1)` | Yes | No | Yes, eight calls have a ceiling of eight |
| `writer` | Yes | Yes | No. The same call sites can issue sixteen actions after replacement. |

The new fact is the combination of a positive static ceiling and safe replacement across a compilation boundary. An unrestricted queue could also be implemented with opportunistic buffer reuse. The experiment measures the current planner's reservation policy. The contract alone gives no bound on message lengths, wall time or total memory.

## Demonstrations and decision criteria

| Experiment | Evidence available before execution | Optimization and observable prediction | Negative control |
| --- | --- | --- | --- |
| Eight replaceable callbacks | The decoded slot accepts at most one write per invocation. Eight calls in sequence give an upper bound of eight. | Reserve eight intent slots before entering a callback. Reuse empty queue storage across turns and transfer the queue at commit. On a warmed, drained queue, expect no growth and no element moves at publication. | Change only the slot to an unrestricted writer. Keep the installed implementation, grants and payloads identical. The bound must become unknown and dynamic staging must still work. |
| Same-scale row addition | Both operands have the same element representation, normalized scale and concrete extent. No refinement narrows either operand. | Resolve one arithmetic plan for the row, reuse that plan for matching lanes and still execute all 1,080 additions. Count planner calls, actual kernel lanes, allocations and requested bytes. | Change the right operand from meters to feet. Keep its physical representation. Conversion and rounding must remain visible. Compare a plain f64 row with the meter row as a storage and work control. |
| Filter and bounded history | Prove at most one append per input element for a specific body. Prove a maximum delay of two committed updates on one producer clock. | Allocate output capacity once. Retain two prior committed GPS rows. For 1,080 u16 elements bound current plus history payload by 6,480 bytes. Report snapshots, metadata, scratch, queue and readers separately. | Replace the body with an opaque fresh width, change a mask without changing its width, hold a reader over an abort and interleave IMU-only turns. No stale size proof or speculative history may survive. |
| Checked integer access | The index and the matched width have the same versions on every path. A nonzero divisor and successful remainder prove the resulting range. | Eliminate redundant bounds checks for a verified index or heading. Count checks at specialization, activation and per invocation separately. | Replace width 10 with 5, retain index 8, skip a guarded call and exercise signed MIN divided by −1. Retain all necessary failure checks. |

Only the first case requires the new public guarantee. A replaceable slot remains open even if the implementation installed during a benchmark is known. The second case measures work avoided using existing facts made explicit by Draft 16. The final two cases are follow-up experiments. Their predicted savings are hypotheses.

## Implementation sequence

1. **Establish the baseline.** Record the parent optimization commit, build profile, features, compiler, machine, device and data. Run the base corpus unchanged. Triage separately any failures that reproduce on the parent. Use one build for each paired comparison and switch optimization inside the program.
2. **Admit source once.** Resolve imports and nominal origins in defining scopes. Keep typed operations, transfer modes, input and result witnesses, scales, paths, recovery requirements and bounds in the checked interface. Round-trip the interface and link against the implementation before execution. Compare source and decoded diagnostics. Reject absent safety evidence. Preserve the document planner for artifact-owned state, external drivers, catalog operations and existing bytecode.
3. **Collect facts before optimizing.** Record every handler's bound as well as the activation bound. Add sequences, take the maximum over complete branch paths, count tests and guards, and use checked multiplication for trips. Treat unproved recursion as unknown. Associate numeric plans with the resolved operands, scale, operation and destination. Validate versions and guards before reuse. Independently record the reason an optimization was declined.
4. **Lower through the existing executors.** Keep ordered calls, checks and turn ownership in the common engine. Send eligible primitive lanes to the resident, native or GPU kernel after resolution. Preserve both input conversion and final store. Keep exact operations and unsupported lanes on the checked host path. Never retry after a backend has begun executing and failed.
5. **Optimize queue staging.** Use finite counts only for optional storage planning. Preflight capacity without changing failure timing. Keep a checked dynamic path for unknown or large counts, unavailable storage and a nonempty outbox. Never infer payload bytes or authorization from the count. Roll back unpublished intents and reauthorize during dispatch. Require confirmation for an uncertain send.
6. **Optimize homogeneous rows.** Require equal normalized kinds, compatible shapes and identical rounding boundaries. Check live shapes before kernels, keep refinements and mixed scales on the general path, and verify finite output in lane order. Count plans and physical execution separately. Only consider unboxed retained storage after proving snapshot and reader lifetimes.
7. **Complete artifact coverage.** Define versioned representation for any typed operations still missing from the existing artifact, validate them on decode and compare source, bytecode and AOT execution. Preserve state migration and provider contracts. Require an explicit refusal for unsupported targets. Gate expanded default routing on the full parity suite.
8. **Extend retained analysis.** Track shape, contents, selection and guard versions independently. Add producer-clock history and filter-capacity proofs. Preserve prior committed owners through cancellation and check provider recovery across revocation. Keep the sequential schedule until alternative CPU and GPU schedules preserve observations and ordering.

## Delivery and remaining work

| Stage | Present on this branch | Exit criteria for the remaining work |
| --- | --- | --- |
| 1–2. Source and interfaces | One canonical retained parser and execution compiler handle the source loaders. Clients can check against decoded exports. | Extend the common compiler to all mixtures of artifact and checked module operations. Test hybrid modules and both selector namespaces, cycle rejection, role errors and spans under reordered imports. Keep compatibility fixtures for existing document programs. |
| 3–4. Facts and executors | The engine verifies callback bounds before execution. It shares resolved arithmetic with the resident, native JIT and wgpu executors. Exact arithmetic, effects and control flow stay on the host. | Attach check IDs to typed operations and report where each proof came from. Verify call substitutions, sizes, fresh results, evaluation order and conversions through every executable representation. Show which lanes fall back and why. Compare generated numeric code for the two homogeneous rows. |
| 5–6. Measured optimizations | Bounded staging, shared dimensions and one-plan homogeneous rows have paired probes and controls. The benchmark checks every delivered string and every result bit. | Compare a general queue-reuse implementation with static reservation on cold turns and changing counts. Measure real provider latency separately. Move from boxed host values to one dense payload plus static kind information where possible. Verify no extra per-lane tags, scale conversions or temporary rational values in the matching-unit kernel. |
| 7. Portability and recovery | Serialized public interfaces are checked at link. The engine can keep decisions, participant cleanup and undelivered intents in memory. | Add versioned artifact sections for typed plans, case witnesses and callback contracts. Reject malformed and stale artifacts at load. Exercise native builds with the same fixtures. Require a recoverable host journal before claiming crash-safe decisions or retry across restarts. |
| 8. Retained planning | Guarded comprehensions reserve one element per visit. Numeric histories can share committed snapshots and preserve pinned readers through abort. The runtime checks handler ownership at commit. | Infer multi-clock history requirements and extend these proofs to checked indexing and scheduling. Verify cancellation and first-failure order before allowing arena reclamation, buffer reuse or parallel schedules. |

### GPS/IMU experiment

The [benchmark and data](measurements/gps-imu.md) cover the event trace, pinned
readers, failed and retried turns, provider grants, per-pass controls and the
sequential schedule on four numeric backends. The following acceptance criteria
also include follow-up work on opaque filters, journaling and alternate schedules.

Use one GPS producer and an independent IMU producer. Replay a trace containing startup, IMU-only, GPS-only, simultaneous updates and a failed GPS turn followed by a retry. Skip new-GPS work on IMU-only turns. Test empty, full and alternating masks, including two masks of the same input width with different outputs. Supply a retained reader across one abort.

1. Start with the checked sequential implementation. Record committed row widths, checks, source versions, action IDs, failures and hashes of the raw values after each event.
2. Enable only the one-append-per-visit capacity proof. Compare allocations and copies while enforcing every checked append. Withhold the proof from an otherwise identical opaque filter and verify the conservative path.
3. Enable history only, then combine it with capacity. Verify that the history advances exactly once per committed GPS update. Compute the separate payload, rollback, scratch, queue and pinning totals. Leave the total unknown when any component is unknown.
4. Add a replaceable status callback and fail after staging. Compare zero, one and unknown limits. Revoke a grant on each side of acceptance. Require one committed owner and no duplicate delivery, including a lost acknowledgment.
5. Test alternative CPU and GPU schedules only after proving isolation. Compare first failure, arithmetic bits, ordered actions and state against the sequential trace. Include transfer and synchronization costs. Retain the sequential path when evidence is missing.

## Verification gates

| Gate | Required observations |
| --- | --- |
| Grammar and interface (§§11.2–11.3) | Round-trip aliases, kinds, selectors and roles. Test both delimiters, opaque construction, competing names and absent schemas. Recompile each client against the interface alone. |
| Numeric (§§11.4–11.5, 11.7, 11.9) | Compare raw bits including subnormals and signed zero, exact reduced ratios, promotion failures and mixed-scale direct versus indirect stores. Test invalid host inputs, skipped checks and first failing lane. |
| Effects and ownership (§§11.6, 11.8–11.9) | Cover all nine callback admissions, forwarding, replacement, read-only providers, silent callbacks without grants, max_uses, rollback, consumed owners, repeated sends and recovery. Count issued prefixes, accepted turns and deliveries independently. |
| Backend parity | Run the same source and decoded-interface matrix on interpreter, resident, native and hardware GPU, with optimization disabled and enabled. Assert actual dispatch counters and adapter identity. Treat missing required hardware as a failed qualification. |
| Compatibility | Re-run CLI, retained documents, resolver, bytecode, interactive migration, N-body, EKF and particle fixtures. Preserve authorized provider paths. Track any remaining unsupported programs and compare every failure with the parent. |
| Performance | Verify each result and action sequence before comparing costs. Report compile, activation and warmed turn measurements separately. Require a deterministic reduction in the targeted work counter. Claim a latency improvement only if repeated paired samples support it. |

### Test ownership and current results

The following runs cover specific fixtures. The complete proposed conformance matrix remains a release gate. Build commands and feature choices are in the [run notes](type-system-draft16.md).

| Suite | Evidence in this revision |
| --- | --- |
| [Syntax](../../src/syntax/tests/canonical_draft16.rs) and [core](../../src/core/src/type_system) | 567 syntax unit tests, 47 focused syntax integration tests and 477 core tests passed. Includes canonical dimensions across the wire, interval arithmetic, version invalidation, authorization, turn rollback and queue reuse. |
| [Contracts](../../src/engine/tests/draft16_contracts.rs), [numbers](../../src/engine/tests/draft16_numbers.rs), [tables](../../src/engine/tests/draft16_tables.rs) and [turns](../../src/engine/tests/draft16_turns.rs) | 51 tests passed in both debug and release profiles. The [shared pure-source harness](../../src/engine/tests/draft16_support/mod.rs) compares visible bindings, aggregate fields and signed numeric results between interpreter and resident runs under both optimization policies. Check negative cases once at the common compiler boundary. |
| [Runtime](../../src/runtime/src/runtime/program/draft16) and [CLI](../../tests/draft16_run.rs) | 876 runtime tests passed with one manual profiler ignored. The CLI suite passed 128 library, three Platform run and 30 host tests. The standard CLI build passed `cargo check`. |
| [Backend matrix](../../hosts/gpu/tests/draft16_conformance.rs) | 66 backend library tests and three cross-backend tests passed with hardware required on Apple M3 Metal. The four executors matched the raw results for both 1,080-element rows over two ticks and both optimization settings. Tests also covered decoded interfaces, invalid replacement, overflow after staging and ordered delivery. |
| [GPS/IMU](measurements/gps-imu.md) | Each run timed 3,888 attempted turns. Four backends ran nine configurations over nine paired replays of 12 events. The host checked each attempt against an independent reference, including the aborted turn and retry. |

Broader repository checks still have failures. Three engine library tests also fail on parent `2c084ec712`. They cover nested map shape validation, the inventory of resident contracts and a native validation cache assertion. The standard distribution graph rejects `u64` in `mech-core` and `mech-set` on both branches. The unsafe-boundary audit stops on the existing code generator in `hosts/gpu/build.rs`, which is unchanged from the parent. The type-system architecture and semantic type authority checks passed. Keep these results visible when assessing readiness.

## Measurement protocol

- Use a release build and identical typed source in each off/on pair. Select the same executor, inputs, number of calls, grants and byte budget. Disable constant reuse and the new specialization when measuring the control. Use a fixed optimized resident kernel for the primary comparison, then repeat with the ordinary switch that also changes kernel policy. Keep live operands in the kernel. Measure a widened slot and a mixed-scale row separately.
- Warm each variant, alternate which variant runs first, retain every sample and report median time per turn with a spread. Separate cold compilation and activation from warm turns. Include in-memory dispatch in the callback timing and measure real provider dispatch separately in future host trials. Use a deterministic in-memory sink to avoid terminal speed dominating the result.
- Count allocation requests and requested bytes during a separate untimed pass. Include reallocation requests. These totals do not measure peak resident memory. Count queue growth, intent moves, staged actions, delivered payload bytes, plan calls and executed lanes. Report backend transfers separately from logical payload.
- Compare every optimized result to its own control. A slower or neutral run with fewer allocations is evidence about allocations only. Treat changed output, checks, authority, action order or committed state as correctness failures regardless of timing.
- Archive commands and raw samples with the branch. Repeat on an idle machine before drawing release conclusions. Keep optional optimizations independently reversible. Do not turn uncertain cost estimates into source rejections.

## Release decision

Treat an admission difference, changed bit pattern, reordered failure, leaked owner or unauthorized action as a blocking correctness defect. For each optimization require both a positive witness and a counterexample that keeps the conservative path. Report time together with actual work. Require reduced work on a deterministic counter before keeping a pass. Repeat timings on an idle target and a second machine before treating them as a general speedup. Retain paired source, flags, device, samples and test results with the change. Track compatibility failures reproduced on the parent separately from new failures.
