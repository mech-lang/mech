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
