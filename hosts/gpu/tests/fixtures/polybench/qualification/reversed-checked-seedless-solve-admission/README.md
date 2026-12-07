# Admit the complete solve in its checked allocator

The complete fixed solve uses its checked allocator’s workspace refusal for admission.
The reached TRISOLV entry calls the workspace query once less. Its complete numerical solve matches the released function byte for byte.
The allocator refuses caller-funded backing before reserving the private result.
Its refusal replays the original source allocation order.

All 30 programs match the released compact outputs in both original and decoded form.
TRISOLV is the sole changed Object. 320 matched linked calls cover system, bounded, small and denied backing.
[Object and call-site evidence](entry-work.json) · [Checked replay evidence](phase-edges.json)

## Eighteen matched optimization sweeps

The first nine sweeps measured GEMVER at 1.0069× on complete calls using byte-identical timing workers. The extension plan locked nine additional sweeps and an equally weighted pool across all eighteen.
Each sweep retimes the previous compiler, candidate and strict C in 24 matched triples per program and boundary.
A win requires an unrounded pooled ratio below 1.0.

| Boundary | Previous Mech/C | Current Mech/C | Matched speedup | Wins |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.8395× | 0.8424× | -0.35% | 15/15 |
| Compiled entry | 0.8423× | 0.8363× | +0.72% | 15/15 |

| Changed program | Previous complete / C | Current complete / C | Speedup | Previous entry / C | Current entry / C | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| trisolv | 0.7494× | 0.8072× | -7.15% | 1.0111× | 0.9588× | +5.46% |

| Program | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| jacobi-2d | 0.9918× | 0.8862× |
| gemver | 0.9906× | 0.7637× |
| fdtd-2d | 0.9785× | 0.9458× |
| symm | 0.9443× | 0.8659× |
| floyd-warshall | 0.9431× | 0.9472× |
| adi | 0.9301× | 0.9269× |
| heat-3d | 0.8776× | 0.8444× |
| jacobi-1d | 0.8547× | 0.7849× |
| ludcmp | 0.8427× | 0.9357× |
| trisolv | 0.8072× | 0.9588× |
| gesummv | 0.7715× | 0.8788× |
| trmm | 0.7305× | 0.6209× |
| syr2k | 0.7101× | 0.8355× |
| lu | 0.6875× | 0.6894× |
| syrk | 0.6830× | 0.7526× |

The parity-holdout reference is the December 5 measurement.
[Frozen holdout reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

The optimization sweeps determine selection. Run `python3 verify.py` to recompute the pooled ratios and win counts.
[Locked plan](extended-confirmation/plan.json) · [Pooled scores](extended-confirmation/pooled.json)
