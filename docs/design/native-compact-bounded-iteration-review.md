# Checked compact invocation for bounded byte loops

The checked compact entry can compile a single clipped-progress Tail that builds a byte row. It uses the same linked module, typed arguments, work meter, managed-memory account and output-transfer API as the finite scalar and byte programs. A caller can inspect `requirements` for the actual input before granting work or generated-stack space.

## Admitted source

The new public signature takes one borrowed U8 row and returns an owned or canonical-empty U8 row. The loop starts its cursor at zero, carries the length of the public input as its invariant end, and selects the smaller of a positive source constant and the remaining byte count. Each continuing traversal carries the checked sum of cursor and chunk. Equality of that sum and the end leads to normal completion. The empty input takes one traversal.

The compiler checks both successors of the exit test and the actual definitions reaching the latch. It resolves copies, scalar zero identities and the ordinary branches that select the minimum. Fixed tuples and records may carry scalars and U8 views internally. The public output stays a byte row.

The accumulator starts with the existing zero-capacity U8 constructor. Each mutation must extend its current value. The proof tracks ownership and current accumulator aliases on individual owner-bearing lanes through copies, pack, project, initialization and latch. Joins keep facts established on every incoming path. Every normal public result must pass through the certified loop finish. A normal exit or latch requires one certified append from the public input at the current cursor for the current chunk. A second payload append fails admission even on a path ending in a native error. Fixed byte appends and little-endian byte appends contribute their conservative per-traversal growth. The existing little-endian count check, writable path, reference counting and retirement implement the operations.

## From source proof to generated code

The existing compact layout and action recipes complete admission before any generated function is emitted. Compiler-owned location tags identify the Tail control edges, zero constructor, accumulator growth and payload copy. The writable step of a sublist append can copy the current prefix. Its later memmove can copy the current payload chunk. Each keeps its own extent provenance.

Loop-edge threading and identity forwarding stop at the marked control boundaries. Threading the initial entry past the header would let the first traversal reach the latch without passing the certified header. Other routes stay eligible for the same optimizations.

The collector walks the functions reachable from the published argument adapter. A generated cycle requires the matching marked latch jump to the marked header, dominance of the latch by that header and an acyclic graph after cutting the backedge. Outlined calls inherit the certified copy extent. The collector refuses publication for unclassified imports, recursive calls, missing loop or copy evidence, or an additional generated cycle. The resource facts follow the selected native body through compilation and publication.

## Work, stack and wire format

Let `N` be the public input length, `K` the source chunk bound and `G` the sum of fixed byte growth across all reachable traversal sites. The compiler derives `F` from one pass over selected instructions and fixed helper costs. It counts prefix and span copy sites as `Cp` and `Cs` respectively. Repeated physical calls pay for the callee each time. Code size counts a retained function once. Generated stack adds its finalized frame to the largest child stack.

```text
T = max(1, N / K + (N % K != 0))
E = T + 1
L = N + G*T
S = min(N, K)
fixed_work = wrapper_work(1, true) + F
required_work = fixed_work + T*F + 2*E*(Cp*L + Cs*S)
```

All arithmetic uses checked unsigned operations. The prefix term can grow quadratically with input length. This is a conservative logical work allowance. The call validates input and computes requirements before debit, charges once before native entry and keeps that charge on native failure. Private heap storage is reclaimed before a successful output replaces the previous one. The returned capacity remains charged until the caller drops it.

Previously admitted programs use contract format and policy 1. The bounded domain uses `MCCTRT02`, format and policy 2, and six additional little-endian words before the existing port records. The module record, adapter and exported symbol family retain version 1. The runtime validates the paired versions, signature, coefficients, target, fingerprint and binding before exposing the linked program.

## Linked M1 witnesses

The implementation tested on the M1 is `68d0587c9f1ddea917434184f8b328cc084f8fc4`, tree `c1185ea4cfd86ca48c97e6d08590323b2671c90e`. Source and decoded bytecode emitted identical objects and resource records. Both artifact forms ran in an independently linked runtime-only host. The stored writer used the four maintained components with the 28,305-byte entry assembly.

| Program | K | G | F | Prefix sites | Span sites | Generated bytes | Generated stack bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Stored writer | 65,535 | 6 | 6,724 | 4 | 1 | 2,728 | 336 |
| Seven-byte framing | 7 | 2 | 4,448 | 2 | 1 | 1,752 | 320 |
| Zero-header copy | 7 | 0 | 4,437 | 2 | 1 | 1,736 | 320 |

| Stored input bytes | Traversals | Output bytes | Work charged | Allocation attempts | Retained capacity bytes |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1 | 5 | 27,448 | 3 | 64 |
| 1 | 1 | 6 | 27,468 | 3 | 64 |
| 65,535 | 1 | 65,540 | 1,338,148 | 5 | 65,540 |
| 65,536 | 2 | 65,546 | 2,000,438 | 6 | 98,310 |
| 131,071 | 3 | 131,086 | 4,759,928 | 8 | 147,465 |
| 1,769,446 | 28 | 1,769,586 | 414,560,378 | 14 | 2,359,440 |

