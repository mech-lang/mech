# Linked-address diagnostic for fused product row bands

The selected compiler and the previous compiler were relinked using the original 2mm Objects and compact runtime. The ordinary wrapper, fallback and arithmetic helper start at matching virtual addresses in the diagnostic executables. Each executable passed the same checked output before timing. The diagnostic used four independent 24-triple schedules with the established strict C actors.

| Diagnostic run | Boundary | Previous Mech/C | Current Mech/C |
| --- | --- | ---: | ---: |
| First | Complete call | 1.655× | 1.810× |
| First | Compiled entry | 1.663× | 3.472× |
| Second | Complete call | 1.711× | 1.851× |
| Second | Compiled entry | 1.511× | 2.756× |

The ordinary links improved compiled entry from 2.222× to 1.697× C and moved complete calls from 1.309× to 1.416× C across three matched campaigns. The alternate layout reproduced the complete-call loss and reversed the entry result. Matching function starts alone therefore leaves the performance discrepancy open. Link ordering also relocates surrounding code and changes internal loop placements relative to it. The comparison establishes sensitivity to the executable layout and leaves the contribution of individual locations unresolved.

The production compiler, scoring workers and holdout selection are fixed by the separate published report. [Ordinary linked measurements](../complete-and-inner-fused-product-row-tiles/README.md)
