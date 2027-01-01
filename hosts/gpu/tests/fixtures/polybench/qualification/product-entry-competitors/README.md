# 2mm and 3mm production and placement comparisons

Fresh measurements compare the current compiler with the earlier rolling row-pair 2mm and pre-full-width 3mm implementations. Each pooled cell uses two independent 24-block comparisons with the same verified actors and a fresh strict C sample in every block. This experiment covers two optimization programs.

| Comparison | Program | Boundary | Current Mech/C | Archived Mech/C | Speedup from archived schedule | Paired 95% interval |
|---|---|---|---:|---:|---:|---:|
| Production | 2mm | Complete call | 1.128× | 1.209× | -6.70% | -13.83% to -0.47% |
| Production | 2mm | Compiled entry | 1.966× | 1.711× | +14.93% | +7.31% to +21.60% |
| Production | 3mm | Complete call | 0.867× | 1.000× | -13.26% | -19.64% to -5.52% |
| Production | 3mm | Compiled entry | 2.398× | 1.311× | +82.94% | +41.50% to +104.24% |
| Same address | 2mm | Complete call | 1.276× | 1.237× | +3.08% | -13.38% to +11.75% |
| Same address | 2mm | Compiled entry | 3.020× | 1.687× | +79.00% | +35.20% to +107.93% |
| Same address | 3mm | Complete call | 0.937× | 1.309× | -28.40% | -32.02% to -24.69% |
| Same address | 3mm | Compiled entry | 1.989× | 1.481× | +34.36% | +24.69% to +69.29% |

Both archived entry wins reproduce. Each production swap would also give up a supported complete-call gain. The archived implementations remain eligible comparison arms and the published compiler is unchanged by these diagnostics.

Each same-address measurement starts with the larger archived arithmetic function and replaces only the reached body of a private executable copy. The linked caller, allocation, publication, runtime text, and body start address match across those copies. Both validate the same complete untimed output transcript, including exact Mech live-outs. The archive binds each production Object to original and decoded qualification, strict C fingerprints, and pinned synthetic checks. This experiment verifies numerical equivalence between two complete compiler Objects as well as their shared-layout diagnostic bodies.

The additional five-actor crossover times two unmarked and two timestamped copies from the same linked layout with strict C. These markers perturb the 3mm current compiled entry from 2.772× to 1.661× C. In those timestamped copies the current arithmetic interval is 0.907× of the strict C entry and the archived interval is 1.000×. The marked comparison cannot apportion the unmarked deficit to individual phases. The unmarked same-address comparison still shows an entry difference when only the arithmetic routine changes. Both boundaries retain regular ownership and numerical work. Some phase medians round to the same architectural clock tick.

Run `python3 verify_archive.py` to recheck reconstructible statistics and recorded raw output. The ordinary and same-address data retain complete process transcripts. The phase crossover retains Mech transcripts and the validated strict C observation fingerprints.