The 28-block call allocated 4,736,641 bytes physically, freed 2,377,201 before returning and freed the remaining 2,359,440 on output drop. All stored streams inflated to the original bytes. The seven-byte controls covered partial and exact chunks and a canonical-empty output.

Under account pressure, the 65,535-byte control retained a 65,540-byte backing. The 65,536-byte call failed at source site 44 with native status `0x19402`. It allocated and freed 66,772 physical bytes, preserved the prior output and debited 2,000,438 work units once. The account used 8,256,416 bytes immediately before the call and returned to that balance on failure. Releasing pressure allowed the same program, meter and account to produce 65,546 bytes. All accounts ended at zero.

The eight format-1 objects rebuilt at the pinned parent matched the recorded hashes in both artifact forms. The candidate runtime linked and executed both sets of original objects before the candidate compiler re-emitted them. Every replacement object and v1 contract was byte-identical. The scalar and read-only cases recorded zero allocation attempts. The legacy append diagnostic reproduced its pinned object hash.

The six candidate test selections passed all 64 tests on the M1. The selected-graph tests compiled a cyclic helper with two physical calls to a shared copy body and exercised the refusal when inlining erased the loop markers. In the linked tests, one-unit work and one-byte stack shortfalls refused before entry, and the exact allowances succeeded. [Commands and test results](https://github.com/mech-lang/benchmarks/blob/d4ff8d08e655bab3c475da626446fa1886333065/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/68d0587c9f1ddea917434184f8b328cc084f8fc4/compact-bounded-iteration/validation.md)

## Full-encoder admission

The fixed-limit checked call stopped during `current visits before lowering`. Current-visit validation budgets a dense bitset row for each candidate block. Its 46,260 rows at 3,328 bytes required 153,953,280 bytes against the 67,108,864-byte allowance. Original and decoded artifacts agreed on one root node, two public inputs, 5,567 lexical blocks, 16,966 declared operation sites in 38 families and 367 lexical recursion sites. Canonical reachability can remove or combine these declarations.

A read-only probe captured the candidate at that same fixed-limit refusal. The candidate had 46,260 blocks, of which 45,109 were reachable in its declared graph. There were 359 Tail and 125 collection declarations. Of the 484 reachable loops, 456 were nested, with the deepest six levels below a root. The graph had 31 cyclic strongly connected components. All four graph observations and both schema classifications matched byte for byte. These counts describe the stage before canonical rewrites and successful current-visit validation. The inventory includes each loop’s carrier, declared edge, nesting, source origin and outstanding validation obligation. Collection-source reads use the declaring iteration ID. These graph and schema observations also matched the preceding M1 run.

| Area | Established here | Full-encoder obligation at the fixed limits |
| --- | --- | --- |
| Layout and structural action | Scalar and U8 lanes in acyclic tuples and records | The artifact declares 24 enum packs and 553 indexed assignments. The candidate contains 16 reachable layout families and 66 action families. The existing checked-layout predicate rejects 5,904 candidate values across 8 families. Final recipes require current-visit validation. |
| Loop bound | One unnested post-update clipped Tail | The pre-validation candidate has 484 loop declarations. Of these, 474 have a different loop kind or occur inside another loop. Establishing final per-loop progress requires canonical validation. |
| Ownership transition | One public loan, a zero-capacity seed and one growing owned accumulator | The full entry declares two inputs. Its 7 reachable candidate sequence families include 4 clear sites and 2 reserve sites. Its two-loan ownership transitions still require proof. |
| Work and resources | Fixed six-word policy for the certified byte loop | Composing bounds for the encoder depends on source progress and accumulator extents. |
| Generated helpers and call edges | One selected loop, acyclic calls, typed prefix and span copies | The fixed-limit refusal occurred before function selection. Retained helper bodies, copies and frame depths remain unassessed. |

The 64 MiB limit records the caller’s permission for this particular run. The borrowed-destination follow-up gives the canonical inspection a larger explicit allowance and records the validated loop and layout obligations. Selected helper bodies and frames require successful checked emission.

The unsupported candidate values comprised 2,529 tuples with unsupported members, 2,090 U32 matrices, 709 U64 matrices, 328 records with unsupported fields, 121 U16 matrices, 81 ID values, 40 enum values, and 6 matrices of records. The per-family representatives include a source origin in the inventory.

All commands, hashes and artifacts are pinned to the [M1 benchmark evidence](https://github.com/mech-lang/benchmarks/tree/d4ff8d08e655bab3c475da626446fa1886333065/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/68d0587c9f1ddea917434184f8b328cc084f8fc4/compact-bounded-iteration).
