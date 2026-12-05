# MechDeflate C interface

Build Mech from a clean repository checkout with the pinned release toolchain.

```sh
cargo +nightly-2026-03-03 build --release --locked --offline -p mech \
  --no-default-features --features full_compiler,cranelift_build --bin mech
mkdir -p dist
target/release/mech --no-config build libraries/mechdeflate/mechdeflate.mec \
  --backend cranelift --emit compact-library \
  --compiler-config libraries/mechdeflate/compiler.mcfg \
  --native-compile-limits libraries/mechdeflate/native-compile-limits.json \
  --out dist/mechdeflate
```

A successful package contains the archive, header and hash manifest. Apple arm64 consumers can move that directory, include its header and link from a separate C11 project.

```sh
cc -std=c11 -I/path/to/package/include consumer.c \
  /path/to/package/lib/libmechdeflate.a -liconv -lresolv -o consumer
```

Create a context with positive per-call work, live-memory and native stack limits. Context creation binds the compiler-emitted module once. Callers must provide sufficient actual thread stack, including the native frame allowance and the Rust, runtime, and allocator frames. Each invocation prepays work using a fresh meter under the context's work limit. The context live-memory account includes previous results until they are released or replaced.

Initialize each caller-allocated result once with `mechdeflate_result_init_v1`. Keep it at its original aligned address and use the versioned storage declared in the header. Treat the contents as opaque. Call `mechdeflate_invoke_v1` with two loans and an exclusive result slot. A zero-copy view remains valid through unsuccessful calls. A successful call replaces the result after acquisition of the new owner and invalidates all views of the prior result. Release the slot with `mechdeflate_result_release_v1`. It remains initialized and reusable. Results can be released after the context is destroyed.

A loan contains the data pointer, initialized length and actual capacity starting at that pointer. The allocation and initialized bytes must stay valid for the call. Length must be at most capacity, with capacity at most `PTRDIFF_MAX`. A null pointer represents an empty zero-capacity loan. Only the initialized prefix is read. Capacity influences backing reservation, and the library charges actual retained backing to its own account. The work proof counts initialized copies. The caller retains ownership of both loans, and the library never writes into them. Borrow the view of an exclusively held prior result as the next prefix to avoid copying it before entry. The invocation keeps that loan readable until the call completes and releases a replaced result after the loan ends. When another view must remain live, keep its result in a separate slot.

The context and result slot must be disjoint from both loan allocations and from one another. Exclude concurrent destruction, release, mutation or replacement of any object being used. C callers are responsible for pointer validity, liveness, alignment, initialization and exclusive access to result storage. The library checks the representable ranges and overlap it can observe.

| Status class | Meaning |
| --- | --- |
| 0 | Success |
| 1 | Invalid arguments, including a rejected port shape or storage range |
| 2 | Incompatible bound module, runtime ABI or allocator |
| 3 | Work requirement overflow before native entry |
| 4 | Insufficient work allowance |
| 5 | Insufficient native stack allowance |
| 6 | Call setup allocation or account failure |
| 7 | Native failure with the original status and canonical site in the origin field |
| 8 | Invalid native result during transfer |

The public call covers argument checks, work debit, private heap setup and cleanup, and result acquisition. For status class 7, consult the compiler's canonical origin and the source provenance in the package. Allocation denial inside native execution uses class 7 with its original status.
