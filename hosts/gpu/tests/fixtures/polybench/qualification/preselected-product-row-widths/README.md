# Loop-invariant product width selection

The candidate selects both widths before the row-pair loop of an admitted ordered product chain. Each producer or consumer width has one local function. The original producer and consumer arithmetic, epilogues, storage requirements and ordered numerical results agree across 1,260 exact edge calls in the two artifact forms. The other eight focused programs have identical Objects and workers.

2mm executes two width-table loads per call, down from sixteen. Reached integer adds fall from 1,362 to 996 and comparisons from 65 to 23. The 6,960 vector multiplies, 6,816 vector additions and 640 broadcast loads match exactly. The two selected tile helpers run eight times each. The outer math function shrinks from 13,564 to 4,716 bytes. The linked Object grows from 25,656 to 27,192 bytes including all fourteen tile functions. Additional helper frames and stack reads accompany the smaller main loop.

| Comparison | Boundary | Previous Mech/C | Candidate Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|
| Published | Complete call | 1.132× | 1.278× | -11.39% | -15.05% to -7.91% |
| Published | Compiled entry | 1.885× | 1.910× | -1.31% | -5.24% to +2.67% |
| Archived simpler | Complete call | 1.095× | 1.246× | -12.07% | -18.55% to -3.79% |
| Archived simpler | Compiled entry | 1.602× | 2.063× | -22.35% | -29.52% to -12.83% |
| Published | Direct output | 1.163× | 1.291× | -9.95% | -15.23% to -4.07% |

The complete calls and direct numerical calls lost to the published schedule. The archived simpler rolling schedule also stayed faster at compiled entry. Retain the selected compiler and the archived competitor. The current trial changes the private calling topology and code placement as well as dispatch frequency, so these measurements do not isolate the time spent on each new load or call.
