# GEMM complete-call attribution

The matched release workers in this diagnostic were the same binaries as the primary GEMM study. Separate workers introduced an extra clock boundary between host setup and the ordinary entry. The new split worker measured 0.696× its uninstrumented counterpart. That perturbation prevents using the split result to assign a cause to the observed fresh-process regression.

Within the instrumented candidate, the compiled entry accounted for 92.8% of the complete call, bind/setup for 2.0%, and release for 4.6%. These are separately estimated medians. The compiled entry includes geometry checks, allocation, computation and publication. Host setup lasts only a few clock ticks. The entry measurement combines allocator time, arithmetic and storage placement.

A separate warmed 128-call throughput comparison used restored inputs and validated every output. Previous and fused ordinary execution measured 0.600× and 0.440× C respectively, a +36.4% throughput gain (95% interval +35.2% to +37.1%). The fresh-process single-call comparison remains the primary measurement. The warmed figures answer a different question.
