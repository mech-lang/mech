# Shared matrix-vector bias experiments

Each experiment compares MVT against the register-seeded compact compiler at `675eacaf8dca95bec303bb2c274c5475311d30fc` with its own fresh Mech A/B and strict C triples. The complete-call clock includes preparation and cleanup. The compiled-entry clock starts with the input descriptors and heap ready. Both clocks exclude output validation.

| Candidate | Timing boundary | Previous → current Mech/C | Speedup | 95% paired interval |
| --- | --- | ---: | ---: | ---: |
| Both biases with a separate cursor | Complete call | 1.967× → 1.936× | +1.63% | -12.14% to +15.56% |
| Both biases with a separate cursor | Compiled entry | 1.425× → 1.561× | -8.76% | -16.36% to -2.10% |
| Both biases with a shared cursor | Complete call | 2.163× → 2.050× | +5.52% | -7.37% to +13.72% |
| Both biases with a shared cursor | Compiled entry | 1.406× → 1.453× | -3.23% | -12.04% to +4.24% |
| Reverse bias only | Complete call | 1.984× → 2.129× | -6.80% | -15.93% to +10.37% |
| Reverse bias only | Compiled entry | 1.475× → 1.508× | -2.19% | -15.99% to +8.12% |

The accepted compiler is the register-seeded revision. The separate cursor incurred a confirmed compiled-entry slowdown. The shared cursor restored the register-only forward loop, with paired intervals spanning zero at both timing boundaries. The reverse-only schedule kept both bias computations vectorized. Both of its complete-call probes favored the register seed and their intervals span zero.

The two complete fusions removed 80 result-word reads and 80 stores per MVT call. The first introduced 40 stack spills and 40 reloads of the bias cursor. The fixed displacement eliminated that cursor traffic. Both full fusions used 60 bias-add instructions per call, compared with 40 in the baseline. The reverse-only schedule removed 40 result-word reads and 40 stores with 40 bias-add instructions. Instruction counts agree between the original and decoded Objects. Both forms passed the exact-output witnesses. BiCG retained identical linked workers in each experiment. The raw comparisons use the optimization set only.

### Row blocks

The current eight-column schedule keeps reverse sums in registers and saves forward partial sums between column tiles. A row-block schedule can retain all forward sums for the block and save reverse partials between blocks. Each output uses the same ordered terms. This schedule also rereads the weight vector once per row block.

| Program | Register rows | Eliminated forward loads and stores | Added reverse loads and stores plus repeated weight reads | Net words removed |
| --- | ---: | ---: | ---: | ---: |
| MVT | 8 | 320 | 480 | -160 |
| MVT | 12 | 320 | 360 | -40 |
| MVT | 16 | 320 | 240 | +80 |
| BiCG | 8 | 504 | 570 | -66 |
| BiCG | 12 | 504 | 342 | +162 |
| BiCG | 16 | 504 | 228 | +276 |

The row-block counts follow from the two loop schedules. They include one matrix read per cell in both schedules and exclude register spills. A 16-row block is the first listed shape with fewer predicted memory words for both programs. Its generated code would need to demonstrate that the larger set of forward accumulators stays in registers.

The timing archives include workers, raw process receipts, storage witnesses, source patches and instruction counts. [Separate cursor](separate-cursor/README.md) · [Shared cursor](shared-cursor/README.md) · [Reverse only](reverse-only/README.md)
