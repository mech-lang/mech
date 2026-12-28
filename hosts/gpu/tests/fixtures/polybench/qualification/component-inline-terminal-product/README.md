# Inline storage for a terminal streamed product result

The streamed product uses the existing aligned reservation for its final F64 output. The result retains one registered owner and stays live until that owner is retired. The caller only supplies its ordinary heap and input buffers.

ATAX drops from one physical allocation of 336 bytes to zero in the original and decoded Objects. Both arms record the same logical reservation. The two-word result also removes the temporary backing packet and separate mode query. The numerical worker keeps the original product order.

The first candidate replayed an empty result through a different storage path. The final compiler preserves its successful empty view. The exact edge transcripts agree over 912 calls in both forms across the system, bounded and denied paths. All 39 runtime tests pass, including inline reuse, simultaneous live outputs and cleanup. The four other focused cases keep identical Objects and timing workers.

| Boundary | Previous Mech/C | New Mech/C | Speedup | 95% interval |
|---|---:|---:|---:|---:|
| Complete call | 0.908× | 0.695× | +30.69% | +23.88% to +37.61% |
| Compiled entry | 1.035× | 0.817× | +26.81% | +19.96% to +32.60% |

Each independent confirmation uses 24 fresh matched triples against strict C. Run its verifier to reproduce the complete measurements and worker fingerprints.
