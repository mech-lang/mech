# Native arguments for the private product body

The candidate passes the validated F64 scalar, address and geometry words directly to the private row-tiled product body. The consumer uses the proved producer width. The original arithmetic, epilogues, storage requirements and ordered numerical results agree across 1,260 exact edge calls in the two artifact forms. The other eight focused programs have identical Objects and workers.

The ordinary 2mm adapter reduces argument stores from twelve to one and the numerical body reduces incoming argument loads from ten to one. F64 scalar arguments use floating-point registers. The arithmetic still executes 6,960 vector multiplies, 6,816 vector additions and 640 broadcast loads. The ordinary adapter frame shrinks from 352 to 256 bytes, and the arithmetic frame grows from 8,352 to 8,368 bytes. Its code size stays at 13,564 bytes with different machine register assignment.

| Comparison | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| Published | Complete call | 1.089× | 1.191× | -8.56% | -14.89% to -5.02% |
| Published | Compiled entry | 1.852× | 1.869× | -0.94% | -3.53% to +2.78% |
| Archived simpler | Complete call | 1.156× | 1.152× | +0.36% | -4.87% to +7.77% |
| Archived simpler | Compiled entry | 1.601× | 1.861× | -13.98% | -19.44% to -5.63% |
| Published | Direct output | 1.196× | 1.252× | -4.51% | -8.45% to -0.53% |

The complete calls and direct numerical calls lost to the published schedule. The archived simpler rolling schedule also stayed faster at compiled entry. Retain the selected compiler and the archived competitor. Changing the internal argument ABI also changes register assignment and executable placement. The measured regressions give no separate cycle cost for the removed traffic.
