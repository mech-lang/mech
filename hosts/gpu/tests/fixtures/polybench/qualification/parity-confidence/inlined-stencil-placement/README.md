# Preserve instruction placement through inlining

The Cranelift inliner now transfers source-placement hints to the copied instructions. This lets independent stencil arithmetic stay grouped when the borrowed vector phase is inlined. A focused regression test checks that a placed vector addition remains marked after the call disappears.

The continuing loop retains 56 packed additions and 28 packed multiplications in source order. Its dependence schedule changes at each boundary. The Apple M1 instruction model estimates 3,457 cycles for 100 continuing iterations, down from 3,738. Those are model results. The fixed comparison below is the runtime evidence.

All 30 original and decoded programs qualified. Four direct shapes passed 216 original and decoded exact result and refusal checks, and two further shapes kept their ordinary entries. Only Jacobi 1D workers differ in timing.

One fixed comparison used 144 matched timing triples per case and boundary. Each parity result uses the upper end of its two-sided 95% interval.

| Boundary | Previous full set | Current full set | Previous confirmed | Current confirmed |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.794× | 0.798× | 29/30 | 30/30 |
| Compiled entry | 0.824× | 0.824× | 29/30 | 30/30 |

| Jacobi 1D boundary | Previous Mech/C | Candidate Mech/C | Matched speedup | Candidate 95% interval | Speedup 95% interval |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.811× | 0.847× | -4.17% | 0.802×–0.986× | -14.64% to +12.27% |
| Compiled entry | 0.931× | 0.873× | +6.64% | 0.811×–0.955× | -2.85% to +13.68% |

Compiler commit `38373ecb6ea23a8856168c5e5904cca962b362b3` retains instruction-placement hints when inlining.

All 60 upper endpoints are strictly below C. The closest complete call is Gemver, with an upper endpoint of 0.998340851×. The closest compiled entry is 2mm, at 0.991768914×. 2mm used identical Mech executables in both arms and cleared the compiled-entry threshold in both arms. The paired Jacobi speedup intervals include zero, and the parity results compare each candidate boundary directly with C.

```sh
python3 scripts/report-polybench-confidence.py hosts/gpu/tests/fixtures/polybench/qualification/parity-confidence/inlined-stencil-placement --study inlined-stencil-placement
```
