# Paired changed-case measurements

All comparisons use fresh compiler A/B/strict C samples on the source-declared optimization cases. The ordinary whole-call interval includes setup from already available inputs, compute and final cleanup. The prepared entry starts with bound packets and the heap ready. The C denominators are respectively the complete C procedure and the strict upstream kernel on prepared arrays. Both boundaries exclude output verification. No holdout samples were taken.

| Case | Phase | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| correlation | screen | whole | 1.084× | 0.976× | +11.02% | +4.58% to +19.22% |
| correlation | screen | entry | 1.173× | 1.005× | +16.73% | +7.40% to +24.04% |
| correlation | confirm | whole | 1.042× | 0.953× | +9.33% | +5.31% to +17.71% |
| correlation | confirm | entry | 1.112× | 0.932× | +19.36% | +12.31% to +26.09% |

Each phase uses 24 balanced triples of two compiler readings and one C reading. The 95% intervals jointly resample complete triples within each six-block epoch. Run `python3 verify.py` to independently check the full process outputs, binary identities and all calculated statistics.

## Integration decision

Retain the compact column fusion on the optimization-only confirmation and exact source-work evidence. Both timing boundaries cross strict C in confirmation.

## Reached work and recovery

The selected loop stores each centered value and feeds the same register into its ordered square sum. Correlation removes 896 centered-cell reads (7,168 bytes) and a 28-cell scale payload (224 bytes). Measured payload requests fall from three to two. The normalization divides the same private bank in place. The linked original and decoded workers match exact live-outs across 312 dynamic-shape, nonfinite, signed-zero, bounded allocation and retry checks. Capturing the centered matrix or changing the square producer prevents fusion.

The ARM64 assembly shows independent SIMD lanes over columns and a scalar tail. Cranelift places invariant mean and scale arithmetic inside some row loops in this build. The saved matrix read and allocation are independent of that scheduling cost.
