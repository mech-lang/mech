# Carry ordered dot operands one term at a time

The paired dot candidate eliminated the measured inner address multiplies. Doitgen’s prepared confirmation slowed from 0.721× to 1.864× strict C and 3mm from 1.833× to 3.033×. In reached blocks, Doitgen replaced 5,760 broadcast loads with a scalar load and broadcast. The 3mm loop did the same for 10,800 broadcasts. The numerical body grew from 892 to 1,516 bytes in Doitgen and 2,684 to 4,604 bytes in 3mm. Finite live-outs are bit-identical on both compilers.

Warm sampling did not reproduce the fresh-process loss. The live captured Mach-O code confirms that the two largest warm hotspots remain the ordered matrix products. Exact attribution of the fresh-process penalty remains open.

The revised emitter uses a single term on each loop iteration, carrying the validated addresses between iterations. It keeps each broadcast adjacent to its load and first use, lets each row’s sum advance independently, and preserves the original floating-point order. The changed optimization executables are enumerated before timing. Original and decoded correctness spans all 30 programs.
