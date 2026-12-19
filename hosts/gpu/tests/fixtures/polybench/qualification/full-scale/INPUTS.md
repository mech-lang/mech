# PolyBench inputs for the public Mech compiler

Each of the 30 algorithms has five input sizes. That gives 150 cases. Each case has two timing boundaries, compiled entry and complete call. ADI is one algorithm in the stencil family.

## Sizes

Read values in the parameter order shown. For example, the LARGE ADI row specifies 1,000 rows and columns and 500 time steps. A preset can change the shape as well as the total work. The EXTRALARGE ATAX matrix has fewer rows and more columns than LARGE.

### Stencils

| Program | Parameters | MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |
|---|---|---:|---:|---:|---:|---:|
| adi | n, tsteps | 20, 20 | 60, 40 | 200, 100 | 1000, 500 | 2000, 1000 |
| fdtd-2d | nx, ny, tmax | 20, 30, 20 | 60, 80, 40 | 200, 240, 100 | 1000, 1200, 500 | 2000, 2600, 1000 |
| heat-3d | n, tsteps | 10, 20 | 20, 40 | 40, 100 | 120, 500 | 200, 1000 |
| jacobi-1d | n, tsteps | 30, 20 | 120, 40 | 400, 100 | 2000, 500 | 4000, 1000 |
| jacobi-2d | n, tsteps | 30, 20 | 90, 40 | 250, 100 | 1300, 500 | 2800, 1000 |
| seidel-2d | n, tsteps | 40, 20 | 120, 40 | 400, 100 | 2000, 500 | 4000, 1000 |

### Matrix and vector kernels

| Program | Parameters | MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |
|---|---|---:|---:|---:|---:|---:|
| 2mm | ni, nj, nk, nl | 16, 18, 22, 24 | 40, 50, 70, 80 | 180, 190, 210, 220 | 800, 900, 1100, 1200 | 1600, 1800, 2200, 2400 |
| 3mm | ni, nj, nk, nl, nm | 16, 18, 20, 22, 24 | 40, 50, 60, 70, 80 | 180, 190, 200, 210, 220 | 800, 900, 1000, 1100, 1200 | 1600, 1800, 2000, 2200, 2400 |
| atax | m, n | 38, 42 | 116, 124 | 390, 410 | 1900, 2100 | 1800, 2200 |
| bicg | m, n | 38, 42 | 116, 124 | 390, 410 | 1900, 2100 | 1800, 2200 |
| doitgen | nq, nr, np | 8, 10, 12 | 20, 25, 30 | 40, 50, 60 | 140, 150, 160 | 220, 250, 270 |
| mvt | n | 40 | 120 | 400 | 2000 | 4000 |

### BLAS operations

| Program | Parameters | MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |
|---|---|---:|---:|---:|---:|---:|
| gemm | ni, nj, nk | 20, 25, 30 | 60, 70, 80 | 200, 220, 240 | 1000, 1100, 1200 | 2000, 2300, 2600 |
| gemver | n | 40 | 120 | 400 | 2000 | 4000 |
| gesummv | n | 30 | 90 | 250 | 1300 | 2800 |
| symm | m, n | 20, 30 | 60, 80 | 200, 240 | 1000, 1200 | 2000, 2600 |
| syr2k | m, n | 20, 30 | 60, 80 | 200, 240 | 1000, 1200 | 2000, 2600 |
| syrk | m, n | 20, 30 | 60, 80 | 200, 240 | 1000, 1200 | 2000, 2600 |
| trmm | m, n | 20, 30 | 60, 80 | 200, 240 | 1000, 1200 | 2000, 2600 |

### Solvers

| Program | Parameters | MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |
|---|---|---:|---:|---:|---:|---:|
| cholesky | n | 40 | 120 | 400 | 2000 | 4000 |
| durbin | n | 40 | 120 | 400 | 2000 | 4000 |
| gramschmidt | m, n | 20, 30 | 60, 80 | 200, 240 | 1000, 1200 | 2000, 2600 |
| lu | n | 40 | 120 | 400 | 2000 | 4000 |
| ludcmp | n | 40 | 120 | 400 | 2000 | 4000 |
| trisolv | n | 40 | 120 | 400 | 2000 | 4000 |

### Data mining

