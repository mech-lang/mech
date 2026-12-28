# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 1.358× | 1.230× | +10.37% | +5.69% to +21.81% |
| correlation | screen | entry | 1.470× | 1.359× | +8.17% | +4.87% to +13.35% |
| correlation | confirm | whole | 1.338× | 1.165× | +14.81% | +10.15% to +19.35% |
| correlation | confirm | entry | 1.519× | 1.356× | +12.04% | +8.53% to +15.42% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

The combined change confirms improved Correlation complete-call and compiled-entry performance and removes three traced allocations, with the original outputs and existing parity actors verified. Selected by optimization-only evidence.

## Reached work

The combined compiler uses five payload allocations in Correlation, down from eight. The allocations total 14,112 bytes, down from 21,728, with peak payload falling from 14,560 to 13,440 bytes. The ordered sum and mean have no intermediate vectors. The normalization division performs the same 896 stores into the existing private bank. The separate square-to-deviation fusion and strict arithmetic follow their original compiler routes.

Both native forms reproduce the reference outputs. The focused call matrices cover each reduction axis, operand order, signed zero, NaN, empty dimensions, aliased and caller-owned inputs, source allocation denial, and recovery. All 30 programs qualify in source and decoded form. The five existing faster complete-call worker pairs match byte for byte.

[Isolated reuse receipt](../component-pointwise-division-reuse/README.md)
