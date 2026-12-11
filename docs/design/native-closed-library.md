# Closed native library contract

The proposed entry accepts a checked closed Program and an exact target/runtime
contract. It retains the existing checked Program and native-plan
representations. Cranelift emits the object. This design describes what a later
library wrapper must guarantee to callers.

## Invocation

The caller supplies initialized, correctly aligned storage for each admitted input
layout. The library borrows it for one synchronous call and releases the borrow
before returning. An input descriptor covers only the initialized region even
when the underlying allocation has spare capacity. The library may reuse an
owner only when the invocation has established exclusive ownership under the
checked runtime contract.

Initial layout evidence covers scalars and contiguous initialized numeric
views, with the level-12 codec exercising borrowed and owned U8 views.
Named ports and their scalar or element kinds, element widths and layout checks
come from the canonical artifact. A later wrapper must define an admitted subset
and reject incompatible kinds, alignment, lengths and sizes before dereferencing
input or publishing output. Aggregate or strided transport, foreign allocators,
and resource capabilities need explicit evidence before admission.

On success, one result owns each transferred allocation. The owner retains the
allocation identity, logical initialized length, capacity and the release
operation for the same runtime and allocator. Scalar results are values. A
returned view cannot extend the borrow of caller-owned storage. The release
operation retires the transferred owner exactly once and must be usable after
the invocation frame has gone away.

Caller-visible input and borrowed-output aliases remain readable throughout the
call and retain their contents. Copy-on-write or checked exclusive ownership
must precede a mutation that could affect an older alias. The wrapper must
reject prohibited overlap before the first mutation. A caller remains
responsible for the validity and lifetime of the storage it supplies.

An invocation stages output until every selected operation, check and
finalization succeeds. Failure returns the first applicable ordered status and
source origin where available. Cleanup retires temporary owners, drops only
initialized values and leaves no partial result accessible. Allocation denial,
size overflow and partial initialization use the same cleanup and publication
rules. A later valid call can reuse the caller-facing context after an ordinary
checked failure.

Independent compatible calls use separate invocation heaps and mutable
accounting. They may share immutable code and constants while the caller
maintains the documented alias and lifetime restrictions. Sharing or concurrently
reusing a mutable context requires a separately specified contract.

Closed entry supports admitted computation, checked local mutation and its
bounded private allocations. Provider I/O, callbacks with host authority and
unbounded or unsupported effects require another entry contract. Each admitted
target and runtime pair must establish the stack, layout, work, allocation and
publication properties of the exact linked artifact. Load and entry admission
verify target, object/descriptor binding and runtime ABI compatibility before
invocation.

## Compact backing admission

Rust callers can opt in to finite serial backing with
`Heap::try_with_owner_storage_and_budget`. The heap shares the caller's
`ManagedMemoryBudget` and borrows exclusive `OwnerStorage`. It reserves
capacity before materializing payloads, owned descriptors, and bookkeeping.
The first slot and inline registry admit up to 25 private owners at once.
Capacity and slot exhaustion return the existing checked allocation status.

`discard_private` releases private backing and keeps the heap's bookkeeping
available for retry. `take_u8_owned` transfers a unique initialized U8
result into `CompactOwnedBytes`. The result retains the payload's full capacity
claim after the heap and its owner storage are gone. Its backing is freed and
the capacity is released when the result drops. [Rust contract](../../hosts/gpu/src/native_artifact/compact_runtime/bounded.rs)

General bounded heaps use ordinary fallible backing and the native phase
fallback. A production v9 module with the checked two-byte-row adapter can
also use fresh anonymous zero pages for large, private numeric tables on
macOS. The runtime reserves the full logical capacity first and requires an
inline owner slot. It keeps the reservation through unmapping. Byte buffers,
transferable typed results and overflow descriptors use the ordinary allocator.
A failed mapping leaves the owner slot vacant and returns the reservation.

For a witnessed, allocation-free fixed transform, the same production
adapter can reuse an invocation-local snapshot. The full snapshot size
is reserved before allocation. Missing space runs the original phase.
A later owner request can evict the snapshot and reclaim its reservation.
Discarding private state clears both the snapshot and the charge.

