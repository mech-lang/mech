# Checked unsigned row collections

The checked compact entry can map or filter a public unsigned row or generate a row from a selected inclusive or exclusive U64 range. A public source and its result can use different element types. The admitted types are U8, U16, U32 and U64. The entry has one reachable ordinary materialized Matrix comprehension with one generator, one private builder and one result. Public scalar arguments remain Bool, U64, I64 and F64.

One cursor certificate covers initialization, element reads, the latch and completion. The extent resolver traces exact copies, tuple and record lanes, and length operations back to public ports or captured literals. Reaching origins must agree. Normal completion must publish the exact finished builder. The compiler admits read-only row length and indexing, checked scalar operations and exact aggregate transport. A wider materialized row originates at a public loan or the sole builder. Empty and all-filtered traversals use the same finish and publication path.

## Runtime API and ownership

The optional runtime-only build exposes `CompactInput::bytes`, `::u16_row`, `::u32_row` and `::u64_row`. A constructor borrows the typed slice and stores its pointer and element count in the existing 24-byte input. The adapter supplies the existing six-word view. Its fields are the pointer, length, capacity, rows, columns and owner. A borrowed row has length and capacity equal to the element count, one row, columns equal to length and owner zero.

The concrete `CompactOutput` variants are `Bytes(CompactOwnedBytes)`, `U16Row(CompactOwnedU16Row)`, `U32Row(CompactOwnedU32Row)` and `U64Row(CompactOwnedU64Row)`. Each owner exposes `as_slice`, `len`, `is_empty` and `capacity`. Length and capacity count elements.

A single private transfer validates the live bounded heap and its exact owner slot, unique reference, row geometry, pointer, capacity, stride and alignment. It verifies the checked allocation layout and the private descriptor and payload claim before removing the slot. The transfer frees the owner descriptor and builds a typed Vec from the original backing. The result retains the full capacity claim in bytes. Drop frees the backing before releasing the claim. A canonical empty result moves a zero claim without reading the pointer. An allocated empty row keeps its capacity and charge.

The invocation validates every argument before evaluating the extent. Stack and account checks precede one work debit. After native execution, typed transfer and private cleanup complete before the result replaces the caller’s prior publication. A native error preserves that publication and its memory claim, retains prepaid work, and frees the invocation’s private backing.

## Contract and work

A checked collection uses v5 when any public row input or the result is U16, U32 or U64. All-byte signatures use v4, including traversals over an elided U64 range. Acyclic and Tail entries retain their existing byte layout domain.

Version and policy 5 use `MCCTRT05` and the digest domain `mech.checked-compact.contract.v5\0`. The 200-byte header and 56-byte port records keep their sizes. Tags 6, 7 and 8 identify U16, U32 and U64 rows. Tags 1 through 5 retain their existing meanings. The contract carries source domain and two extent atoms at offsets 136–168, the captured range maximum at 176, one-pass work `F` at 184 and initialized-prefix copy multiplicity `Cp` at 192. A row-length atom counts elements. Output width `S` comes from the verified port kind. The 64-byte module record, version 1 link symbols, fingerprint transcript and native argument, status and view layouts are shared with previous policies.

For `Q` public arguments and `N` certified visits, the work bound uses checked operations in this order.

    E = N + 1
    B = N * S
    P = Cp * B
    C = (E * 2) * P
    fixed_work = wrapper_work(Q, true) + F
    required_work = fixed_work + N*F + C

A filter can reduce the result length while each visited element still contributes to the work bound. `S` measures result element bytes. Actual payload capacity is charged independently. Invalid ranges use zero visits and retain the range preparation status and canonical origin after prepayment. A work overflow fails before entry.

## Selected code

The same Cranelift emitter uses the existing cursor and scalar builder helpers for every width. The selected collector requires the proved header and latch, exact import signatures and the unique push’s prefix provenance. Span-copy multiplicity stays zero. For v5 the collector requires the literal packed layout `(S << 1) | 1` for scalar writable helpers, or the literal consume bit, stride and alignment for the ordinary writable helper. Direct allocation is restricted to existing authorized sites and requires literal matching stride and alignment and zeroing disabled. The byte-append finishing shortcut is outside v5. Checked collection emission uses ordinary growth. Uniform-fill and word-kernel lowering remain available to their existing callers.

## Compatibility and encoder scope

The parser applies old tag and shape rules to v1–v4 and rejects wider tags in their input and output records. The compatibility suite imports the parent’s 60 objects and validates their 166 artifact file hashes before linking. The candidate re-emits the historical objects, contracts, bytecode and metadata under the original policies.

The canonical encoder inventory separates local cursor certificates, resolved public extents, yield and builder layout, ownership, loop composition and selected native code. Builder layout recognition alone leaves the proof for repeated activations and whole-entry ownership outstanding. Indexed mutation and general Tail progress remain outside this increment.

## M1 validation

The measured code is `debc1184a893f44c269ec00f4258f7f068285ab2` at tree `213e520d94545ec7f45d3220b66200b074d34805`. The ten focused Rust selections passed 90 tests with nightly-2026-03-03 on Apple M1. The runtime-only feature check and four repository checks passed. [Tested code](https://github.com/mech-lang/mech/commit/debc1184a893f44c269ec00f4258f7f068285ab2) · [M1 validation](https://github.com/mech-lang/benchmarks/blob/ac1064d4920e91ca826fb862e1bc991258805cb5/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/debc1184a893f44c269ec00f4258f7f068285ab2/compact-typed-collections/validation.md)

Each linked form ran 15 programs, 69 normal calls and 10 native failure and recovery cases. Source and decoded object and contract bytes match. Both forms preserved the caller inputs and the prior publication during failure. Successful outputs retained exactly their physical capacity in bytes and released the full charge on drop. The largest retained capacity was 65,536 bytes. [Measured receipts](https://github.com/mech-lang/benchmarks/blob/ac1064d4920e91ca826fb862e1bc991258805cb5/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/debc1184a893f44c269ec00f4258f7f068285ab2/compact-typed-collections/receipts.json)

The runtime linked and executed all 60 original v1–v4 objects and re-emitted all 166 historical artifact files byte for byte. Each configured import refused before linking when the parent receipt was unavailable. [Compatibility results](https://github.com/mech-lang/benchmarks/blob/ac1064d4920e91ca826fb862e1bc991258805cb5/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/debc1184a893f44c269ec00f4258f7f068285ab2/compact-typed-collections/validation.md#historical-compatibility)

The maintained encoder has 125 collection occurrences with 125 local cursor certificates and 108 resolved entry extents. The wider layout and yield checks recognize 121 ordinary builders. Shape-preserving builders remain outside the admitted domain. The inventory records 107 unresolved composition obligations. Whole-entry admission still needs a bound for repeated activations and proof of ownership across the entry. [Canonical inventory](https://github.com/mech-lang/benchmarks/blob/ac1064d4920e91ca826fb862e1bc991258805cb5/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/debc1184a893f44c269ec00f4258f7f068285ab2/compact-typed-collections/encoder-admission-inventory.json)

Native-plan lowering took 0.177 s from source and 0.170 s from decoded bytecode. The peak RSS observation of 2.50 GiB covers the full serialized destination test binary, including both encoder forms and the retained and re-emitted destination witnesses. [Measured command and output](https://github.com/mech-lang/benchmarks/blob/ac1064d4920e91ca826fb862e1bc991258805cb5/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/debc1184a893f44c269ec00f4258f7f068285ab2/compact-typed-collections/checks/destinations.log)
