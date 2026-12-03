# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| cholesky | screen | whole | 0.969× | 0.962× | +0.73% | -4.76% to +5.78% |
| cholesky | screen | entry | 0.874× | 0.915× | -4.46% | -9.21% to +1.41% |
| cholesky | confirm | whole | 0.969× | 0.966× | +0.35% | -4.14% to +6.61% |
| cholesky | confirm | entry | 0.894× | 0.874× | +2.21% | -1.48% to +7.41% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the ordered SIMD prefix and single pre-store group validation after Cholesky complete calls measured below strict C in both optimization-only confirmations.

Accumulating independent row prefixes in SIMD lanes saves 3,912 reached instructions per call with the same loads and ordered terms. Validating the four corrections together reduces the group's reached finite checks from 1,296 to 162 per call while preserving all 648 divisions and stores. Both source and decoded forms match exact results and failure origins, including late overflow, infinite and NaN quotients, and allocation denial.
