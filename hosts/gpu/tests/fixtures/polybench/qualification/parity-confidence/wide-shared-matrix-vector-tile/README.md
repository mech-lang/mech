# Wider exact shared matrix-vector tiles

The native compiler selects complete wider column tiles when it has already guarded the exact matrix shape. The tile budget leaves SIMD registers for the row factors, matrix cells and temporaries. Each pair of matrix loads completes its ordered forward and reverse updates before later pairs add live registers.

On the measured MVT geometry, the forward partial sums use 40 fewer vector loads and 40 fewer vector stores. Sharing factors across the wider tile removes 40 additional vector loads. The reached tile loops contain no stack accesses. The borrowed entry is 2,336 bytes, down from 3,632.

Only MVT changed its native Object. All 30 original and decoded fixtures qualified. Another 1,704 calls matched the published compiler and checked the two proved geometries, signed zero, nonfinite values, wrong shapes and allocation refusal.

One fixed comparison used 144 matched timing triples per benchmark and boundary. For each unchanged program, both Mech arms launched the same physical executable.

| MVT boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Compiled entry | 0.816× | 0.920× | -11.33% | 0.868×–0.987× |
| Complete call | 1.061× | 1.113× | -4.64% | 1.033×–1.194× |

The accepted compiler continues to use the narrower schedule.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/wide-shared-matrix-vector-tile --study wide-shared-matrix-vector-tile
```
