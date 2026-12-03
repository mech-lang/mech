# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 2.060× | 1.833× | +12.40% | -1.54% to +20.32% |
| bicg | screen | whole | 1.072× | 1.082× | -1.00% | -7.83% to +10.47% |
| mvt | screen | entry | 1.298× | 1.447× | -10.29% | -14.85% to +1.05% |
| bicg | screen | entry | 1.051× | 1.013× | +3.83% | -3.45% to +10.55% |
| mvt | confirm | whole | 2.050× | 1.763× | +16.34% | +4.60% to +30.52% |
| bicg | confirm | whole | 1.084× | 1.145× | -5.28% | -14.06% to +4.38% |
| mvt | confirm | entry | 1.375× | 1.469× | -6.38% | -16.03% to +0.00% |
| bicg | confirm | entry | 1.119× | 1.092× | +2.43% | -10.32% to +12.48% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the confirmed MVT complete-call gain with the exact-rectangle kernel and aligned storage. The private owners and all original source boundaries are preserved.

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
