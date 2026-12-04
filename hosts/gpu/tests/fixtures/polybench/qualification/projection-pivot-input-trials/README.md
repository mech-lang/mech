# Reuse the loaded pivot column

The compiler proves that the ordered square reduction and normalization read the same column of the same private bank. The root is the only predecessor of the division and the checked fold is the only predecessor of the root. Both trials forward the already-loaded cells. The packed route squares two cells together and adds the rounded products in their original order.

Original and decoded artifacts matched the previous compiler on finite inputs, partial traversals, aliased inputs, allocation denials and arithmetic replay. A renamed seven-row program uses the same proof. A norm over a different column retains the existing loads.

| Ordinary trial | Complete call / C | Compiled entry / C | Removed data loads | Change in stack words moved |
| --- | ---: | ---: | ---: | ---: |
| Scalar | 1.892× → 1.815× (+4.24%) | 1.562× → 1.860× (-16.02%) | 600 | -30 |
| Packed | 1.947× → 1.997× (-2.50%) | 1.583× → 1.734× (-8.71%) | 600 | -30 |

## Matched-address tests of scalar forwarding

The link diagnostic preserved the measured compiler Objects and set the allocation helper, ordinary entry and private numerical phase to common addresses. These were diagnostic links using the original clocks.

| Comparison | Boundary | Previous / C | Current / C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| First | entry | 1.874× | 1.705× | +9.91% | +3.97% to +25.20% |
| First | whole | 1.926× | 1.901× | +1.29% | -9.22% to +10.29% |
| Second | entry | 1.892× | 1.868× | +1.29% | -1.59% to +8.78% |
| Second | whole | 1.836× | 1.836× | +0.01% | -5.61% to +5.81% |

The ordinary scalar compiled-entry regression reversed in the matched-address diagnostic. The specific processor or linker interaction remains unresolved.

## Scalar compared with packed forwarding

The ordinary scalar and packed workers already place the allocation helper, entry and numerical phase at the same addresses. This comparison holds that placement fixed and varies the pivot representation.

| Comparison | Boundary | Scalar / C | Packed / C | Speedup | 95% interval |
| --- | --- | ---: | ---: | ---: | ---: |
| First | whole | 1.994× | 2.102× | -5.12% | -14.47% to +1.15% |
| First | entry | 1.910× | 1.789× | +6.73% | +0.66% to +15.53% |
| Second | whole | 1.976× | 2.030× | -2.67% | -10.91% to +3.08% |
| Second | entry | 1.838× | 1.765× | +4.10% | -0.01% to +20.46% |

The published compiler retains its existing projection schedule.

Run `python3 verify.py` to check the executable fingerprints and recompute the paired optimization results.
