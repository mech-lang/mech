# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| bicg | screen | whole | 0.916× | 1.000× | -8.46% | -15.00% to +9.68% |
| bicg | screen | entry | 0.988× | 0.937× | +5.45% | -17.21% to +9.83% |
| bicg | confirm | whole | 0.988× | 0.987× | +0.03% | -11.35% to +6.51% |
| bicg | confirm | entry | 0.933× | 0.920× | +1.43% | -5.86% to +9.76% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Keep this broader paired-output comparison for evidence. BiCG's entry effect was inconclusive, and the complete-call estimate moved toward parity. The final compiler uses its previously qualified separate result allocations.

## Pooled matched comparison

| Boundary | Previous Mech/C | Paired Mech/C |
| --- | ---: | ---: |
| Complete call | 0.977× | 0.999× |
| Compiled entry | 0.946× | 0.890× |

Both results retain their own 16-byte-aligned payload view and registered owner. Each changed-case worker requests two logical result payloads. The paired code reduces physical allocations and releases from four to two. The qualifying workers matched the baseline word for word, including loss of funding, exceptional arithmetic, aliasing and empty geometries. Each runtime image whose Object imports the paired allocator includes its release handler. The other 29 final Objects and both complete-call and compiled-entry executables match release in original and decoded forms.
