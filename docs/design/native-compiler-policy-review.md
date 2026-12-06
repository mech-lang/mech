# Compact compiler policy review stack

The stack starts at PR #1002 head `479ec572434ccdd4722d4fbd241723f7aad79c96`, tree `1cd6979028d50d6218808643631a96535bef8ef6`. The integration pin is `b195551e263a777df5dc8d37855427d0b9000d54`. [Ownership PR](https://github.com/mech-lang/mech/pull/1002)

| Review | Parent | Head | Increment | M1 checks |
| --- | --- | --- | --- | --- |
| [#1003](https://github.com/mech-lang/mech/pull/1003) | `479ec572434ccdd4722d4fbd241723f7aad79c96` | `8010a6ab98baccb8f9e73b499bb997c17b82fc38` | Resolve eight legacy keys at their consumers and preserve the composition test selector | 19 focused tests and two feature checks, then two tests after the placement correction |
| [#1004](https://github.com/mech-lang/mech/pull/1004) | `8010a6ab98baccb8f9e73b499bb997c17b82fc38` | `55868e88f37483fe725d5baef7915495dab2b410` | Expose typed requests and v3 identity | 15 focused tests, the external caller and two feature checks, then two tests after the placement correction |
| [#1005](https://github.com/mech-lang/mech/pull/1005) | `55868e88f37483fe725d5baef7915495dab2b410` | Build `5075cc761efdcf0c0217fa4d4abed1c9d7db5e58`. The PR records the review head. | Qualify typed and legacy behavior and record evidence | 26 focused tests and two feature checks at the corrected pin. The external caller, full encoder and fixed behavior passed at the original pin. |

The corrected compiler-and-test commit is `C_build` `5075cc761efdcf0c0217fa4d4abed1c9d7db5e58`, tree `224c70b7b10d5bef55884c2d6020a0ae6b6c6f11`. The review commit above it changes only this handoff. The validation PR records the review head and its tree. [Compiler inputs](native-compiler-inputs.md) · [Architecture](native-compiler-architecture.md)

The cleanup-schedule test moved out of the Linux composition selector in the original migration. The correction restores that test at its existing path, exercising the typed accessor. Only the two test sections changed from the first review head. The original behavior and encoder results remain tied to `0549af2d3330b861face0e520518221554ebd72e`. [Original M1 validation](https://github.com/mech-lang/benchmarks/blob/090873794b7f18c409b7ca51aa6719f1006b1cb9/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/0549af2d3330b861face0e520518221554ebd72e/compiler-policy-m1/validation.md)

Both original and bytecode-decoded scalar and numeric programs matched the equivalent legacy configurations. The unchanged nullary fixture compiles through the compact root. Its read-only checked child returns a scalar, so the phase matrix uses a view-and-sum fold with an admitted result frame and a concrete buffer operation.

The full encoder matched its legacy object and descriptor at worker counts 0, 1, 2 and 4 with all eight migrated keys absent from the typed configuration. The corrected rebuild matched the pinned object, descriptor and bytecode and passed all 26 runtime-support tests.

The corrected ordinary compiler matches the sealed timed executable byte for byte. The four M1 compiler-cost pairs had median changes of +11.105 ms (+0.515%) elapsed and +288 KiB (+0.075%) peak RSS. Both metrics stayed below the engineering review threshold.

Corrected benchmark evidence is at `d16063be327615ea5d93c2fc2d3602f789e6aed8` under `experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/5075cc761efdcf0c0217fa4d4abed1c9d7db5e58/compiler-policy-m1`. The original evidence includes the historical timing helper source alongside its invocation. [Corrected M1 validation](https://github.com/mech-lang/benchmarks/blob/d16063be327615ea5d93c2fc2d3602f789e6aed8/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/5075cc761efdcf0c0217fa4d4abed1c9d7db5e58/compiler-policy-m1/validation.md)

The compact entry remains experimental. Additional policy migration, automatic tuning and a caller-facing closed library are separate milestones. [Closed-library contract](native-closed-library.md)
