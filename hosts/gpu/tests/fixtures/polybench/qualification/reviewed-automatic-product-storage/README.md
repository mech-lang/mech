# Reviewed automatic product storage

Both compilers ran on the same host with independently prepared original and decoded Objects. The ordinary Mech hosts used the same source, packet and build flags. Ratios are Mech/C. A ratio below 1 means Mech ran faster. Speedup is 100 × (previous Mech time / new Mech time − 1).

| Program | Stage | Previous complete / C | New complete / C | Speedup | Direct kernel / pinned C |
| --- | --- | ---: | ---: | ---: | ---: |
| 3mm | screen | 1.382× | 1.630× | -15.24% | 1.113× |
| 3mm | confirm | 1.692× | 1.985× | -14.75% | 1.103× |
| doitgen | screen | 1.063× | 1.064× | -0.02% | 0.643× |
| doitgen | confirm | 1.034× | 1.065× | -2.84% | 0.609× |

Complete calls start with the external input arrays available. The timer includes binding the ordinary ABI packet, preparing the result packet and storage context, allocating output and temporary storage, running the computation, and reclaiming owned storage. The timer pauses after computation while the harness validates the live-outs, then resumes for reclamation. The direct kernel includes current-geometry checks and compiler-managed scratch. Its strict-C control starts with the published C buffers prepared. B1 exposes the ordinary entry only, so the direct-kernel column has one Mech arm.

The 95% speedup intervals span zero for every complete-call comparison. Doitgen’s direct kernel finished below C in both stages. The 3mm kernel’s confirmation interval was above C.

Each stage used 24 observations per actor, balanced within four six-block epochs. The harness prepared the same 33,556,480-byte cache flush before each timed invocation. Stage directories preserve the plan, individual observations, result intervals and a raw archive containing the timed binaries, Objects and stdout. Calculations in verify-and-package.py replay the schedules, verify outputs and recompute the bootstrap estimates. The prepared-system directory records the separately scored ordinary compact entry.

The all-30 directories contain untimed original/decoded correctness and complete live-outs for both compilers. The linked-work directories contain separate invocation counters. The review directory includes the independent B1 comparator, pre-correction reproductions and corrected results. The optional-workspace directory covers separate deployment validation on the same Objects.

Compiler source was built at `6a7d135609d0da9baac14d3219a66e989fa5198d`. Driver SHA-256 values are `5b9cb21e14cba6e579c5078dae42c0a0d140fda220b3d9062dc9fa93e3965ef2` for B1 and `cc9af67c47f88270189094c39b9ab9bd9cf9e23d80c111ccc3f9953bd80787db` for the reviewed compiler. The build arguments and file hashes are in build-receipt.json. A pre-existing unsafe-audit finding is detailed in focused/audit-unrelated.txt.
