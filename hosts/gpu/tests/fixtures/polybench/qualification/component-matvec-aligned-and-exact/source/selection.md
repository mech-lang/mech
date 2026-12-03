## Selected work

Both programs allocate 640 bytes of logical output. The aligned final buffers
reduce the process allocator requests from 22,080 bytes for BiCG and 22,096 bytes
for MVT to 960 bytes each. The two result owners remain independent. Injected
denial of either aligned reservation recovers through the original source
continuation and a subsequent call returns the same values.

The unrestricted wider tile improved MVT complete calls by 7.53% and slowed
BiCG by 18.01%. The complete-rectangle rule keeps BiCG's reached eight-column
loops. MVT moves from 100 to 80 reached row pairs, with zero stack traffic in
the counted loops. All sums keep their original term order.

Two independent confirmations against the published compiler, using the same
runtime, improved MVT complete calls from 1.983× to 1.725× C (+14.96%). BiCG
moved from 1.075× to 1.099× C (−2.17%), with an interval spanning zero. MVT's
compiled entry moved from 1.299× to 1.423× C (−8.72%). Selection prioritizes the
repeatable complete-call improvement. The runtime crossover reproduces all
nine earlier complete-call wins in its pooled measurements. It uses
byte-identical compiler Objects across the two runtimes.

The full optimization run confirmed MVT at 2.091× to 1.836× C (+13.90%) on complete calls. Cholesky and Deriche measured at or above parity in that same-runtime run with identical A and B executables. Pooling all four old-runtime versus current-runtime confirmations with fixed worker identities put all nine earlier winners below C, including Cholesky at 0.997× and Deriche at 0.987×.
