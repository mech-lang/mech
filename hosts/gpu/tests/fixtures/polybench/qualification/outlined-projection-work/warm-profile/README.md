# Warm profile of an ordinary outlined projection

Both compilers executed the same fixed Gram–Schmidt workload 15,000 times per profiling process. The sampler alternated compiler order at two nonharmonic periods, 127 and 223 µs. Four ordinary, complete-call stage-one profiles and four prepared-entry profiles captured the bytes that actually ran. Source annotations reproduced each frozen Object; runtime captures matched the linked executable with the expected symbol positions and Object relocations.

| Share of warm stage-one PCs in the paired dot and residual blocks | Previous | Outlined |
|---|---:|---:|
| Complete, 127 µs period | 37.50% | 34.21% |
| Complete, 223 µs period | 37.96% | 34.51% |
| Prepared entry, 127 µs period | 42.06% | 33.97% |
| Prepared entry, 223 µs period | 36.93% | 31.75% |

The candidate moved the projection into the local function at Object offset 0. The public entry starts at 0xe00. Its call at 0x32f8 is followed by a nonzero status branch at 0x32fc. The helper saves and restores FP/LR and D8–D15, and reserves 176 local stack bytes. The five pair stores and five pair loads execute once per admitted pivot, 29 times each per call. The direct argument/call/status sequence at [0x32cc,0x3300) had zero samples in all four candidate profiles. The helper prologue and success epilogue took 0–0.41% of samples; the rollback block received zero samples. Each candidate worker returned the checked output and normal source-work witnesses separately verified the ordinary replay target.

The integral number of stack-addressed loads fell from 23,975 to 14,417; stores rose from 6,524 to 6,667 across the public entry and helper. Reduced instruction counts coexisted with a slower complete-call confirmation. The warm profiles show no concentration of PCs in argument passing or the prologue that would explain that gap. They measure sample proportions, not absolute latency or instruction-cache events. Initial-call effects and unobserved code layout effects remain unresolved.
