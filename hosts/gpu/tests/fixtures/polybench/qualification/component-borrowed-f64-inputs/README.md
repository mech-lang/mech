# Borrowed F64 input slices for shared matrix-vector products

The separate shared-product entry requires four distinct factor and bias columns. It can accept typed slice loans when all input ports are F64 matrices. The four-word packet carries the data address, actual initialized length and both logical dimensions. Shape checks still run in the native entry. A refusal reconstructs the ordinary input packet and replays the source with the same error origin.

The MVT entry executes 94 instructions before the output allocator, down from 200. Each complete call builds 20 input words, down from 30. The two outputs retain independent owners and the normal complete call includes output setup and cleanup. The compiled-entry timer uses the same emitted entry with its packet already built.

The original and decoded artifacts match the ordinary entry bit for bit across 1,564 paired edge checks. Coverage includes differently named sources, swapped result order, mismatched lengths, overflowing shapes, exceptional values, signed zeros, shared array storage, bounded heaps and recovery after allocation denial. BiCG retains both published timing executables.

| Boundary | Previous / C | Current / C | Speedup | 95% speedup interval | 95% current / C interval |
|---|---:|---:|---:|---:|---:|
| Complete call | 1.029× | 0.958× | +7.32% | +2.58% to +11.85% | 0.925× to 0.998× |
| Compiled entry | 0.891× | 0.850× | +4.84% | +1.57% to +9.33% | 0.818× to 0.892× |

The table pools eight fresh 24-block comparisons. The first broader candidate changed both programs and relinked the prepared entry without using the new ABI there. Its prepared-call results motivated retaining each inline program's original entry.
