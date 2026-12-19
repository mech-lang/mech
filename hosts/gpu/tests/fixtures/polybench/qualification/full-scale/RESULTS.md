# PolyBench scale survey

Frozen Mech [`d0c20f72e7`](https://github.com/mech-lang/mech/commit/d0c20f72e79212a74fe60eca3baed7c38b971f12) against Apple clang version 15.0.0 (clang-1500.3.9.4) on Apple M3. Each ratio is one timed public Mech call divided by one timed C call after warm-up. Below 1× means Mech was faster on that pair. Use the results to prioritize profiling. No repeated trials or confidence estimates are included.

The remaining cases use compiled entry only, with no time limit. Prior complete-call samples are retained separately. A dash means the second boundary is deferred until optimization. EXTRALARGE complete-call coverage is partial and should not be compared with its full entry mean.

Each mean weights measured programs equally. Coverage excludes failed or pending calls. Compare sizes on the same programs when coverage differs. See the [measurement plan](PROTOCOL.md) and [reproduction instructions](README.md).

| Size | Entry / C | Below 1× | Complete / C | Below 1× |
|---|---:|---:|---:|---:|
| MEDIUM | 0.712× | 19/30 | 0.563× | 23/30 |
| LARGE | 0.598× | 22/30 | 0.575× | 23/30 |
| EXTRALARGE | 0.494× | 12/14 | 0.480× | 10/11 |

## MEDIUM

| Benchmark | Compiled entry / C | Complete call / C |
|---|---:|---:|
| adi | 7.832× | 7.232× |
| jacobi-1d | 3.905× | 2.080× |
| deriche | 2.354× | 1.478× |
| gramschmidt | 1.224× | 1.362× |
| trisolv | 0.835× | 1.140× |
| fdtd-2d | 1.148× | 1.100× |
| jacobi-2d | 1.404× | 1.080× |
| durbin | 1.383× | 0.984× |
| heat-3d | 1.227× | 0.937× |
| nussinov | 0.886× | 0.838× |
| floyd-warshall | 0.811× | 0.813× |
| seidel-2d | 0.733× | 0.735× |
| gesummv | 1.074× | 0.703× |
| bicg | 1.029× | 0.703× |
| gemm | 0.689× | 0.695× |
| gemver | 1.182× | 0.573× |
| cholesky | 0.329× | 0.519× |
| syr2k | 0.664× | 0.420× |
| syrk | 0.762× | 0.338× |
| atax | 0.674× | 0.333× |
| symm | 0.284× | 0.319× |
| mvt | 0.443× | 0.311× |
| ludcmp | 0.332× | 0.294× |
| lu | 0.393× | 0.293× |
| doitgen | 0.308× | 0.243× |
| covariance | 0.251× | 0.236× |
| 3mm | 0.202× | 0.200× |
| 2mm | 0.197× | 0.186× |
| correlation | 0.291× | 0.156× |
| trmm | 0.243× | 0.125× |

## LARGE

| Benchmark | Compiled entry / C | Complete call / C |
|---|---:|---:|
| adi | 50.414× | 50.222× |
| deriche | 2.075× | 2.115× |
| jacobi-1d | 1.859× | 2.030× |
| jacobi-2d | 1.394× | 1.389× |
| heat-3d | 1.239× | 1.230× |
| floyd-warshall | 1.225× | 1.213× |
| gramschmidt | 1.104× | 1.101× |
| nussinov | 0.984× | 0.972× |
| fdtd-2d | 0.960× | 0.954× |
| durbin | 0.655× | 0.943× |
| gemm | 0.847× | 0.845× |
| atax | 0.616× | 0.756× |
| seidel-2d | 0.744× | 0.738× |
| gemver | 0.744× | 0.700× |
| trisolv | 0.737× | 0.639× |
| syrk | 0.435× | 0.433× |
| gesummv | 0.536× | 0.392× |
| ludcmp | 0.320× | 0.387× |
| syr2k | 0.383× | 0.385× |
| bicg | 1.298× | 0.316× |
| lu | 0.299× | 0.307× |
| cholesky | 0.288× | 0.290× |
| symm | 0.286× | 0.287× |
| mvt | 0.244× | 0.260× |
| doitgen | 0.152× | 0.167× |
| 2mm | 0.160× | 0.162× |
| 3mm | 0.156× | 0.156× |
| covariance | 0.167× | 0.154× |
| correlation | 0.154× | 0.153× |
| trmm | 0.153× | 0.129× |

## EXTRALARGE

| Benchmark | Compiled entry / C | Complete call / C |
|---|---:|---:|
| jacobi-1d | 3.152× | 2.138× |
| durbin | 0.690× | 0.817× |
| gesummv | 0.614× | 0.596× |
| gemver | 0.570× | 0.544× |
| trisolv | 0.571× | 0.537× |
| atax | 0.614× | 0.536× |
| bicg | 0.390× | 0.463× |
| ludcmp | 0.435× | 0.417× |
| mvt | 0.248× | 0.245× |
| 3mm | 0.238× | 0.213× |
| 2mm | 0.190× | 0.190× |
| gemm | 1.709× | — |
| symm | 0.441× | — |
| trmm | 0.136× | — |
