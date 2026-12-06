# Place borrowed stencil results in the caller's output

Previous compiler `738509d277b66b5dd0916b0ce6cd864df4b12dc4`. A heap-independent borrowed vector phase can use the existing caller-output ABI when its complete terminal writes the result and its borrowed banks cover every input array descriptor. Admission checks the current shape, the destination's capacity and alignment, and disjointness from the inputs and argument packet. Refusal leaves the destination untouched.

The complete-call adapter derives the destination size from the emitted matrix output layout. Both arms use the same adapter and clock. The adapter creates the input packet and caller destination inside the measured call.

On Jacobi 1D the caller-output entry removes the inline owner reservation and reclamation. Concrete runtime payload requests go from 1 to 0 and peak charged payload goes from 240 B to 0 B. Both calls use zero global allocator requests. The admitted caller-output entry executes without runtime calls. It uses 1,412 code bytes and a 240 B native frame, compared with 1,528 code bytes and a 304 B native frame in the ordinary entry. The ordinary entry's emitted instruction bytes match exactly across compilers in both forms. [Call work](call-work.json) · [Direct witnesses](direct-witnesses.json)

| Jacobi 1D, four matched sweeps | Previous Mech/C | Current Mech/C | Speedup | 95% speedup interval |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 1.1731× | 0.9472× | +23.85% | +11.79% to +35.07% |
| Compiled entry | 0.8526× | 0.8502× | +0.28% | -6.41% to +8.34% |

The two focused complete-call ratios were 0.8750× and 0.9170×. The two full sweeps measured 1.0022× and 1.0011×. Compiled entry stayed below C in all four sweeps. [Pooled results](pooled.json) · [Full scores](scores.json)

| Optimization set | Previous complete / C | Current complete / C | Previous entry / C | Current entry / C | Complete-call wins, previous → current | Entry wins, previous → current |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| First full match | 0.9168× | 0.8927× | 0.8363× | 0.8363× | 10/15 → 11/15 | 14/15 → 12/15 |
| Second full match | 0.8967× | 0.9006× | 0.8495× | 0.8401× | 9/15 → 11/15 | 14/15 → 14/15 |

Jacobi 1D is the sole changed Object and linked timing worker. [Matched actor identities](integration-repeat/plan.json)

| Latest full match | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| gemver | 1.0711× | 0.6980× |
| adi | 1.0175× | 1.0347× |
| jacobi-1d | 1.0011× | 0.8640× |
| trmm | 1.0002× | 0.6995× |
| symm | 0.9997× | 0.9487× |
| fdtd-2d | 0.9939× | 0.9584× |
| jacobi-2d | 0.9799× | 0.8749× |
| floyd-warshall | 0.9528× | 0.9347× |
| ludcmp | 0.9290× | 0.9620× |
| syr2k | 0.8850× | 0.8313× |
| heat-3d | 0.8682× | 0.8442× |
| syrk | 0.8080× | 0.5759× |
| trisolv | 0.7859× | 0.8984× |
| lu | 0.6945× | 0.6893× |
| gesummv | 0.6529× | 0.9385× |

All 30 programs pass strict C and match preceding compiler output bits in original and decoded form. The existing multi-matrix caller-output entry also passed an untimed linked check on both Gram–Schmidt forms. Direct vector witnesses cover three alternate admitted shapes, original and decoded emission, zero and varied sweep counts, signed-zero input, the inclusive magnitude bound, safe input aliasing and adjacent spans. Capacity, geometry, selectors, ownership, nonfinite seeds and overlapping or invalid destinations exercise refusal before any store. [Suite qualification](qualification.json) · [Ordinary boundary checks](phase-edges.json) · [Direct witnesses](direct-witnesses.json)

The frozen December 5 parity holdout reference is 15/15 below C at each boundary. [Frozen measurements](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)
