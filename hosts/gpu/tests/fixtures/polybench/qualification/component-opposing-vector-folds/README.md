# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| durbin | screen | whole | 1.474× | 1.384× | +6.55% | -5.18% to +15.17% |
| durbin | screen | entry | 1.773× | 1.484× | +19.43% | +12.00% to +26.56% |
| durbin | confirm | whole | 1.549× | 1.319× | +17.48% | +7.30% to +26.48% |
| durbin | confirm | entry | 1.785× | 1.400× | +27.45% | +13.78% to +38.34% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retained after both isolated confirmations and the assembled comparison improved. The checked fallback stays inside the same private phase and preserves the original allocation counts for nonfinite inputs.

## Reached work and recovery

The compact phase reaches 39 nonempty Durbin dots. The existing SIMD kernel packs two adjacent multiplications, reverses the backward bank's two lanes and emits two ordered scalar adds. The finite MINI schedule runs 380 paired multiply iterations and 20 scalar tails. The original and decoded outputs match strict C on the ordinary and changed inputs.

The initial prototype returned from the phase on a nonfinite dot and incurred 37 or 38 payload requests in the infinity and NaN witnesses. The final implementation resumes the same checked fold inside the phase. It preserves the baseline output bits, statuses and allocation counters across finite and nonfinite inputs, geometry and resource refusals, aliased loans, either reversed operand, and an unselected forward-only source. The reached phase includes the existing checked fold as a cold alternative.
