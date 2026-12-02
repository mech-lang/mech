# Fused matrix-product epilogue

The compiler computes a sole-use ordered F64 matrix product and its source pointwise epilogue in a single output traversal. The unchanged GEMM program was the only optimization-set program with changed Objects in either form. The ordinary host and runtime sources, current-input packet, Rust flags and cache preparation matched between compiler arms.

| Stage | Previous complete / C | New complete / C | Speedup | Direct kernel / pinned C |
| --- | ---: | ---: | ---: | ---: |
| screen | 1.217× | 1.379× | -11.78% | 0.669× |
| confirm | 1.215× | 1.362× | -10.83% | 0.650× |

The confirmation classified the complete-call comparison as inconclusive. Its 95% interval for speedup is -29.71% to +18.45%.

Complete Mech calls include binding the ordinary packet, preparing the result packet and storage context, allocating temporaries and outputs, computation, and reclaiming owned storage. The timer pauses between computation and reclamation to validate the visible result. Published C reuses its input/output C matrix and needs no scratch allocation. The harness restores that matrix before matched cache preparation. Its complete interval covers the published kernel.

The direct Mech kernel receives the input packet and caller-visible output storage. It checks current geometry on every invocation. Pinned strict C starts with its published buffers prepared. The previous source is the reviewed automatic-product compiler, which has no direct symbol for this GEMM graph.

Each screen and confirmation consists of 24 observations per actor in four six-block epochs. Directories contain stage plans, ordered measurements, bootstrap intervals and archives with the timed workers, Objects, C controls and raw stdout. The separate prepared-system comparison times the ordinary entry with its host context ready.

Matched source-work counters in both forms show 2,000 to 500 materialized cells, four to one payload requests, 16,000 to 4,000 cumulative bytes and 12,000 to 4,000 peak bytes. The fused path writes all 500 visible cells at the final source operation. All 30 unchanged programs passed untimed output validation in original and decoded forms on both compilers.

The measured candidate is pinned to source commit `3609154d4e1b9a39a54c26b69afa20d5e9b3b1a7`. The driver hashes are `cc9af67c47f88270189094c39b9ab9bd9cf9e23d80c111ccc3f9953bd80787db` and `180b249e0c7f9f4d09a74881bfc6daaa2923c41249cb07138591a181cb6e8ef4`. The exact build and host-source identities are recorded in build-receipt.json and host-identity.json.