| Program | Parameters | MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |
|---|---|---:|---:|---:|---:|---:|
| correlation | m, n | 28, 32 | 80, 100 | 240, 260 | 1200, 1400 | 2600, 3000 |
| covariance | m, n | 28, 32 | 80, 100 | 240, 260 | 1200, 1400 | 2600, 3000 |

### Other algorithms

| Program | Parameters | MINI | SMALL | MEDIUM | LARGE | EXTRALARGE |
|---|---|---:|---:|---:|---:|---:|
| deriche | w, h | 64, 64 | 192, 128 | 720, 480 | 4096, 2160 | 7680, 4320 |
| floyd-warshall | n | 60 | 180 | 500 | 2800 | 5600 |
| nussinov | n | 60 | 180 | 500 | 2500 | 5500 |

## Mech input ports

The parameter table describes problem sizes. Some dimensions are known at compile time and need no scalar port. Each matrix below uses row-major f64 cells with [rows, columns]. Vectors have one column. Doitgen and Heat 3D flatten the first two tensor axes into rows. The C initializer supplies Nussinov sequence bytes, represented exactly as f64 in Mech. Fields include initial state supplied to the program. Internal work buffers are excluded.

| Program | u64 | f64 | f64 matrices |
|---|---|---|---|
| 2mm | — | `alpha`, `beta` | `A[ni,nk]`, `B[nk,nj]`, `C[nj,nl]`, `D[ni,nl]` |
| 3mm | — | — | `A[ni,nk]`, `B[nk,nj]`, `C[nj,nm]`, `D[nm,nl]` |
| adi | `n`, `tsteps` | — | `u[n,n]`, `v[n,n]` |
| atax | — | — | `A[m,n]`, `x[n,1]` |
| bicg | — | — | `A[n,m]`, `r[n,1]`, `p[m,1]` |
| cholesky | `n` | — | `A[n,n]` |
| correlation | `m` | `float-n` | `data[n,m]` |
| covariance | — | `float-n` | `data[n,m]` |
| deriche | — | `alpha` | `imgIn[w,h]` |
| doitgen | — | — | `A[nr×nq,np]`, `C4[np,np]` |
| durbin | `n` | — | `r[n,1]`, `y[n,1]` |
| fdtd-2d | `tmax` | — | `ex[nx,ny]`, `ey[nx,ny]`, `hz[nx,ny]`, `fict[tmax,1]` |
| floyd-warshall | `n` | — | `path[n,n]` |
| gemm | — | `alpha`, `beta` | `A[ni,nk]`, `B[nk,nj]`, `C[ni,nj]` |
| gemver | — | `beta`, `alpha` | `A[n,n]`, `u1[n,1]`, `v1[n,1]`, `u2[n,1]`, `v2[n,1]`, `x[n,1]`, `y[n,1]`, `z[n,1]`, `w[n,1]` |
| gesummv | — | `alpha`, `beta` | `A[n,n]`, `x[n,1]`, `B[n,n]` |
| gramschmidt | `n` | — | `A[m,n]`, `R[n,n]`, `Q[m,n]` |
| heat-3d | `n`, `tsteps` | — | `A[n×n,n]`, `B[n×n,n]` |
| jacobi-1d | `n`, `tsteps` | — | `A[n,1]`, `B[n,1]` |
| jacobi-2d | `n`, `tsteps` | — | `A[n,n]`, `B[n,n]` |
| lu | `n` | — | `A[n,n]` |
| ludcmp | `n` | — | `A[n,n]`, `b[n,1]`, `y[n,1]`, `x[n,1]` |
| mvt | — | — | `A[n,n]`, `x1[n,1]`, `y-1[n,1]`, `x2[n,1]`, `y-2[n,1]` |
| nussinov | `n` | — | `table[n,n]`, `seq[n,1]` |
| seidel-2d | `tsteps`, `n` | — | `A[n,n]` |
| symm | `m` | `alpha`, `beta` | `A[m,m]`, `B[m,n]`, `C[m,n]` |
| syr2k | `n` | `alpha`, `beta` | `A[n,m]`, `B[n,m]`, `C[n,n]` |
| syrk | `n` | `alpha`, `beta` | `A[n,m]`, `C[n,n]` |
| trisolv | `n` | — | `L[n,n]`, `b[n,1]`, `x[n,1]` |
| trmm | `m` | `alpha` | `A[m,m]`, `B[m,n]` |
