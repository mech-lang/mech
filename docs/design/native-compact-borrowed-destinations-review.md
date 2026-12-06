# Checked byte construction from a borrowed destination

A caller can lend a payload, a destination prefix and additional scalar or byte inputs to one compiled entry. The program can reserve space, prepend or append fixed bytes around a clipped traversal, or take a finite branch that bypasses it. Successful publication returns independently owned bytes or the canonical empty row. The prefix and payload ports have distinct semantic identities. Their host slices can overlap.

## How admission establishes the bound

The compiler starts at each payload span in the Tail. It follows the span’s actual source through the carrier and identity copies to a public U8 row. All spans must agree on that port, the end derived from its length, the positive constant chunk bound and the post-update equality governing the latch. Cutting the certified backedge leaves an acyclic reachable graph.

Working backward from the span destination, the compiler traces the precise owner lane through fixed aggregates, earlier mutation results and the Tail seed. Every reaching definition must identify the same public prefix. Working forward, it intersects ownership and current-destination facts at joins and keeps the union of possible execution phases. The seed may be borrowed. Each continuing latch and every successful return must carry the latest owned-or-empty destination. One payload span must execute on every complete iteration. Byte or bounded little-endian appends establish ownership even when their count is zero. Reserve preserves initialized length and ownership and retires stale destination aliases.

Owner retention and release use the existing native owner flow. A reserve can copy a borrowed prefix through the existing writable path. Its selected copy contributes to the prefix-copy bound, and its fixed helper contributes to the one-pass charge. Failure uses the existing native status and origin channel. When terminal append selection finds a payload span in a borrowed-destination route, that input range runs through the ordinary certified loop. Prefix-only terminal routes remain eligible for the existing checked helper.

## Invocation contract

The version 3 contract adds eight 64-bit words after the common header. They encode the payload and prefix port indices, chunk bound `K`, fixed growth outside and inside the loop (`B` and `G`), one-pass work `F`, and prefix and span copy multiplicities `Cp` and `Cs`. The port table starts at byte 200. The module record and link symbol retain version 1.

For payload length `N` and initialized prefix length `P`, the runtime computes the following bound.

```text
T = max(1, floor(N/K) + (N mod K != 0))
E = T + 1
L = P + N + B + G*T
S = min(N,K)
required = wrapper_work(input_count, true) + F + T*F + 2*E*(Cp*L + Cs*S)
```

Every public argument is validated before either length is read for the bound. Each arithmetic operation is checked. Argument, overflow, work or stack refusal precedes heap creation and debit. Once native execution starts, its charge stands on success or failure. The managed memory account separately bounds actual reservations, and returned capacity stays charged until output drop.

## Replaying retained objects

Export the receipt directory and both import directories for the compatibility selections. Each linked host verifies its objects and generated constants against the parent receipt before executing them.

```sh
export MECH_PARENT_RECORD="$BENCHMARKS/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/68d0587c9f1ddea917434184f8b328cc084f8fc4/compact-bounded-iteration"
export MECH_TEST_COMPACT_PARENT_OBJECTS="$MECH_PARENT_RECORD/artifacts/parent-v1"
export MECH_TEST_COMPACT_PARENT_ITERATION_OBJECTS="$MECH_PARENT_RECORD/artifacts/candidate-v2"
```

## M1 validation

The tested compiler was `11837c774edbcb7a59f1b43c5044281200707001`, tree `59b24265bce441bdb64b83a7fc303d2302c39034`. It includes the #1013 parent at `e9238651acb39819f7c8a598bab86e39fafb57cb`. The seven release selections passed 68 tests. The runtime-only build and all four repository checks passed. Each form ran 69 scheduled calls through a linked runtime-only host. All eight v3 objects were byte-identical across source and decoded bytecode. For each form, the candidate runtime executed all eight original v1 and three original v2 objects before re-emission. Each import path refused to link when the parent receipt directory was omitted. Every re-emitted object matched its parent hash. [Validation report](https://github.com/mech-lang/benchmarks/blob/4c95b70cb4a06ae899202ae760a4ee916683e12f/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/11837c774edbcb7a59f1b43c5044281200707001/compact-borrowed-destinations/validation.md) · [Artifact receipts](https://github.com/mech-lang/benchmarks/blob/4c95b70cb4a06ae899202ae760a4ee916683e12f/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/11837c774edbcb7a59f1b43c5044281200707001/compact-borrowed-destinations/receipts.json)

The compiler identified payload and prefix at ports 3 and 2 in the four-input framing program and at ports 2 and 3 in its permuted form. Increasing an auxiliary row from 1 to 4,096 bytes preserved both output and work for equal payload, prefix and marker. The largest maintained stored-stream case used 1,769,446 payload bytes and a 3-byte prefix. It charged 722,575,223 work units and released the final 1,769,589 bytes when the result was dropped. All 14 invalid programs failed on their specified ownership or progress obligation in both forms.

Denial of the stored entry’s initial reservation reported native status 103426 at canonical block 7 (source node 5). It allocated and freed 1,120 infrastructure bytes. Division after a successful reservation reported status 1 at canonical block 10 (source node 8), allocated and freed 1,133 bytes, and preserved the prior output. Both calls retained their exact prepaid work, and both retries returned the memory account to zero after dropping the final output.

## Remaining whole-encoder obligations

The complete encoder reached its validated canonical plan at a table allowance of 256 MiB. The source and decoded plans agreed on 45,109 reachable blocks of 46,260, 25,172 reachable values of 25,602, and 31 cyclic reachable components. Checked entry refused an unsupported action. The existing layout derivation succeeded and enabled individual recipe assessment. [Canonical inventory](https://github.com/mech-lang/benchmarks/blob/4c95b70cb4a06ae899202ae760a4ee916683e12f/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/11837c774edbcb7a59f1b43c5044281200707001/compact-borrowed-destinations/encoder-admission-inventory.json)

| Area | Canonical evidence and outstanding proof |
| --- | --- |
| Loops | Of 484 reachable loops, 456 are nested. Tail 0 has a certified payload at port 0 with a chunk bound of 65,535. Another 262 lack a certified payload span, 125 need a counted or collection bound, 89 include nested Tail loops, 6 contain a non-Tail child, and one lacks an invariant public payload. |
| Layouts and actions | Reachable values include 121 U16 matrices, 2,090 U32 matrices, 588 U64 matrices and 6 matrices of records. Checked admission also needs coverage for wider aggregates, enums and matrix operations. |
| Ownership | Among the reachable buffer operations are 553 indexed replacements, 4 clears and 2 reserves. Admission needs a lineage proof across these updates and the multiple loops. |
| Work and selected code | The whole-entry charge depends on proved extents, composed loop bounds and destination ownership. Helper copies and generated frames can be assessed once the complete entry reaches checked selection. |
