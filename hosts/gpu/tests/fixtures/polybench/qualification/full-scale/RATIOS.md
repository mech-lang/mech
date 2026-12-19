# Mech runtime relative to strict Clang C by input size

A ratio below 1× means Mech ran faster for that program and size. The [MINI and SMALL columns](../symbolic-scale/PUBLIC.md) use the previously published public executable medians. The [three larger sizes](RESULTS.md) use a single paired observation per boundary. The compiler and host source are unchanged between revisions. Treat this table as a guide to profiling. No confidence claim or cross-campaign speedup is implied.

[Input dimensions and types](INPUTS.md) · [Reproduction](README.md)

| Size | Entry / C | Below 1× | Complete / C | Below 1× |
|---|---:|---:|---:|---:|
| MINI | 0.858× | 28/30 | 0.893× | 24/30 |
| SMALL | 0.710× | 23/30 | 0.714× | 23/30 |
| MEDIUM | 0.712× | 19/30 | 0.563× | 23/30 |
| LARGE | 0.598× | 22/30 | 0.575× | 23/30 |
| EXTRALARGE | 0.489× | 22/29 | 0.480× | 10/11 |

The remaining survey uses compiled entry only. Existing complete-call pairs are retained. A dash indicates a deferred complete call.

Each mean weights all measured ratios in its column equally. Counts give the number below 1× over the number of valid comparisons. The tables are ordered by the highest measured Mech/C ratio in each row.

### Same 29 programs across all five sizes

The following compiled-entry means omit adi from every size because those programs do not yet have entry results at all five sizes.

| MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |
|---:|---:|---:|---:|---:|
| 0.856× | 0.669× | 0.656× | 0.513× | 0.489× |

## Compiled entry

| Benchmark | MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |
|---|---:|---:|---:|---:|---:|
| adi | 0.915× | 3.976× | 7.832× | 50.414× | Stopped |
| jacobi-1d | 0.700× | 2.150× | 3.905× | 1.859× | 3.152× |
| deriche | 0.920× | 2.909× | 2.354× | 2.075× | 2.149× |
| gramschmidt | 0.976× | 1.971× | 1.224× | 1.104× | 0.321× |
| 2mm | 1.807× | 0.351× | 0.197× | 0.160× | 0.190× |
| gemm | 0.931× | 1.089× | 0.689× | 0.847× | 1.709× |
| 3mm | 1.484× | 0.306× | 0.202× | 0.156× | 0.238× |
| jacobi-2d | 0.855× | 0.908× | 1.404× | 1.394× | 1.048× |
| durbin | 0.965× | 0.919× | 1.383× | 0.655× | 0.690× |
| gemver | 0.988× | 1.338× | 1.182× | 0.744× | 0.570× |
| bicg | 0.632× | 0.711× | 1.029× | 1.298× | 0.390× |
| heat-3d | 0.748× | 1.063× | 1.227× | 1.239× | 1.206× |
| floyd-warshall | 0.956× | 0.761× | 0.811× | 1.225× | 1.121× |
| fdtd-2d | 0.988× | 0.942× | 1.148× | 0.960× | 1.100× |
| gesummv | 0.500× | 0.511× | 1.074× | 0.536× | 0.614× |
| nussinov | 0.856× | 0.751× | 0.886× | 0.984× | 0.922× |
| seidel-2d | 0.927× | 0.788× | 0.733× | 0.744× | 0.729× |
| trisolv | 0.919× | 0.898× | 0.835× | 0.737× | 0.571× |
| ludcmp | 0.895× | 0.484× | 0.332× | 0.320× | 0.435× |
| correlation | 0.883× | 0.304× | 0.291× | 0.154× | 0.217× |
| symm | 0.864× | 0.349× | 0.284× | 0.286× | 0.441× |
| doitgen | 0.674× | 0.860× | 0.308× | 0.152× | 0.142× |
| cholesky | 0.843× | 0.296× | 0.329× | 0.288× | 0.298× |
| atax | 0.842× | 0.547× | 0.674× | 0.616× | 0.614× |
| mvt | 0.834× | 0.794× | 0.443× | 0.244× | 0.248× |
| trmm | 0.823× | 0.338× | 0.243× | 0.153× | 0.136× |
| covariance | 0.801× | 0.292× | 0.251× | 0.167× | 0.222× |
| syrk | 0.635× | 0.435× | 0.762× | 0.435× | 0.263× |
| syr2k | 0.712× | 0.522× | 0.664× | 0.383× | 0.133× |
| lu | 0.650× | 0.286× | 0.393× | 0.299× | 0.364× |

## Complete call

| Benchmark | MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |
|---|---:|---:|---:|---:|---:|
| adi | 0.912× | 3.995× | 7.232× | 50.222× | — |
| deriche | 0.916× | 2.979× | 1.478× | 2.115× | — |
| jacobi-1d | 0.901× | 2.243× | 2.080× | 2.030× | 2.138× |
| gramschmidt | 0.915× | 1.989× | 1.362× | 1.101× | — |
| 2mm | 1.414× | 0.363× | 0.186× | 0.162× | 0.190× |
| jacobi-2d | 0.960× | 0.918× | 1.080× | 1.389× | — |
| gemver | 1.035× | 1.371× | 0.573× | 0.700× | 0.544× |
| 3mm | 1.280× | 0.316× | 0.200× | 0.156× | 0.213× |
| heat-3d | 0.761× | 1.064× | 0.937× | 1.230× | — |
| floyd-warshall | 0.951× | 0.761× | 0.813× | 1.213× | — |
| trmm | 1.169× | 0.359× | 0.125× | 0.129× | — |
| trisolv | 0.864× | 0.718× | 1.140× | 0.639× | 0.537× |
| gemm | 1.000× | 1.119× | 0.695× | 0.845× | — |
| fdtd-2d | 1.054× | 0.935× | 1.100× | 0.954× | — |
| symm | 1.006× | 0.356× | 0.319× | 0.287× | — |
| durbin | 0.833× | 0.904× | 0.984× | 0.943× | 0.817× |
| cholesky | 0.972× | 0.534× | 0.519× | 0.290× | — |
| nussinov | 0.888× | 0.640× | 0.838× | 0.972× | — |
| mvt | 0.966× | 0.750× | 0.311× | 0.260× | 0.245× |
| seidel-2d | 0.929× | 0.790× | 0.735× | 0.738× | — |
| ludcmp | 0.892× | 0.355× | 0.294× | 0.387× | 0.417× |
| correlation | 0.880× | 0.300× | 0.156× | 0.153× | — |
| doitgen | 0.663× | 0.869× | 0.243× | 0.167× | — |
| syr2k | 0.791× | 0.527× | 0.420× | 0.385× | — |
| bicg | 0.778× | 0.768× | 0.703× | 0.316× | 0.463× |
| atax | 0.725× | 0.555× | 0.333× | 0.756× | 0.536× |
| covariance | 0.726× | 0.295× | 0.236× | 0.154× | — |
| syrk | 0.709× | 0.410× | 0.338× | 0.433× | — |
| gesummv | 0.671× | 0.518× | 0.703× | 0.392× | 0.596× |
| lu | 0.672× | 0.289× | 0.293× | 0.307× | — |
