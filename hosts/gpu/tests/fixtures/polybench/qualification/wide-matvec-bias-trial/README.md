# Biases in the final shared matrix-vector stores

The eligible dense paired-row schedule applies each proved F64 bias after the corresponding ordered product is complete. The reverse bias goes into each completed column tile. The forward bias goes into the final column tile's paired row stores. Both original operand orders and positive-zero initialization are preserved. Other admitted geometries use the original separate operations.

The reached code removes 40 paired result loads, 40 paired result stores, and 45 integer comparisons per MVT call. It keeps all 1,600 paired multiplies and 1,640 paired additions, with the same vector stack traffic. The original and decoded executions match bit for bit in the compact worker and the edge harness. The 29 other benchmarks retain the same Objects and linked timing workers.

The first two matched confirmations showed faster complete calls and slower compiled entry. Two additional matched confirmations with the same actors resolved neither effect. The pooled entry ratio stays below C. The selected compiler remains the terminal-owner revision.

Selected compiler source commit `40d26c5ca4c976b3cb1c3bdc0183902736eba104`. Each component uses at least two independent 24-block confirmations with fresh strict C measurements. Targeted edge invocations compared original and decoded forms on variable geometry, exceptional terms, signed zero, bounded storage, and allocation denial. The scope audit qualified all 30 original and decoded programs per arm. Component timing covered changed optimization actors.

| Candidate | Program | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Paired 95% interval | Candidate/C 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Apply both biases in the completed vector stores | MVT | Complete call | 1.218× | 1.222× | -0.32% | -4.60% to +5.27% | 1.148× to 1.274× |
| Apply both biases in the completed vector stores | MVT | Compiled entry | 0.830× | 0.844× | -1.73% | -9.21% to +3.12% | 0.800× to 0.894× |

Run `python3 verify.py` to check the preserved artifacts and recompute the intervals.
