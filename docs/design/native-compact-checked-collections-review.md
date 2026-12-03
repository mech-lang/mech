# Checked byte comprehensions

One materialized byte comprehension can map or filter a borrowed U8 row or generate bytes from a selected inclusive or exclusive U64 range. A wildcard generator still visits the source and can yield a byte at each visit. Scalar arguments and extra byte loans can drive the body or filter. Empty rows and filters that reject every element finish the same private builder and publish the canonical empty row.

## Local cursor proof and entry extent

The canonical plan validates collection bindings, value availability and builder lifetimes. The local proof identifies the unique initializer, header, element read, latch and exit. The cursor starts at zero, visits the captured extent in order and advances on its latch. These facts describe one activation, including an activation inside a larger program. An enclosing loop needs a separate composition proof for the work of repeated activations.

To bound the entry before execution, the compiler follows exact value and aggregate lanes. Every reaching definition must lead to the same origin. A materialized byte source resolves to an actual public byte port. Each selected range endpoint resolves to a U64 literal, a public U64 port or the length of a public byte port. The compiler checks the one-builder control flow and body recipes separately. Every normal completion passes the collection finish and transports its exact byte view. Owner flow and the runtime transfer check govern retention and publication.

## Range failures and work

The observed native range cardinality is the checked difference between the endpoints for an exclusive range and the checked difference plus one for an inclusive range. The compiler captures the range emitter’s source representation limit in the contract. Valid ranges have cardinality at least one and at most that maximum. An invalid range uses zero visits in the work calculation. The linked entry then returns its existing native status at the range preparation site after prepayment.

For `Q` arguments and `N` visits, the compiler records one-pass selected work `F` and the multiplicity `Cp` of selected initialized-prefix copies.

    fixed_work = wrapper_work(Q, true) + F
    required_work = fixed_work + N*F + 2*(N+1)*Cp*N

The builder yields at most one byte per visit, so its initialized prefix stays within `N` bytes even when a filter changes the eventual output length. Arithmetic is checked after all argument kinds and shapes are validated. The managed memory account bounds actual backing capacity. A native failure preserves the previous output and its capacity charge, frees the invocation’s private storage and retains the prepaid work.

Format and work policy 4 use `MCCTRT04` and a 200-byte header with the extent descriptor, captured range limit and selected work coefficients. Module records and link symbols continue to use their version 1 ABI. Historical objects retain their own work policies.

## Selected code

Checked collections use the ordinary cursor and builder path. The selected resource collector checks the marked header and latch, validates the call graph and import signatures, and requires the unique push’s provenance for initialized-prefix copies. The uniform-fill and word-kernel paths remain available to their existing callers. The native scalar operations preserve their own checked failure order and statuses.

## M1 validation and encoder obligations

The local M1 validation tested compiler `19dd8c16c9a2621d8c27d03fc9f8e4fad4aa7266`, tree `b8c815ab6578f7a79ff41bc078e885967d2cff79`, including #1015 at `53249669d0b12e049f9cb00209c91b242c8a1b4a`. All 78 release tests, the runtime-only build and the four repository checks passed. Each form ran 76 normal calls and seven native failure and recovery cases. All 38 original v1/v2/v3 objects ran on the candidate runtime and re-emitted byte for byte. Each configured import failed before linking when the receipt was absent. [Validation report](https://github.com/mech-lang/benchmarks/blob/65e3c210ffaf0c45af1b4b2348d65a3c889878d3/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/19dd8c16c9a2621d8c27d03fc9f8e4fad4aa7266/compact-checked-collections/validation.md) · [Receipts](https://github.com/mech-lang/benchmarks/blob/65e3c210ffaf0c45af1b4b2348d65a3c889878d3/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/19dd8c16c9a2621d8c27d03fc9f8e4fad4aa7266/compact-checked-collections/receipts.json)

The full encoder reached canonical inspection at 256 MiB. It contains 45,109 reachable blocks, 25,172 reachable values and 484 reachable loops, of which 456 are nested. All four baseline counts match PR #1015. The checked entry refused with `canonical native compilation: InvalidPlan { node: Some(NodeId(0)), reason: "checked byte collection excludes additional or nested loops" }`. [Canonical inventory](https://github.com/mech-lang/benchmarks/blob/65e3c210ffaf0c45af1b4b2348d65a3c889878d3/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/19dd8c16c9a2621d8c27d03fc9f8e4fad4aa7266/compact-checked-collections/encoder-admission-inventory.json)

| Collection proof | Result for the full encoder |
| --- | --- |
| Local cursor | 125 of 125 collection occurrences have a cursor certificate for one activation. |
| Entry extent | 108 of 125 resolve to the public-input and literal vocabulary. Where an origin remains unresolved, the inventory records the originating canonical block. |
| Body, yield and ownership | 20 use the supported U8 builder shape. The body classifier assessed 543 direct sites. The other builder shapes and wider layouts still need checked admission. |
| Composition and selected code | 107 collection occurrences need a bound on repeated activations. The whole encoder still needs composed loop work before helper and frame inspection. |
