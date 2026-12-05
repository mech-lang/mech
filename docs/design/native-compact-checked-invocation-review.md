# Checked compact invocation

A Rust host can bind a compiler-emitted module once and call it with typed scalars or borrowed bytes. Each invocation uses the caller’s existing work meter and memory account. The M1 witness links eight objects in one host and exercises each from both canonical source and decoded bytecode. [Compiler PR](https://github.com/mech-lang/mech/pull/1010) · [M1 results and command logs](https://github.com/mech-lang/benchmarks/blob/1fdddfba54103a5cb4204efd0c1440c1b3260780/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/1a723950686270bffdcd205d13bbef2f12725096/compact-checked-invocation/validation.md)

## Revisions

| Role | Revision |
| --- | --- |
| Child PR and current documentation head | [Open PR](https://github.com/mech-lang/mech/pull/1010) · [published commits](https://github.com/mech-lang/mech/pull/1010/commits) |
| Tested implementation | [1a723950686270bffdcd205d13bbef2f12725096](https://github.com/mech-lang/mech/commit/1a723950686270bffdcd205d13bbef2f12725096), tree `e0da85d741aea9dbf5e9ccd818f6b2d9136d5c73` |
| Parent | [#1008](https://github.com/mech-lang/mech/pull/1008), `7b8ba8b5a41c11fafdc0427a45c35392640e2821` on `codex/native-compact-memory-contract` |
| Parent’s base | [#1006](https://github.com/mech-lang/mech/pull/1006), `69636b11e892e4f39c1676ee9b3f410910760e91` |
| Benchmark evidence | [1fdddfba54103a5cb4204efd0c1440c1b3260780](https://github.com/mech-lang/benchmarks/commit/1fdddfba54103a5cb4204efd0c1440c1b3260780), based on `508ee3e2349bb88a66ce4a572bb40e04b8b31d3e` |

The child sits above #1002 → #1003 → #1004 → #1005 → #1006 → #1008. The PR records the full documentation-only head separately from the tested code commit.

## Compiler and host

`emit_checked_compact_object(artifact, catalog, configuration, limits, module_name, report)` returns a `CheckedCompactObject`. Link its `object_bytes()` and bind the export named by `module_symbol()`. Its borrowed `contract()` lists the input ports in packet order, the single output, heap use, fixed work, append sites, code bytes and generated-stack requirement. The host can depend on `mech-gpu` with default features disabled and `canonical-native-program-runtime` enabled.

This example uses the linked unsigned arithmetic witness. The inputs follow the contract’s port order.

```rust
use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::{
    CompactInput, CompactOutput, LinkedCompactProgram, NativeCompactModule,
    NativeScalarValue, NativeWorkMeter,
};

unsafe extern "C" {
    static mech_compact_uint_v1: NativeCompactModule;
}

// The build links this compiler object's unmodified module, adapter and data
// for the process lifetime with the matching runtime.
let program = unsafe {
    LinkedCompactProgram::from_compiled_module(&mech_compact_uint_v1)
}.unwrap();

let inputs = [CompactInput::u64(20), CompactInput::u64(22), CompactInput::u64(2)];
let needed = program.requirements(&inputs).unwrap();
let mut meter = NativeWorkMeter::new(needed.work).unwrap();
let memory = ManagedMemoryBudget::new(0);
let mut output = None;
program.invoke_into(&inputs, &mut meter, &memory, Default::default(), &mut output).unwrap();
assert!(matches!(output, Some(CompactOutput::Scalar(NativeScalarValue::U64(21)))));
```

The compiler derives the public signature from checked semantic schemas and verifies physical word offsets against the selected compact root. It accepts exact Bool, U64, I64, F64 and contiguous rank-two U8 rows, direct scalar operations and branches, U8 length and reads, and finite single-byte append chains. Constant dimensions and bounded schema-local parameters retain their constraints. Repeated parameters constrain extents within one port. Independent ports can accept overlapping slices of different lengths.

Every successful byte-result path must produce owned backing or canonical empty. The mixed append/pass-through witness fails source checking with ordinary unconstrained matrix dimensions. Supplying a checked row input schema for the same text reaches the compact ownership join, which rejects the borrowed arm at its source node. Borrowed or mixed-ownership byte outputs, narrower or refined public scalars, strings, products, maps, non-U8 matrices, dependent dimension expressions, loops, recursion, parallelism, providers and bulk buffer operations are outside this entry’s domain. Optional compiler selections also require a finite resource proof for their emitted form.

The adapter packs scalar bits or a borrowed byte view with capacity equal to initialized length and owner zero. The object exports one read-only module record with relocations to the contract, its domain-separated digest and the adapter. Binding checks target, baseline ISA and work revisions, actual runtime layout fingerprint and digest. The unsafe caller establishes same-object provenance. The optional JSON report observes the emission. The supported entry uses typed emission facts for its decisions.

## Charging and publication

For each generated function, `F` counts reachable selected CLIF instructions, adds each generated callee’s work once per call site, and adds 512 units per admitted runtime call site. With `P` inputs, `A` reachable single-byte append sites, `N` the longest initialized input slice and heap flag `H`, the caller prepays

```text
fixed_work    = F(adapter) + 64 + 16*P + 512*(25+2)*H
required_work = fixed_work + 2*A*(N+A)
```

Each checked generated frame contributes its finalized unwind size plus the maximum generated callee stack. The adapter, terminal wrapper and selected fallback all count. The runtime defaults to 64 KiB of generated stack. The host supplies additional stack for its Rust wrapper, runtime helpers and allocator. Dynamic frames, cycles, indirect calls, unknown relocations and uncertified copies refuse emission.

The runtime validates arguments, checked arithmetic, stack and the meter’s account binding before it debits work. A failed debit spends zero. Successful setup binds the account. A native error returns its original status and origin. A later failure retains prepaid work and preserves the previous output. Byte finalization checks the output’s own shape and transfers its current unique owner and capacity reservation through the parent heap. Dropping the heap releases scratch before publication. The old result stays live and charged until its replacement is ready.

## Executed evidence

| Linked witness | Source and decoded results |
| --- | --- |
| Unsigned arithmetic | 21, checked overflow at status/origin `1/2`, division by zero at `1/3`, successful retry 2. Each of the four calls prepaid 147 units. |
| Signed branch | False with signed minimum and divisor zero returned the minimum. True returned −7, both checked division failures reported `1/6`, and retry returned 6. |
| Floating point | Sum preserved the expected finite value and signed-zero bits. NaN comparison returned false. |
| U8 length and indexed read | Overlapping slices of lengths 3 and 4 returned 7. Reads returned 11 and 55, both invalid indices reported `0x19401/2`, and retry returned 22. |
| Guarded and serial U8 append | Input lengths 0, 1, 3 and 4 produced the expected bytes. The serial result was `[10, 20, 30, 1, 2]`. Borrowed inputs were preserved. |

The scalar and read-only calls made zero allocator attempts and charged zero memory. At a three-byte input the guarded append prepaid 17,813 units. Payload denial preserved status/origin `0x19402/8`, the prior output and its charge. The observer counted 1,120 allocated bytes and 1,120 freed bytes. Two successful results each held six bytes of capacity after heap teardown. Sequential drops released six bytes each and returned the account to zero. [Native results and allocator observations](https://github.com/mech-lang/benchmarks/blob/1fdddfba54103a5cb4204efd0c1440c1b3260780/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/1a723950686270bffdcd205d13bbef2f12725096/compact-checked-invocation/checks/linked-checked.log)

The terminal adapter, wrapper and fallback used 64, 32 and 176 bytes of generated stack. The exact 272-byte limit succeeded and one byte less failed. Both object forms reported the same resource graph. Physical layout observations matched the parent. Heap was 152 bytes, Counters 56, Owner 48, View 48 and OwnerStorage 48, each aligned to 8. The small diagnostic append object matched the parent SHA-256 in both forms, `bbe067cf7fbd0d7e7a214d9b9e5c74a6722e62e7e5f40693eea8be4bcd1ac1c3`. [Parent comparison and hashes](https://github.com/mech-lang/benchmarks/blob/1fdddfba54103a5cb4204efd0c1440c1b3260780/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/1a723950686270bffdcd205d13bbef2f12725096/compact-checked-invocation/receipts.json)

All 51 selected release tests passed across five filters. The runtime-only build and the whitespace, sole-code-generator, Rust module layout and unsafe-boundary checks passed. Both independent hosts built the runtime feature without parser or code-generator libraries. Qualification used an Apple M1 on macOS 15.6.1 with the pinned nightly and default owner layout. M3 and x86 runs remain unexecuted for this increment. [Exact commands and test inventory](https://github.com/mech-lang/benchmarks/blob/1fdddfba54103a5cb4204efd0c1440c1b3260780/experiments/mech/mechdeflate-cranelift-v1/stabilization/route-memory/1a723950686270bffdcd205d13bbef2f12725096/compact-checked-invocation/validation.md)

## Cleanup ledger

| Added surface | Continuing responsibility |
| --- | --- |
| Checked compiler admission and argument adapter | Bind semantic types and all-path ownership to the existing lowered root and its physical ABI. |
| Selected-function resource summaries | Carry facts with retained machine bodies, including outlined or reused bodies. Check direct calls, relocations, copy origins and complete generated stack. |
| Module record, borrowed contract and runtime binding | Verify the linked target and runtime ABI once and keep ordinary calls safe and allocation-free for scalar and read-only programs. |
| Shared test host and allocator observer | Run genuine linked artifacts and observe allocation attempts, physical frees and reservation lifetime in the same calls. |

The maintained scalar entry continues to serve its existing callers. Latency equivalence with the new entry remains unmeasured. The diagnostic compact emitter remains the source of the existing codec measurements. Bounded loop admission and callable library packaging remain future work. This M1 evidence covers the listed finite witnesses.