Native parallel entry still returns checked refusal on bounded heaps. The
checked Rust entry enforces cumulative work and a generated-stack limit in
addition to the heap-owned backing limit.
[Checked compact invocation](native-compact-checked-invocation-review.md)

## Guarantee and test-gap matrix

This matrix tracks the broader foreign library boundary. The finite Rust entry has its own
[executed contract and test inventory](native-compact-checked-invocation-review.md).

| Area | Existing evidence | Proposed guarantee | Implementation and test gap |
| --- | --- | --- | --- |
| Input borrowing | Compact closed workers use initialized immutable U8 views. Output and alias fixtures exercise input preservation. | Inputs stay borrowed for the call and remain unmodified. The library retains no external borrow. | Exercise foreign buffers, empty input, lifetime boundaries, misalignment, invalid geometry and checked size multiplication through the library entry. |
| Output ownership | The bounded Rust result transfers the sole U8 payload and its reservation without copying. | Committed outputs have one documented releasing owner and keep their exact logical length. | Encapsulate the Rust owner in the foreign-call release operation and reject runtime or allocator mismatches. |
| Layout | Canonical port metadata identifies kinds and sizes. The retained six-word U8 transport is exercised by linked codec tests. | Entry admits only its declared checked layout set and preserves element kinds and initialized extents. | Choose the public layout subset and test each supported layout, zero length, incompatible kind, alignment, size and overflow. |
| Aliasing | Retained codec gates check borrowed input and prior output aliases. Compact owner checks cover adjacent permitted moves and refcounts. | Aliases to borrowed and older values survive copy-on-write and checked failure. Invalid overlaps are rejected before writes. | Specify and exercise every allowed and denied overlap, including slices and prior output ownership. |
| Allocation failure | Bounded tests cover bookkeeping, payload and descriptor allocation failures. A linked compact append exercises denial and recovery. | Denied allocation or overflow exposes the first checked failure with complete cleanup. | Check partial initialization and publication across the supported library layout subset. |
| Initialization and cleanup | Native preparation verifies all-path initialization of exposed lanes. The worker checks that temporary private owners retire. | Failed execution exposes no partial result and releases each initialized temporary exactly once. | Exercise partial aggregate initialization and nested failure cleanup under the closed library boundary. |
| Retry | Linked codec tests exercise failed and successful calls on reusable state. The reconciled source and Wasm tests cover atomic set rejection and recovery. | A valid call can follow a checked failure without carrying over private owners, budgets or staged outputs. | Test repeated denial/success and failures during release and final publication across admitted layouts. |
| Concurrency | Compiler jobs own separate contexts and publish in input order. Runtime alias tests use synchronous invocations. | Calls with independent mutable state and lawful input borrows can execute concurrently against immutable code. | Specify context sharing and reentrancy. Stress parallel invocation, teardown ordering and reclamation while another call remains active. |
| Effects | Canonical plans distinguish managed provider execution from closed computation. | Entry admits only the declared checked effects and reserves authority for the host contract. | Test admission denial for unsupported providers, callbacks and unbounded capabilities. |
| Resource bounds | The managed Program route carries finite stack, work and runtime limits. The opt-in serial compact heap admits heap-owned backing. | Entry enforces specified per-call resource bounds for its target, runtime and admitted layout. | Establish work and stack bounds and bind the memory contract to the supported entry. |
| Target/runtime | The current packet verifies the Apple arm64 object, descriptor and runtime support. Scalar emission has separate direct native coverage. | Linkage requires the exact compatible target, codegen ABI, runtime and allocation contract. | Define library admission based on those identities and test mismatches, including other operating systems and runtime versions. |

The compact diagnostic supplies compiler and codec evidence. Its host report
records selected profile identity, retry outcomes and emitted worker entries.
The supported Rust entry checks the linked target, runtime fingerprint and
contract digest before it admits calls. The matrix describes the broader foreign
library boundary, including packaging and concurrency. Managed execution retains
its own admission and recovery contract. [Native compiler architecture](native-compiler-architecture.md)
