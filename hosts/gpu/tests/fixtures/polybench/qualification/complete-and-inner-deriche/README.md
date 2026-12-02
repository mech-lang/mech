# Complete-call and compiled-entry timings

Compiler commit `e0216ca1c04eac843ffeeb2fc7b53f9dd3041dc8`. Ratios are Mech time divided by strict C time. Speedup is 100 × (previous Mech time / current Mech time − 1). Each timing cell uses fresh measurements at that boundary.

| Set | Boundary | Coverage | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---:|---:|---:|---:|---:|
| Optimization | Complete call | 15/15 | 1.956× | 1.909× | +2.48% | -0.31% to +7.09% |
| Optimization | Compiled entry | 15/15 | 2.097× | 2.001× | +4.79% | +3.22% to +7.05% |
| Holdout | Complete call | 15/15 | 6.491× | 6.533× | -0.65% | -1.44% to +0.94% |
| Holdout | Compiled entry | 15/15 | 6.708× | 6.652× | +0.83% | -0.64% to +1.66% |

Each partition contains 15 programs. Individual holdout results are reported after the compiler decision was frozen. The complete-call and compiled-entry ratios have different C denominators.

## Optimization

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| gramschmidt | 5.616× | 5.355× | +4.88% | 5.545× | 5.697× | -2.67% |
| cholesky | 3.122× | 3.064× | +1.89% | 2.982× | 2.964× | +0.61% |
| deriche | 5.758× | 2.868× | +100.77% | 5.783× | 2.880× | +100.78% |
| mvt | 2.386× | 2.719× | -12.25% | 1.908× | 1.862× | +2.48% |
| correlation | 2.564× | 2.581× | -0.64% | 3.136× | 3.033× | +3.39% |
| seidel-2d | 2.564× | 2.527× | +1.48% | 2.522× | 2.526× | -0.18% |
| 2mm | 2.436× | 2.419× | +0.71% | 3.147× | 3.050× | +3.21% |
| 3mm | 1.635× | 1.910× | -14.41% | 1.914× | 1.914× | +0.01% |
| nussinov | 1.873× | 1.857× | +0.88% | 1.852× | 1.869× | -0.87% |
| atax | 1.481× | 1.544× | -4.09% | 1.722× | 1.689× | +1.96% |
| durbin | 1.500× | 1.512× | -0.83% | 1.733× | 1.750× | -0.94% |
| bicg | 1.416× | 1.472× | -3.81% | 1.473× | 1.540× | -4.38% |
| covariance | 0.939× | 0.968× | -2.99% | 1.277× | 1.295× | -1.40% |
| gemm | 0.822× | 0.846× | -2.82% | 0.976× | 0.981× | -0.49% |
| doitgen | 0.820× | 0.808× | +1.48% | 0.755× | 0.755× | -0.00% |

## Holdout

| Program | Complete previous | Complete current | Speedup | Entry previous | Entry current | Speedup |
|---|---:|---:|---:|---:|---:|---:|
| jacobi-2d | 28.885× | 28.999× | -0.39% | 27.914× | 27.962× | -0.17% |
| lu | 28.013× | 27.916× | +0.35% | 29.612× | 29.603× | +0.03% |
| ludcmp | 24.136× | 23.984× | +0.64% | 28.419× | 28.487× | -0.24% |
| adi | 20.961× | 20.955× | +0.03% | 21.269× | 21.276× | -0.03% |
| heat-3d | 10.489× | 10.426× | +0.61% | 10.388× | 10.430× | -0.40% |
| jacobi-1d | 10.372× | 10.415× | -0.41% | 9.376× | 9.421× | -0.48% |
| floyd-warshall | 7.647× | 7.638× | +0.13% | 8.384× | 8.386× | -0.02% |
| fdtd-2d | 7.567× | 7.550× | +0.23% | 7.578× | 7.554× | +0.32% |
| gemver | 3.801× | 3.895× | -2.41% | 3.678× | 3.644× | +0.95% |
| trmm | 3.419× | 3.541× | -3.45% | 2.589× | 2.552× | +1.44% |
| symm | 2.920× | 2.875× | +1.59% | 2.763× | 2.681× | +3.08% |
| syrk | 2.504× | 2.589× | -3.30% | 2.401× | 2.401× | -0.00% |
| syr2k | 2.572× | 2.557× | +0.60% | 2.505× | 2.451× | +2.18% |
| gesummv | 1.768× | 1.853× | -4.60% | 2.340× | 2.340× | +0.00% |
| trisolv | 1.373× | 1.361× | +0.84% | 2.187× | 2.062× | +6.09% |

External inputs ready. Charge ordinary Mech binding, context, numerical work and reclamation; C uses its published in-place inputs and pays for private arrays, computation and release. Pause both clocks for live-out inspection.

One complete compiled Mech entry after host setup. The heap context and input/output descriptors are ready. The timer includes numerical work and every allocation performed by that entry. Compare with the pinned C kernel after declared buffers are prepared.

## Direct-output measurements

Mech direct-output entry with bound inputs and a caller-visible destination. Charge current geometry checks, compiler-selected scratch and all numerical work. C uses its published kernel with externally declared arrays ready.

| Program | Previous Mech/C | Current Mech/C | Speedup |
|---|---:|---:|---:|
| 3mm | 1.350× | 1.358× | -0.60% |
| doitgen | 0.649× | 0.669× | -3.01% |
| gemm | 0.655× | 0.660× | -0.74% |
