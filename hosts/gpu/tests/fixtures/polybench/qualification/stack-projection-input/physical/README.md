# Private normalization vector in a compact projection transition

The fresh baseline is the Deriche compiler at `e0216ca1c0`. The candidate puts a proved fixed-size F64 vector on the generated entry's stack and reuses the existing checked map emitter, transpose-as-vector view and projection transition. The values are private until the complete checked map succeeds. Bounds, escaping owners, and consumer uses outside the proved interval prevent admission. Bounded workspace takes the original source-allocation path and reports the original failure origin.

| Gram–Schmidt MINI, ordinary compact entry | Previous | Candidate |
| --- | ---: | ---: |
| Heap payload requests | 34 | 4 |
| Bytes requested cumulatively | 24,736 | 17,056 |
| Peak live heap payload | 17,312 | 17,056 |
| Live output bytes | 16,800 | 16,800 |
| Generated code bytes | 39,412 | 40,392 |
| Reported stack bytes | 29,520 | 30,304 |
| Object bytes | 41,576 | 42,632 |

The source-work Object recorded 30 stack maps and 600 materialized cells at site 34, zero requests at site 45 and 29 checked fast projection transitions at site 48. The score and instrumented Objects produced identical output words and heap totals. For the 6×4 renamed program, four additional vector allocations disappeared (8→4 requests, 800→544 B). The 160 B vector in the MINI proof accounts for part of the 784 B growth in the reported stack frame.

The native witnesses run both source and decoded forms with changed data, partial runs, shared borrowed storage, a late checked failure and a successful retry. Independent ordered arithmetic checks every finite output. Old and new Objects match bitwise on all successful outputs, including all 2,100 MINI words. Requesting one pivot beyond the matrix extent returns status 103425 at source 26 and publishes no outputs. Finite normalization, a zero norm, and late overflow compare against source replay and subsequent recovery. On zero norm and late overflow the arithmetic fallback yields the same result words, including nonfinite values. Eighty bounded calls cover zero, partial, and sufficient capacities with exact allocation and origin matching. The proof test rejects an otherwise similar program that uses the normalized vector after the consumer interval.

Run `python3 verify.py` to reconstruct the physical comparisons from the raw traces and replay the independent Gram–Schmidt reference. On arm64 macOS, `python3 verify.py --replay` also runs the archived workers and checks their output byte for byte. The archive includes compiler-source snapshots, driver SHA-256 values, ordinary and instrumented Objects, linked actors, original and generic program fixtures, per-case raw inputs and output, observer sources, Rust build/test logs, and reproduction scripts. The evidence in this folder contains untimed executions.
