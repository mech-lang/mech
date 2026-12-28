# Automatic storage for private F64 result groups

A closed native phase can reserve three independent F64 output views in one vacant automatic owner loan. The standalone compact runtime selects a 32 KiB uninitialized storage tier when the Object imports the group capability. Each view has a distinct owner record and can be released in any order. The ordinary checked path serves bounded workspaces and occupied heaps. A group that exceeds the reservation or overlaps a borrowed input uses ordinary allocated backing.

Gram–Schmidt removes one 16,960-byte allocation, its free and the group backing’s atomic decrements. The 3,308-byte numerical body is identical in both artifact forms. Logical allocation, copy, zero-fill and peak-payload counters match. Baseline relinks change four Rust panic line numbers per executable. All loaded instructions and all other loaded bytes match the published baseline.

The replay diagnostic checked 220 calls across 12 combinations of artifact form, storage and compiler. Outputs, status, origin, rollback and successful cleanup matched across the two builds. Inputs covered aliases, bad shapes, signed zero, subnormals, NaNs, pivot boundaries, and early and late overflow. The test also forced a group allocation refusal and verified a following call on the same heap. The standalone runtime passed 43 tests with inline groups and 38 with legacy groups.

| Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
|---|---:|---:|---:|---:|
| Complete call | 1.195× | 1.138× | +5.02% | +2.11% to +7.19% |
| Compiled entry | 1.140× | 1.051× | +8.43% | +5.60% to +12.32% |

Complete-call Mech/C across the four confirmations has a 95% interval of 1.115× to 1.168×.

Compiled-entry Mech/C across the four confirmations has a 95% interval of 1.029× to 1.077×.

Each confirmation contains the archived output, timing and independent verifier. The complete clock includes binding, automatic storage setup, execution and release.
