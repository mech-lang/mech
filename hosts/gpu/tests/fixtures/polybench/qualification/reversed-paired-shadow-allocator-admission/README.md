# Admit paired shadow storage in the allocator

The borrowed shadow entry uses the paired allocator’s workspace refusal for admission.
One helper call disappears from each reached Jacobi 2D and Heat 3D entry.
The paired allocator refuses caller-funded backing before allocating either bank.
Its refusal replays the original source allocation order.

All 30 programs match the released compact outputs in both original and decoded form.
The two changed programs retain identical numerical code. 296 matched linked calls cover system, bounded, small and denied backing.
[Object and call-site evidence](entry-work.json) · [Checked replay evidence](phase-edges.json)

## Nine matched optimization sweeps

Each sweep retimes the previous compiler, candidate and strict C in 24 matched triples per program and boundary.
A win requires an unrounded pooled ratio below 1.0.

| Boundary | Previous Mech/C | Current Mech/C | Matched speedup | Wins |
| --- | ---: | ---: | ---: | ---: |
| Complete call | 0.8392× | 0.8299× | +1.12% | 15/15 |
| Compiled entry | 0.8455× | 0.8468× | -0.16% | 14/15 |

| Changed program | Previous complete / C | Current complete / C | Speedup | Previous entry / C | Current entry / C | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| jacobi-2d | 1.0164× | 0.9856× | +3.13% | 0.8939× | 0.8876× | +0.72% |
| heat-3d | 0.8722× | 0.8738× | -0.19% | 0.8508× | 0.8513× | -0.05% |

| Program | Complete call / C | Compiled entry / C |
| --- | ---: | ---: |
| jacobi-2d | 0.9856× | 0.8876× |
| fdtd-2d | 0.9807× | 0.9401× |
| gemver | 0.9549× | 0.7286× |
| floyd-warshall | 0.9436× | 0.9514× |
| adi | 0.9298× | 0.9234× |
| heat-3d | 0.8738× | 0.8513× |
| jacobi-1d | 0.8719× | 0.8686× |
| symm | 0.8515× | 0.8578× |
| ludcmp | 0.8476× | 0.9330× |
| gesummv | 0.7568× | 0.8993× |
| trisolv | 0.7515× | 1.0486× |
| trmm | 0.7397× | 0.6267× |
| syr2k | 0.7066× | 0.8272× |
| lu | 0.6898× | 0.6977× |
| syrk | 0.6683× | 0.7657× |

TRISOLV measured 1.0486× on compiled entry. Both arms used the same hashed TRISOLV Objects and timing workers in every sweep.
The parity-holdout reference is the December 5 measurement.
[Frozen holdout reference](../complete-and-compiled-entry-parity/README.md#nine-matched-optimization-sweeps)

The optimization sweeps determine selection. Run `python3 verify.py` to recompute the pooled ratios and win counts.
[Locked plan](parity-confirmation/plan.json) · [Pooled scores](parity-confirmation/pooled.json)
