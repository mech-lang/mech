# Execute the proved row suffix inside a single loop

The paired-cell compiler computes two row updates together. The source
transition between pairs still reloads the row facts and reenters the
same fold. Keep the checked bank and stationary row in the compiled loop
until the first ordinary tail or the row boundary. Advance the neighboring
operand pointer with the pair. Check both cells before either is stored.

A checked miss resumes the source fold at the first cell of the current
pair, using the current bank from earlier pairs. The synthetic overflow
case reaches that continuation after publishing one prior pair in the
same row. The existing source latch advances out of the last stored pair.
Use strict C controls and freshly timed previous/pair/whole-row actors.
