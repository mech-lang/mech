# Durbin code generation comparisons

The measured compact recurrence uses an automatically placed private bank. The three candidates share the original Mech source and strict C controls. All comparisons below use the optimization set.

| Comparison | Complete call, previous → current | Speedup | Compiled entry, previous → current | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Two reflected pairs in SIMD lanes, first confirmation | 1.195× → 1.208× | −1.03% | 1.274× → 1.210× | +5.31% |
| SIMD updates with a shared source division, pooled across four windows | 1.210× → 1.175× | +3.03% | 1.292× → 1.283× | +0.72% |
| Share the division with the SIMD schedule fixed, direct confirmation | 1.200× → 1.175× | +2.14% | 1.210× → 1.307× | −7.43% |
| Share the division with the scalar schedule, pooled across two confirmations | 1.299× → 1.213× | +7.03% | 1.224× → 1.256× | −2.51% |

The SIMD and shared-division integration entry slowed 7.53%. An independent comparison of the same executable hashes estimated a 7.47% entry gain with uncertainty. Holding the SIMD schedule fixed yielded a negative entry estimate in both its screen and its confirmation. Across the four windows comparing the combined kernel with the accepted compiler, the pooled interval was −1.18% to +8.37% for complete calls and −3.20% to +3.57% at entry. The scalar schedule with the shared division produced the strongest complete-call confirmations. Its entry estimate remains uncertain. [SIMD only](simd-only/README.md) · [SIMD and shared division](simd-shared-division/README.md) · [First recheck](simd-shared-division-recheck/README.md) · [Integration recheck](integration-entry-recheck/README.md) · [Division placement on the same SIMD schedule](division-placement-with-simd-fixed/README.md)
