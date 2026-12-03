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
