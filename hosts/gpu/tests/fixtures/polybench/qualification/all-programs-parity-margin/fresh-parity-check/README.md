# PolyBench full-suite confirmation

The published baseline is PR head `97f923f6ad`. The compiler source retained after these trials is `586b9f03d814013810b27a0154b13f8833e2e2e0`. Workers use the existing thin host and unchanged Mech and strict C sources. Every sweep contains 24 balanced A/B/C blocks per boundary and program. The geometric means weight all 30 programs equally. A win requires a Mech/C ratio strictly below 1×.

## Six full-suite sweeps of post-indexed vector loads

| Boundary | Previous Mech/C | Candidate Mech/C | Speedup | Previous wins | Candidate wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.82481× | 0.82702× | -0.27% | 29/30 | 27/30 |
| Compiled entry | 0.84965× | 0.85770× | -0.94% | 29/30 | 28/30 |

## Compiled product cursors

AArch64 can update an admitted F64 vector cursor in the load instruction. The backend requires a native-endian load with a proved nontrapping span and an immediately preceding pure address update of the same block parameter. The row kernel positions its coefficient cursor at the final vector pack and uses negative displacements for earlier packs. Arithmetic and memory access order are preserved.

The 2mm producer has one post-indexed load per continuing term, and the consumer has two. At the fixed geometry this removes 440 integer address instructions per call. The original loops execute 48 and 59 instructions per term. The trial worker executes 47 and 57. The borrowed numerical entry changes from 1,904 to 1,888 bytes with the same 448-byte stack frame. [Executed code](postindexed-2mm.s) · [Profile](2mm-profile.json)

The original and decoded live-outs match the previous compiler bit for bit across all 30 programs. Only 2mm changes its timed executable. Its fixed and alternate geometry checks cover 2,608 ordinary, occupied, bounded and denied calls, including exact-shape signed zeros and nonfinite values. [Qualification](qualification.json)

| 2mm measurement | Previous Mech/C | Candidate Mech/C | Speedup |
| --- | ---: | ---: | ---: |
| Complete call, full suite | 0.84048× | 0.84954× | -1.07% |
| Complete call, focused | 0.79208× | 0.80843× | -2.02% |
| Compiled entry, full suite | 1.02612× | 1.03034× | -0.41% |
| Compiled entry, focused | 1.02475× | 0.99085× | +3.42% |

The identical-binary control recorded 2mm at 1.01093× and 1.03690× on compiled entry.

The four-row coefficient-sharing trial removed 432 coefficient-load instructions from the 2mm consumer and measured a +0.27% compiled-entry speedup. The timing effect was inconclusive.

## Control using the same executable path

The six-sweep comparison launched 29 byte-identical workers from two distinct paths. The three-sweep control gave both arms the same physical executable and arguments for those cases. 2mm still used its two distinct binaries. Both studies used the same pinned C worker for each benchmark and boundary.

| Boundary | Previous Mech/C | Trial Mech/C | Speedup | Previous wins | Trial wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.80184× | 0.80573× | -0.48% | 30/30 | 30/30 |
| Compiled entry | 0.82393× | 0.82578× | -0.22% | 29/30 | 29/30 |

| Previously over parity in the trial | Boundary | Separate copies A | Separate copies B | Same executable path A | Same executable path B |
| --- | --- | ---: | ---: | ---: | ---: |
| jacobi-2d | Complete call | 0.99708× | 1.00995× | 0.98211× | 0.98110× |
| durbin | Complete call | 1.02530× | 1.00965× | 0.96451× | 0.98696× |
| mvt | Complete call | 0.98812× | 1.00247× | 0.95277× | 0.95668× |
| jacobi-1d | Compiled entry | 0.91822× | 1.07128× | 0.85333× | 0.91711× |

The control changed the launch path and sampled a fresh window. It shows the crossings can occur with unchanged numerical work. It cannot attribute the original movement to a specific host condition.

The 2mm compiled-entry comparison in that control was 1.00852× → 1.03239×.

## Independent row cursors

The second trial also gives the admitted pair of source rows independent cursors. A scalar load and the following upper-lane fill can each advance their row cursor. The arithmetic retains the same order.

| Comparison | Previous Mech/C | Trial Mech/C | Speedup |
| --- | ---: | ---: | ---: |
| 2mm complete call, focused | 0.84091× | 0.82179× | +2.33% |
| 2mm compiled entry, focused | 1.00142× | 1.00351× | -0.21% |

## Both scalar loads write the same SIMD register

A single lowered operation fills both lanes and advances both cursors. Its two instructions write the same SIMD register. The producer drops the intervening vector copy and gains two general-purpose register copies and a backedge branch. The continuing producer executes 48 instructions per term, as in the baseline. The consumer executes 57, down from 59. Neither hot loop spills. This saves 272 instructions over the continuing consumer terms of the measured call and removes the vector copy from the producer load chain. [Object code](bundled-row-2mm.s) · [Qualification](bundled-row-qualification.json)

