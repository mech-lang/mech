# Numerical eligibility and storage

Each cell lists selected lowerings on the ordinary unobserved object. The receipts also contain candidate proofs, guard bindings, measured storage, code size, stack use and fingerprints. A checked compact entry remains a native implementation.

| Program | MINI before | MINI revised | SMALL before | SMALL revised |
|---|---|---|---|---|
| 2mm | automatic matrix storage | same bytes | automatic matrix storage | same bytes |
| 3mm | automatic matrix storage | same bytes | automatic matrix storage | same bytes |
| adi | first visit rectangles, transpose matrix reuse | same bytes | transpose matrix reuse | same bytes |
| atax | automatic matrix storage, transpose product views | same bytes | automatic matrix storage, transpose product views | same bytes |
| bicg | shared matrix vector products, transpose product views | same bytes | shared matrix vector products, transpose product views | same bytes |
| cholesky | paired row updates, ordered folds | same bytes | paired row updates, ordered folds | same bytes |
| correlation | dead gram diagonals, fused ordered sums, pointwise division reuse, transpose product views | same bytes | dead gram diagonals, fused ordered sums, pointwise division reuse, transpose product views | same bytes |
| covariance | fused ordered sums, pointwise division reuse, transpose product views, gram divisions | same bytes | fused ordered sums, pointwise division reuse, transpose product views, gram divisions | same bytes |
| deriche | numeric phase, closed row generators | same bytes | numeric phase | same bytes |
| doitgen | automatic matrix storage | same bytes | automatic matrix storage | same bytes |
| durbin | ordered folds, initial owner fallback | same bytes | ordered folds, initial owner fallback | same bytes |
| fdtd-2d | fixed-windows, rectangular finite budget | same bytes | checked compact | fixed-windows, rectangular finite budget |
| floyd-warshall | alternating | same bytes | checked compact | same bytes |
| gemm | automatic matrix storage | same bytes | automatic matrix storage | same bytes |
| gemver | transpose product views, connected product terminal | same bytes | transpose product views | same bytes |
| gesummv | automatic matrix storage | same bytes | automatic matrix storage | same bytes |
| gramschmidt | register-column-division, register-column-copy, ordered folds, projection transitions | same bytes | checked compact | same bytes |
| heat-3d | guarded-fixed-windows, alternating | guarded-fixed-windows, alternating | checked compact | fixed-windows, rectangular finite budget |
| jacobi-1d | borrowed-vector-stencil, stencil seeds | same bytes | guarded-fixed-windows, same-cell | same bytes |
| jacobi-2d | fixed-windows, stencil seeds | same bytes | checked compact | fixed-windows, stencil seeds |
| lu | ordered-prefix-row, paired row updates, ordered folds | same bytes | checked compact | ordered-prefix-row, paired row updates, ordered folds |
| ludcmp | ordered-prefix-row, paired row updates, ordered folds | same bytes | checked compact | ordered-prefix-row, paired row updates, ordered folds |
| mvt | shared matrix vector products, transpose product views | same bytes | shared matrix vector products, transpose product views | same bytes |
| nussinov | ordered conditional folds | same bytes | ordered conditional folds | same bytes |
| seidel-2d | row runs | same bytes | row runs | same bytes |
| symm | triangular products | same bytes | triangular products | same bytes |
| syr2k | selected gram epilogues | same bytes | selected gram epilogues | same bytes |
| syrk | selected gram epilogues, transpose product views | same bytes | selected gram epilogues, transpose product views | same bytes |
| trisolv | paired row solves, ordered folds | same bytes | paired row solves, ordered folds | same bytes |
| trmm | triangular products | same bytes | triangular products | same bytes |

## Runtime work in changed numerical objects

Worker payload counters come from the separate validation call. Requested bytes sum all requests during one execution. Peak bytes count live payload. The copy counter covers runtime helpers only. Neither stack traffic nor stores generated inside a native loop are counted as runtime copies.

| Dataset | Program | Requests | Requested bytes | Peak bytes | Copied bytes | Phase code B | Phase frame B |
|---|---|---:|---:|---:|---:|---:|---:|
| MINI | heat-3d | 2 → 2 | 16,000 → 16,000 | 16,000 → 16,000 | 0 → 0 | 4512 | 17504 |
| SMALL | fdtd-2d | 120 → 3 | 4,608,000 → 115,200 | 153,600 → 115,200 | 0 → 0 | 3016 | 192 |
| SMALL | heat-3d | 80 → 2 | 5,120,000 → 128,000 | 192,000 → 128,000 | 0 → 0 | 2296 | 176 |
| SMALL | jacobi-2d | 80 → 2 | 5,184,000 → 129,600 | 194,400 → 129,600 | 0 → 0 | 964 | 128 |
| SMALL | lu | 15,840 → 1 | 73,850,880 → 115,200 | 334,864 → 115,200 | 30,297,600 → 0 | 2232 | 128 |
| SMALL | ludcmp | 15,842 → 3 | 73,852,800 → 117,120 | 334,864 → 117,120 | 30,299,520 → 1,920 | 2232 | 128 |
| MEDIUM | fdtd-2d | 300 → 3 | 115,200,000 → 1,152,000 | 1,536,000 → 1,152,000 | 0 → 0 | 2648 | 192 |
| MEDIUM | heat-3d | 200 → 2 | 102,400,000 → 1,024,000 | 1,536,000 → 1,024,000 | 0 → 0 | 1600 | 144 |
| MEDIUM | jacobi-2d | 200 → 2 | 100,000,000 → 1,000,000 | 1,500,000 → 1,000,000 | 0 → 0 | 968 | 128 |
| MEDIUM | lu | 165,600 → 1 | 2,135,625,600 → 1,280,000 | 3,251,680 → 1,280,000 | 582,400,000 → 0 | 2252 | 128 |
| MEDIUM | ludcmp | 165,602 → 3 | 2,135,632,000 → 1,286,400 | 3,251,680 → 1,286,400 | 582,406,400 → 6,400 | 2252 | 128 |

