# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| mvt | screen | whole | 1.827× | 1.672× | +9.30% | +1.02% to +22.50% |
| mvt | screen | entry | 1.152× | 1.031× | +11.75% | +8.50% to +38.21% |
| mvt | confirm | whole | 1.926× | 1.778× | +8.33% | +0.00% to +15.18% |
| mvt | confirm | entry | 1.316× | 1.250× | +5.31% | -1.25% to +16.94% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the shared backing for the pattern with two proved bias epilogues. MVT's compiled entry improved in two matched confirmations. Its complete-call estimate improved with uncertainty spanning zero. Every other compiled and linked worker in the final build matches release.

## Pooled matched comparison

| Boundary | Previous Mech/C | Paired Mech/C |
| --- | ---: | ---: |
| Complete call | 1.811× | 1.716× |
| Compiled entry | 1.306× | 1.172× |

Both results retain their own 16-byte-aligned payload view and registered owner. Each changed-case worker requests two logical result payloads. The paired code reduces physical allocations and releases from four to two. The qualifying workers matched the baseline word for word, including loss of funding, exceptional arithmetic, aliasing and empty geometries. Each runtime image whose Object imports the paired allocator includes its release handler. The other 29 final Objects and both complete-call and compiled-entry executables match release in original and decoded forms.
