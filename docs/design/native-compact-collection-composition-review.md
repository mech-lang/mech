# Checked collection composition

The checked compact compiler uses the ordinary Cranelift collection emitter and the existing typed invocation interface. A composition may have multiple generators in one builder, sequential builders, or nested and sibling builders. The supported sources are public unsigned rows and the existing selected U64 ranges. Each source is bounded by a public row length, a public U64 argument, or a literal. One finished entry-level builder supplies the owned result.

## Source and selected proofs

The source certificate combines the existing cursor and extent proofs with the natural regions of the certified latch edges. Each builder has a generator chain, its own yield kind, and one begin, push, and finish. Removing the certified backedges leaves a DAG. Loop containment determines how often a builder can activate. Collection parentage records the source expression structure.

The compiler traces row uses through exact aggregate lanes to a public loan or an identified finish. A child descriptor must stay in the enclosing visit, and its uses must follow that visit's finish. The compiler checks both descriptor scope and owner-lane liveness. Existing ownership analysis and ordinary retirement release temporary backing. The runtime transfers only the published row and its retained byte-capacity charge.

Selected code retains a matching header and latch for each loop in a single physical function, with the same containment as the source. Prefix-copy provenance identifies the builder and its exact element width. Helpers retain the existing checked signatures and must supply the literal stride, alignment, and consume arguments appropriate to that builder. The resource calculation counts physical call sites, code per physical function, and stack along the maximum call path.

## v6 work contract

The contract uses format and policy 6 and the magic `MCCTRT06`. The 176-byte prefix contains the loop and builder counts, exported builder index, static selected work `F`, and metadata allowance `P`. The 64-byte loop records are ordered with parents before children. The 32-byte builder records are ordered by canonical collection ID. The existing 56-byte port records and module ABI still apply.

A loop contributes its per-activation visits multiplied by its parent's total visits. With `R` equal to one plus the sum of these totals, the work bound adds `(R - 1) * F` and `2 * R * C` to fixed work. `C` sums each active builder's selected prefix-copy sites times its per-activation maximum byte length. The evaluator checks each chain for zero before multiplying. It evaluates arguments by index using constant auxiliary space. Binding independently validates fixed work and the metadata allowance `P = 512 * (1 + 3*K + B + 2*D + A)`. Here `D` sums generator depths and `A` sums the depths of the enclosing loops at builder activation. Fixed work is the existing wrapper charge plus `P + F`.

An invalid range contributes zero visits to the bound. Its native preparation still reports the original failure when execution reaches that guard. Work is prepaid once. Failure releases private backing and preserves the caller's previous result.

## Witnesses

| Witness | Loops | Builders | Parent relationships and publication |
| --- | ---: | ---: | --- |
| flat2 | 2 | 1 | Two generators in one U8 builder |
| flat3 | 3 | 1 | Three generators in one U32 builder |
| sequential3 | 3 | 3 | Three root U16 builders, with the last exported |
| nested2 | 2 | 2 | One U16 child inside the exported U64 builder |
| nested3 | 3 | 3 | Three U64 builders in an activation chain, with the outermost exported |
| filtered_children | 2 | 2 | One filtered U64 child inside the exported U64 builder |
| sibling_children | 3 | 3 | Two U64 child builders under the exported U64 builder |
| mixed_ranges | 3 | 1 | Two selected ranges and a row generator in one U16 builder |

## Encoder scope

The maintained encoder has 107 collection occurrences beneath six Tail parents. Those occurrences still require enclosing Tail progress and work composition. Dependent bounds, indexed mutation, and shape-preserving or block collection strategies remain outside this increment.

## M1 validation

The measured compiler is `f3ab0ccbb402597633208416d750ac2639397c92` at tree `daed4ff81dfe61a134273ea30020b1f560cfa051`. The focused release selections passed 98 tests on Apple M1. The runtime-only feature check and four repository checks passed. A test-only follow-up at `9765629edbba0b0e8b6c434d66c70c7459e9c004` corrected the malformed-endpoint fixture and reran the affected invocation and proof cases. [Pinned M1 validation](https://github.com/mech-lang/benchmarks/blob/657b05a98f63905cc29380df0f813ff7d17c0b5c/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/f3ab0ccbb402597633208416d750ac2639397c92/compact-collection-composition/validation.md)

Each linked form completed all eight v6 programs, 32 normal calls and five native failure and recovery cases. The source and decoded objects and contracts match. Earlier child backing was released in time for a later activation to reach its growth failure. Each checked failure retained the prior result and prepaid work. [Artifact, work and ownership receipts](https://github.com/mech-lang/benchmarks/blob/657b05a98f63905cc29380df0f813ff7d17c0b5c/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/f3ab0ccbb402597633208416d750ac2639397c92/compact-collection-composition/receipts.json)

The compatibility run executed 90 original v1–v5 objects before re-emission. All 258 historical files matched. The five missing-receipt cases refused before linking. [Compatibility and raw results](https://github.com/mech-lang/benchmarks/blob/657b05a98f63905cc29380df0f813ff7d17c0b5c/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/f3ab0ccbb402597633208416d750ac2639397c92/compact-collection-composition/validation.md#compatibility)

The maintained encoder still has 107 collection occurrences beneath Tail loops, with a separate unresolved composition status for those loops. Observed native-plan lowering took 0.160 s from source and 0.161 s from decoded bytecode. Peak RSS was 2.90 GiB for the full destination selection, including both encoder forms and the v3 witnesses. [Canonical inventory](https://github.com/mech-lang/benchmarks/blob/657b05a98f63905cc29380df0f813ff7d17c0b5c/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/f3ab0ccbb402597633208416d750ac2639397c92/compact-collection-composition/encoder-admission-inventory.json)
