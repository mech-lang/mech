# Accepted PolyBench checkpoint replay

The program inputs, strict C binaries, and thin-host compiled-entry boundary are fixed across a fresh replay of 190 accepted checkpoint records. These records represent 186 distinct 30-program Object sets. The first complete thin-host compiler is 5dbbe82d34. The latest numerical compiler is c780a6bd95, published at 460e8fe546.

All 396 distinct Mech Objects were relinked against the same current worker and runtime. The historical code and metadata came from qualification records and archived builds. Each Object returned bits identical to the other snapshots of its corresponding program. Using one runtime controls for runtime changes when comparing generated code.

Each of 24 randomized blocks measured every distinct Mech Object. Fresh samples of the corresponding strict C binary bracketed the Mech samples for each program. The reported ratio divides the Mech sample median by the C sample median. Group ratios are the equal-weight geometric means of the program ratios. Active set assignments follow the original freeze records or the reversed experiment publications.

| Population in original assignment | First thin-host Mech/C | Latest Mech/C |
| --- | ---: | ---: |
| Optimization | 5.074× | 0.837× |
| Holdout | 14.846× | 0.847× |
| All 30 | 8.679× | 0.842× |

The final replay has 25 of 30 ratios below 1×. Every final Mech and C binary matches the published parity campaign. The replay uses one 24-sample sweep, while the [parity campaign](../four-count-parity/) pools additional matched sweeps.

The original baseline compiler emitted thin-host Objects for zero of thirty programs in either source form. The source audit traces the missing lowering across the formal managed phase. Earlier managed measurements therefore keep their original clock.

The plan retains the scheduled population and artifact identities. The Objects archive contains the original Objects and the metadata used for relinking. The observations retain each measured call and binary identity. The results record every checkpoint vector and the evidence that identifies it. Run the included verify.py with Python 3 to verify the hashes, schedule, timings, ratios, and group means.
