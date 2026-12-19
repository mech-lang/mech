# PolyBench public compiler measurements across larger inputs

Frozen Mech [`d0c20f72e7`](https://github.com/mech-lang/mech/commit/d0c20f72e79212a74fe60eca3baed7c38b971f12) versus Apple clang version 15.0.0 (clang-1500.3.9.4) on arm64 macOS 27.2.1. Each value is Mech runtime divided by strict C runtime. Lower is faster. Means weight each measured program equally. See the [protocol](PROTOCOL.md) and [reproduction instructions](README.md).

Incomplete rows are **provisional**. Counts below 1× describe point estimates only. A 95% win requires an upper confidence limit strictly below 1×. The simultaneous assessment includes both boundaries of the same dataset. A failed lane has no ratio.

| Size | Boundary | Coverage | Mech / C | Below 1× | 95% wins | Simultaneous wins |
|---|---|---:|---:|---:|---:|---:|
| MEDIUM | Entry | 30/30 | 0.712× | 19/30 | Pending | Pending |
| MEDIUM | Complete | 30/30 | 0.563× | 23/30 | Pending | Pending |
| LARGE | Entry | 11/30 | 0.506× | 9/11 | Pending | Pending |
| LARGE | Complete | 11/30 | 0.462× | 10/11 | Pending | Pending |
| EXTRALARGE | Entry | 0/30 | Pending | — | — | — |
| EXTRALARGE | Complete | 0/30 | Pending | — | — | — |

## MEDIUM

Provisional ratios use every completed pair for each lane. The pair counts show entry and complete call, respectively.

| Program | Compiled entry | Complete call | Pairs |
|---|---:|---:|---:|
| adi | 7.832× | 7.232× | 1 / 1 |
| jacobi-1d | 3.905× | 2.080× | 1 / 1 |
| deriche | 2.354× | 1.478× | 1 / 1 |
| gramschmidt | 1.224× | 1.362× | 1 / 1 |
| trisolv | 0.835× | 1.140× | 1 / 1 |
| fdtd-2d | 1.148× | 1.100× | 1 / 1 |
| jacobi-2d | 1.404× | 1.080× | 1 / 1 |
| durbin | 1.383× | 0.984× | 1 / 1 |
| heat-3d | 1.227× | 0.937× | 1 / 1 |
| nussinov | 0.886× | 0.838× | 1 / 1 |
| floyd-warshall | 0.811× | 0.813× | 1 / 1 |
| seidel-2d | 0.733× | 0.735× | 1 / 1 |
| gesummv | 1.074× | 0.703× | 1 / 1 |
| bicg | 1.029× | 0.703× | 1 / 1 |
| gemm | 0.689× | 0.695× | 1 / 1 |
| gemver | 1.182× | 0.573× | 1 / 1 |
| cholesky | 0.329× | 0.519× | 1 / 1 |
| syr2k | 0.664× | 0.420× | 1 / 1 |
| syrk | 0.762× | 0.338× | 1 / 1 |
| atax | 0.674× | 0.333× | 1 / 1 |
| symm | 0.284× | 0.319× | 1 / 1 |
| mvt | 0.443× | 0.311× | 1 / 1 |
| ludcmp | 0.332× | 0.294× | 1 / 1 |
| lu | 0.393× | 0.293× | 1 / 1 |
| doitgen | 0.308× | 0.243× | 1 / 1 |
| covariance | 0.251× | 0.236× | 1 / 1 |
| 3mm | 0.202× | 0.200× | 1 / 1 |
| 2mm | 0.197× | 0.186× | 1 / 1 |
| correlation | 0.291× | 0.156× | 1 / 1 |
| trmm | 0.243× | 0.125× | 1 / 1 |

## LARGE

Provisional ratios use every completed pair for each lane. The pair counts show entry and complete call, respectively.

| Program | Compiled entry | Complete call | Pairs |
|---|---:|---:|---:|
| jacobi-1d | 1.859× | 2.030× | 1 / 1 |
| durbin | 0.655× | 0.943× | 1 / 1 |
| atax | 0.616× | 0.756× | 1 / 1 |
| gemver | 0.744× | 0.700× | 1 / 1 |
| trisolv | 0.737× | 0.639× | 1 / 1 |
| gesummv | 0.536× | 0.392× | 1 / 1 |
| ludcmp | 0.320× | 0.387× | 1 / 1 |
| bicg | 1.298× | 0.316× | 1 / 1 |
| mvt | 0.244× | 0.260× | 1 / 1 |
| 2mm | 0.160× | 0.162× | 1 / 1 |
| 3mm | 0.156× | 0.156× | 1 / 1 |
