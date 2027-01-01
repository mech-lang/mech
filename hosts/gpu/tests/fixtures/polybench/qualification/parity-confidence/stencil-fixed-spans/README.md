# Admit equal-length stencil spans together

The exact borrowed vector stencil uses a common range for both initialized seed spans and its unpublished destination. It checks the least source capacity, the largest biased base, all descriptor differences, and the three fixed-size disjointness predicates before any seed read. The ordinary source entry still handles cases outside the proof.

The complete call executes 71 instructions before the first seed read where the retained entry executes 93. The packed magnitude guard takes 35 instructions instead of 64. Seed and result movement uses seven paired vector instructions in place of fourteen single instructions in each direction. The numerical loop moves its second zero test to a single conditional backedge and keeps the original 28 packed multiplications and 56 additions per iteration.

Two sampling intervals on byte-identical retained entry code collected 3,316 in-entry samples. Of these, 3,097 reached the stencil recurrence and 219 reached preparation or publication. The sampling run supplied diagnostic evidence and its observations are separate from the fixed timing comparison.

All 30 original and decoded programs qualified. Four direct shapes passed 216 original and decoded exact result and refusal checks. They cover larger source capacity, exact bound values, signed zeros, nonfinite values, overlap, misaligned destination, and a wrapping source span. Two additional shapes retain ordinary entries. Only Jacobi 1D workers differ in the timed comparisons.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.799× | 0.796× | 29/30 | 29/30 |
| Compiled entry | 0.830× | 0.827× | 28/30 | 29/30 |

| Jacobi 1D boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.892× | 0.832× | +7.16% | 0.698×–1.016× | -9.41% to +29.11% |
| Compiled entry | 0.934× | 0.932× | +0.20% | 0.853×–1.101× | -10.04% to +8.37% |

The accepted compiler keeps the previously retained stencil lowering.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/stencil-fixed-spans --study stencil-fixed-spans
```
