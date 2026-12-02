# Ordered product chains with fused epilogues

The compiler folds each sole-use scaling or addition into the shared ordered product kernel that produces its cells. It retains the intermediate that connects two products in checked private storage. This preserves the original term order and rounding. An unsupported shape or a larger temporary takes the ordinary source path.

For 2mm, the change reduced heap requests from 5 to 1, cumulative heap payload from 13,824 to 3,072 bytes, peak heap payload from 9,216 to 3,072 bytes and materialized cells from 1,728 to 672. The connecting matrix occupies 2,304 bytes of the generated kernel’s 8,240-byte stack frame. The uninstrumented Object grew from 7,664 to 14,264 bytes. Both compilation forms produced identical bits for all 384 results.

| Independent confirmation | Previous Mech/C | New Mech/C | Speedup | 95% interval |
|---|---:|---:|---:|---:|
| Complete call | 2.550× | 1.364× | +86.97% | +72.14% to +107.43% |
| Compiled entry | 2.976× | 2.313× | +28.66% | +21.83% to +37.93% |

The optimization-set Object comparison found changes only in 2mm. The generic native test exercises three product stages, two disjoint scratch lifetimes, subtraction and division, empty and odd shapes, nonfinite values and fallback when the automatic stack tier is exceeded.

Run `python3 physical/verify.py` from this directory to check the raw linked executions. [Screen, confirmation, actors and timing verifier](../product-projection-training/segmented-product-epilogues/README.md)
