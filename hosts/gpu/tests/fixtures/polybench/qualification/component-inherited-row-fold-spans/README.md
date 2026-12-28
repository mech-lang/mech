# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| cholesky | screen | whole | 1.555× | 1.528× | +1.74% | -2.91% to +6.15% |
| cholesky | screen | entry | 1.375× | 1.342× | +2.50% | -2.03% to +5.22% |
| cholesky | confirm | whole | 1.556× | 1.517× | +2.53% | +0.66% to +4.65% |
| cholesky | confirm | entry | 1.462× | 1.429× | +2.31% | -0.67% to +4.46% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retained after a verified 2.53% isolated complete-call improvement and a 6.58% gain in the assembled comparison. Runtime row bounds and bounded source behavior are preserved.

## Reached work and recovery

A single checked compact phase runs 780 nonempty Cholesky row folds. The linked phase formerly checked the same three shape fields, nonnull address and address-span overflow at both fold sites. Its caller now establishes those five facts once on the stable writable matrix bank. Row indices, prefix bounds, arithmetic and cold handoff are unchanged. The phase body falls from 1,088 to 976 code bytes.

The linked original and decoded checks cover the normal matrix, a rectangular carrier, a separate immutable captured matrix, zero and partial prefixes, geometry refusal, nonfinite results, and bounded-resource denials. Output words and failure origins match the previous compiler.
