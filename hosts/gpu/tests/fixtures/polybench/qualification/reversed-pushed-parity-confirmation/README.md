# Confirm parity on the pushed fused-seed compiler

Tested compiler source `3a59b8a320b7950f8fedae261b595725bbef298c`. The first nine sweeps and the nine additional sweeps use identical hashed previous, current and strict C timing workers. The additional schedules and the complete eighteen-sweep comparison were locked before any additional measurements. Each sweep retimes both compiler arms and C in 24 matched triples for each program and timing boundary.

The eighteen-sweep score equally weights all ratios of medians. A win requires an unrounded pooled Mech/C ratio strictly below 1.0. The new nine sweeps are also reported on their own.

| Sweeps | Complete-call wins | Compiled-entry wins | Complete-call mean / C | Compiled-entry mean / C |
| --- | ---: | ---: | ---: | ---: |
| First nine | 14/15 | 14/15 | 0.8393× | 0.8348× |
| Fresh nine | 15/15 | 15/15 | 0.8374× | 0.8400× |
| All eighteen | 14/15 | 15/15 | 0.8384× | 0.8374× |

| Program | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| jacobi-2d | 1.0006× | 0.8903× |
| gemver | 0.9891× | 0.7363× |
| fdtd-2d | 0.9711× | 0.9426× |
| floyd-warshall | 0.9431× | 0.9502× |
| adi | 0.9288× | 0.9304× |
| symm | 0.9161× | 0.8415× |
| heat-3d | 0.8747× | 0.8510× |
| jacobi-1d | 0.8491× | 0.8387× |
| ludcmp | 0.8455× | 0.9259× |
| gesummv | 0.7575× | 0.8643× |
| trisolv | 0.7533× | 0.9964× |
| trmm | 0.7423× | 0.6143× |
| syr2k | 0.7197× | 0.8322× |
| syrk | 0.6970× | 0.7512× |
| lu | 0.6904× | 0.6950× |

[First nine sweeps](../reversed-fused-rectangular-seed-admission/parity-confirmation/pooled.json) · [Additional measurement plan](parity-confirmation/plan.json) · [Fresh nine-sweep scores](parity-confirmation/pooled.json) · [Locked combined plan](extended-confirmation/plan.json) · [Pooled eighteen-sweep scores](extended-confirmation/pooled.json)

Jacobi 2D is the sole pooled miss at 1.0006× on complete calls.
TRISOLV meets compiled-entry parity at 0.9964×. These two programs
use byte-identical workers across the previous and current compiler arms.

The last parity-holdout measurement is the December 5 reference.
[Frozen holdout ratios](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

Run `python3 verify.py` from this directory to recompute both pooled scores
and win counts from the archived observations.
