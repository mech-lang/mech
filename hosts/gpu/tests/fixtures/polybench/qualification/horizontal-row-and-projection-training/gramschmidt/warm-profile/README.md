# Warm CPU attribution for the excluded Gram–Schmidt certificate

The carried-certificate compiler executes fewer instructions in the long projection blocks, but it issues more stack-addressed loads. Register pressure is a plausible contributor to the confirmed compiled-entry regression. The PC samples do not measure the latency of a single instruction or establish that the stack accesses explain the entire loss.

| Matched MINI warm diagnostic | Accepted | Carried certificate |
| --- | ---: | ---: |
| Generated code, complete-call samples | 91.7–91.9% | 91.2–91.4% |
| Generated code, prepared-entry samples | 93.1–93.4% | 91.5–93.1% |
| Stack-addressed load PCs, complete-call samples | 21.7–22.2% | 28.4–29.1% |
| Stack-addressed load PCs, prepared-entry samples | 21.4–22.5% | 28.0–29.0% |
| Executed stack-addressed loads, selected vector blocks | 10,976 | 12,054 |
| Executed nonstack loads, same blocks | 7,840 | 8,120 |
| Executed stores, same blocks | 8,036 | 4,116 |

The accepted pair of dot and residual blocks uses 56 stack-addressed loads per two-column tile. The candidate's joined block uses 61, repeated across 196 tiles. Those five additional loads account for 980 of the 1,078 extra stack-addressed loads. The 14 seed iterations add another 98. The remaining 280 extra nonstack load instructions come from the seed block. The dot and residual results remained bit-identical for all 2,100 output cells.

Projection source site 48 remains the largest directly attributed site. The accepted complete-call workers spent 54.8–56.2% of their samples there. The candidate spent 50.1–50.3%. The candidate's seed scan contributed approximately 0.8–1.0% of total sampled time across both boundaries. The generated numerical routine dominates all eight profiles. Stack-addressed instructions include stack input, local and spill slots, so the disassembly alone cannot classify every access as a register spill.

Each diagnostic worker made 60,000 warm calls at two sampling periods (127 and 223 µs). Arm order reverses at the second period. The prepared worker samples the generated function with heap and descriptors ready. The whole-call worker samples the ordinary measured host's argument binding, compute and cleanup segments; output validation and input restoration are outside its sampling stage. Numerical code comes from the exact matched Objects; every sampled process captured its live numerical bytes for independent verification. These are PC observations without scored elapsed times.

Run `python3 verify.py` to reconstruct the sorted source-site, hot-block and external-symbol counts alongside the executed stack memory tallies. `summary.json` includes per-period distributions and top instruction addresses. The archive includes the compiled Objects, relocation-checked loaded code, raw PC histograms, machine/source maps, annotated CFGs and profiling source.
