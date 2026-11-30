# Compact compiler policy review stack

The stack starts at PR #1002 head `479ec572434ccdd4722d4fbd241723f7aad79c96`, tree `1cd6979028d50d6218808643631a96535bef8ef6`. The integration pin is `b195551e263a777df5dc8d37855427d0b9000d54`. [Ownership PR](https://github.com/mech-lang/mech/pull/1002)

| Review | Parent | Head | Increment | M1 checks |
| --- | --- | --- | --- | --- |
| [#1003](https://github.com/mech-lang/mech/pull/1003) | `479ec572434ccdd4722d4fbd241723f7aad79c96` | `4e31184382576d5e594f351b2c563a7628a75744` | Resolve eight legacy keys at their consumers | 19 focused tests and two feature checks |
| [#1004](https://github.com/mech-lang/mech/pull/1004) | `4e31184382576d5e594f351b2c563a7628a75744` | `65ea22b84ae5196234fa9a03996fc2b3854f3dc2` | Expose typed requests and v3 identity | 15 focused tests, the external caller and two feature checks |
| [Validation PR](https://github.com/mech-lang/mech/pull/1005) | `65ea22b84ae5196234fa9a03996fc2b3854f3dc2` | Build `0549af2d3330b861face0e520518221554ebd72e`. The review head is recorded in the PR. | Qualify typed and legacy behavior and record evidence | 26 focused tests, the external caller, full encoder, fixed behavior and feature checks |

The compiler and tests were validated at `C_build` `0549af2d3330b861face0e520518221554ebd72e`, tree `99b8248ba3d9c8c5fa64f0d7f5613e55a372a6c6`. The review commit above it changes these three design documents. The validation PR records its review head and tree.

- `docs/design/native-compiler-inputs.md`
- `docs/design/native-compiler-architecture.md`
- `docs/design/native-compiler-policy-review.md`

Both original and bytecode-decoded scalar and numeric programs matched the equivalent legacy configurations. The unchanged nullary fixture compiled through the compact root. Its read-only checked child returns a scalar, so the phase matrix uses a view-and-sum fold with an admitted result frame and a concrete buffer operation.

The full encoder matched its legacy object and descriptor at worker counts 0, 1, 2 and 4 with all eight migrated keys absent from the typed configuration. The legacy rebuild matched the pinned object, descriptor and bytecode and passed all 26 runtime-support tests.

The four M1 compiler-cost pairs had median changes of +11.105 ms (+0.515%) elapsed and +288 KiB (+0.075%) peak RSS. Both metrics stayed below the engineering review threshold.

Benchmark evidence is at `090873794b7f18c409b7ca51aa6719f1006b1cb9` under `experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/0549af2d3330b861face0e520518221554ebd72e/compiler-policy-m1`. It includes the original timing helper source alongside the earlier invocation record. [M1 validation](https://github.com/mech-lang/benchmarks/blob/090873794b7f18c409b7ca51aa6719f1006b1cb9/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/0549af2d3330b861face0e520518221554ebd72e/compiler-policy-m1/validation.md)

The compact entry remains experimental. Additional policy migration, automatic tuning and a caller-facing closed library are separate milestones. [Compiler inputs](native-compiler-inputs.md) · [Closed-library contract](native-closed-library.md)