| Comparison | Previous Mech/C | Trial Mech/C | Speedup |
| --- | ---: | ---: | ---: |
| 2mm complete call, focused | 0.80674× | 0.78203× | +3.16% |
| 2mm compiled entry, focused | 0.98154× | 0.95445× | +2.84% |
| 2mm complete call, full suite | 0.85649× | 0.87775× | -2.42% |
| 2mm compiled entry, full suite | 0.99845× | 1.00018× | -0.17% |

The published numerical schedule remains in use.

| Boundary | Previous Mech/C | Trial Mech/C | Speedup | Previous wins | Trial wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.80515× | 0.80550× | -0.04% | 30/30 | 30/30 |
| Compiled entry | 0.82961× | 0.83341× | -0.46% | 30/30 | 29/30 |

## All 30 programs

| Program | Published entry | Latest trial entry | Speedup | Published complete | Latest trial complete | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2mm | 0.99845× | 1.00018× | -0.17% | 0.85649× | 0.87775× | -2.42% |
| durbin | 0.97478× | 0.99458× | -1.99% | 0.94313× | 0.94737× | -0.45% |
| trisolv | 0.93191× | 0.95896× | -2.82% | 0.76440× | 0.78817× | -3.02% |
| gramschmidt | 0.97002× | 0.95779× | +1.28% | 0.96492× | 0.95794× | +0.73% |
| floyd-warshall | 0.94847× | 0.94994× | -0.16% | 0.94583× | 0.94650× | -0.07% |
| correlation | 0.94596× | 0.93792× | +0.86% | 0.85751× | 0.86184× | -0.50% |
| 3mm | 0.93176× | 0.93613× | -0.47% | 0.75881× | 0.75699× | +0.24% |
| ludcmp | 0.92990× | 0.92965× | +0.03% | 0.83505× | 0.83649× | -0.17% |
| seidel-2d | 0.92700× | 0.92729× | -0.03% | 0.92975× | 0.92938× | +0.04% |
| jacobi-1d | 0.88787× | 0.92563× | -4.08% | 0.78859× | 0.82290× | -4.17% |
| fdtd-2d | 0.91394× | 0.92344× | -1.03% | 0.93657× | 0.93706× | -0.05% |
| deriche | 0.92233× | 0.92216× | +0.02% | 0.92992× | 0.93102× | -0.12% |
| adi | 0.90511× | 0.90262× | +0.28% | 0.92039× | 0.92390× | -0.38% |
| jacobi-2d | 0.88752× | 0.87755× | +1.14% | 0.97304× | 0.97394× | -0.09% |
| symm | 0.85277× | 0.87701× | -2.76% | 0.88004× | 0.85226× | +3.26% |
| nussinov | 0.87961× | 0.85679× | +2.66% | 0.88507× | 0.87007× | +1.72% |
| cholesky | 0.83995× | 0.84546× | -0.65% | 0.91466× | 0.91771× | -0.33% |
| heat-3d | 0.82852× | 0.83784× | -1.11% | 0.86997× | 0.86847× | +0.17% |
| atax | 0.83984× | 0.83195× | +0.95% | 0.68283× | 0.69079× | -1.15% |
| gesummv | 0.79126× | 0.82858× | -4.50% | 0.70684× | 0.73422× | -3.73% |
| syr2k | 0.81480× | 0.82415× | -1.13% | 0.69821× | 0.69546× | +0.40% |
| covariance | 0.83208× | 0.81028× | +2.69% | 0.58483× | 0.58697× | -0.37% |
| gemver | 0.75401× | 0.77259× | -2.40% | 0.93617× | 0.93028× | +0.63% |
| syrk | 0.73880× | 0.76338× | -3.22% | 0.68917× | 0.68100× | +1.20% |
| mvt | 0.76150× | 0.74323× | +2.46% | 0.95413× | 0.94284× | +1.20% |
| lu | 0.68594× | 0.68406× | +0.28% | 0.68595× | 0.68521× | +0.11% |
| doitgen | 0.65821× | 0.63198× | +4.15% | 0.66273× | 0.65352× | +1.41% |
| bicg | 0.61096× | 0.62864× | -2.81% | 0.53877× | 0.52458× | +2.70% |
| gemm | 0.61160× | 0.61082× | +0.13% | 0.64570× | 0.64398× | +0.27% |
| trmm | 0.57413× | 0.57759× | -0.60% | 0.72055× | 0.70632× | +2.01% |

Run `python3 ../verify.py .` in this directory to recompute the published ratios from the paired observations and verify the evidence hashes.

## Earlier parity campaign and historical replay

The earlier parity campaign pooled 15 optimization sweeps and nine holdout sweeps. The historical replay sampled the same final binaries in one sweep over all accepted checkpoints. The five crossings below occurred with identical Mech and strict C binaries. The speedup column describes measured variation across the two campaigns.

| Program | Pooled compiled entry | Historical replay | Speedup |
| --- | ---: | ---: | ---: |
| 2mm | 0.99688× | 1.06341× | -6.26% |
| 3mm | 0.96347× | 1.05235× | -8.45% |
| trisolv | 0.91671× | 1.02091× | -10.21% |
| ludcmp | 0.93140× | 1.00714× | -7.52% |
| durbin | 0.97935× | 1.00056× | -2.12% |

[Pooled parity campaign](../../four-count-parity/README.md) · [Historical replay](../../accepted-thin-host-replay/README.md)
