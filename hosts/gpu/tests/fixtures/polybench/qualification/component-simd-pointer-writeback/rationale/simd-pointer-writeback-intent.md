# Fuse vector memory accesses with loop pointer updates

The previous counted Durbin kernel executes eleven instructions for each pair. The pinned strict C kernel executes nine, including two normal-pointer vector loads with writeback. The same typed arithmetic remains across all arms.

Select vector load and store writeback when the vector access uses the unadjusted address and the final intra-block use of that logical address is a signed nine-bit pointer step. Keep the memory access, source location and trap code in the same position. Tie the writeback address result to the base register with a register-allocation reuse constraint. The machine pass is confined to verified zero-tested loop blocks.

In the ordered reversed dot, carry the low address of the vector and restore the logical term offset for a scalar remainder. The source does not change. Check the exact instruction sequence and output bits on both forms, count reached pairs, and time all changed optimization actors before any holdout timing.