## Independent geometry cases

Compilation is one end-to-end driver invocation under macOS time -l, including front end, input parsing, checks and writing diagnostics. It is a single sample during qualification. RSS is process peak. Entry and numerical phase sizes are reported separately. The frame is the largest reported phase frame. Allocation counters are runtime payload counters from the untimed check.

| Case | Result | Placement | Compile s | Peak MiB | Entry B | Phase B | Frame B | Allocations | Peak payload B |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| contrast-120 | admit | ordered-prefix-row | 0.15 | 85.8 | 588 | 888 | 128 | 1 | 115200 |
| contrast-127 | admit | ordered-prefix-row | 0.16 | 86.0 | 588 | 888 | 128 | 1 | 129032 |
| contrast-128 | admit | ordered-prefix-row | 0.15 | 85.6 | 580 | 872 | 112 | 1 | 131072 |
| contrast-129 | admit | ordered-prefix-row | 0.18 | 86.1 | 592 | 888 | 128 | 1 | 133128 |
| contrast-63 | admit | ordered-prefix-row | 0.22 | 84.9 | 576 | 888 | 128 | 1 | 31752 |
| contrast-64 | admit | ordered-prefix-row | 0.28 | 84.5 | 576 | 872 | 112 | 1 | 32768 |
| contrast-65 | admit | ordered-prefix-row | 0.16 | 84.6 | 580 | 888 | 128 | 1 | 33800 |
| contrast-90 | admit | ordered-prefix-row | 0.18 | 85.4 | 580 | 888 | 128 | 1 | 64800 |
| contrast-91 | admit | ordered-prefix-row | 0.25 | 84.8 | 592 | 888 | 128 | 1 | 66248 |
| cross-cell | decline | alternating | 0.21 | 89.8 | 752 | 2536 | 11344 | 2 | 9856 |
| cross-column | decline |  | 0.17 | 84.0 | 6652 | 0 | 0 | 4940 | 113320 |
| grid-15 | admit | fixed-windows | 0.42 | 90.3 | 752 | 2352 | 192 | 2 | 54000 |
| grid-16 | admit | fixed-windows | 0.64 | 90.2 | 744 | 1272 | 128 | 2 | 65536 |
| grid-17 | admit | fixed-windows | 0.40 | 90.5 | 764 | 1880 | 192 | 2 | 78608 |
| grid-18 | admit | fixed-windows | 0.27 | 90.8 | 764 | 1936 | 128 | 2 | 93312 |
| grid-19 | admit | fixed-windows | 0.42 | 91.1 | 764 | 2536 | 192 | 2 | 109744 |
| grid-20 | admit | fixed-windows | 0.28 | 90.4 | 764 | 1720 | 128 | 2 | 128000 |
| grid-21 | admit | fixed-windows | 0.47 | 90.9 | 792 | 2352 | 192 | 2 | 148176 |
| line-29 | admit | guarded-fixed-windows, same-cell | 1.43 | 85.5 | 864 | 5008 | 176 | 1 | 232 |
| line-30 | admit | borrowed-vector-stencil | 0.21 | 84.9 | 1528 | 1084 | 128 | 1 | 240 |
| line-31 | admit | guarded-fixed-windows, same-cell | 0.29 | 85.9 | 880 | 5128 | 176 | 1 | 248 |
| line-32 | admit | borrowed-vector-stencil | 0.17 | 85.4 | 1444 | 1016 | 112 | 1 | 256 |
| line-33 | admit | guarded-fixed-windows, same-cell | 0.27 | 85.4 | 696 | 5104 | 176 | 1 | 264 |
| line-34 | admit | borrowed-vector-stencil | 0.24 | 85.8 | 1648 | 1200 | 144 | 1 | 272 |
| line-35 | admit | guarded-fixed-windows, same-cell | 0.23 | 85.7 | 696 | 5232 | 192 | 1 | 280 |
| line-36 | admit | borrowed-vector-stencil | 0.18 | 85.9 | 1484 | 1092 | 112 | 1 | 288 |
| line-63 | admit | guarded-fixed-windows, same-cell | 0.20 | 85.5 | 696 | 3400 | 160 | 1 | 504 |
| line-64 | admit | guarded-fixed-windows, same-cell | 0.31 | 86.0 | 696 | 3088 | 160 | 1 | 512 |
| line-65 | admit | guarded-fixed-windows, same-cell | 0.28 | 85.9 | 692 | 3256 | 160 | 1 | 520 |
| pitch-guard | admit | fixed-windows | 0.25 | 90.5 | 784 | 1288 | 128 | 6 | 251712 |
| rectangular | admit | fixed-windows | 0.29 | 90.5 | 784 | 1288 | 128 | 2 | 167808 |
| wide-literal | admit | fixed-windows | 0.27 | 90.7 | 776 | 2372 | 176 | 2 | 153216 |
