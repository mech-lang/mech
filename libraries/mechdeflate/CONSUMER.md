# MechDeflate C interface

Build Mech from a clean repository checkout with the pinned release toolchain.

```sh
cargo +nightly-2026-03-03 build --release --locked --offline -p mech \
  --no-default-features --features full_compiler,cranelift_build --bin mech
mkdir -p dist
bash libraries/mechdeflate/build-two-level.sh target/release/mech dist/mechdeflate
```

A successful package contains the archive, header and hash manifest. Apple arm64 consumers can move that directory, include its header and link from a separate C11 project.

```sh
cc -std=c11 -I/path/to/package/include consumer.c \
  /path/to/package/lib/libmechdeflate.a -liconv -lresolv -o consumer
```

Create a context with positive per-call work, live-memory and native stack limits. In a two-level package, use `mechdeflate_context_create_level_v1` with 6 or 12. The original `mechdeflate_context_create_v1` selects Level 12. An unsupported level returns `MECHDEFLATE_ARGUMENT` and clears the supplied context pointer. Context creation binds the module and its input order for every subsequent invocation. Callers must provide sufficient actual thread stack, including the native frame allowance and the Rust, runtime, and allocator frames. Each invocation prepays work using a fresh meter under the context's work limit. The context live-memory account includes previous results until they are released or replaced.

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

## Level 6 development entry

Level 6 selects a parser using the input length, byte distribution and
repetition checks. It uses stored blocks for inputs of at most 31 bytes and
has dedicated paths for repeated bytes, periodic data and literal spans.
The short-input parser can defer a match by one byte. The medium and indexed
parsers maintain halfword history links. The large-input parser tracks
three-byte and four-byte keys in a sliding 32 KiB window and uses lazy
match selection.

The block writer prices stored, fixed and dynamic Huffman encodings. The
entry preserves the initialized output prefix and appends a raw DEFLATE
stream. The Level 6 compilation policy allows 81,920 control blocks and
512 MiB for the compiler’s current-visit definition table.

Assemble the standalone source with the shared encoder declarations, then
compile to canonical bytecode.

```sh
mkdir -p dist
python3 libraries/mechdeflate/assemble-level6.py > dist/mechdeflate_level6.mec
target/release/mech --no-config build dist/mechdeflate_level6.mec \
  --emit bytecode --out dist/mechdeflate_level6.mecb
```

For native diagnostics, emit a Cranelift compact artifact.

```sh
target/release/mech --no-config build dist/mechdeflate_level6.mec \
  --backend cranelift --emit compact-artifact \
  --compiler-config libraries/mechdeflate/level6.mcfg \
  --out dist/mechdeflate-level6-object
```

The Level 6 entry takes the same input row and output prefix as the Level 12
source. Checked static-library admission for Level 6 still requires a proof
for its nested scans before it can be used through the C interface above.
