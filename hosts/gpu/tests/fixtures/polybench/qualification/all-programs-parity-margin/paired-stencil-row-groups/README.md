# PolyBench short rectangular row grouping

Compiler source retained on PR #1001 is `d2e5a57c447166c8d1f5650271761abda6eb256b`. The thin host, complete-call and compiled-entry clocks, program inputs and strict C binaries are unchanged.

The optimizer groups consecutive rows only when an immutable input row already carries across the loop and the admitted row extent divides into complete groups. The carry between the two rows stays in SSA and uses the same reached input words. AArch64 uses the already placed base when either a scaled unsigned or an unscaled signed displacement represents the access. Every cell keeps the same arithmetic, source operands and publication checks. A shape with a fringe stays on the established row loop.

| Jacobi 2D row loops | Rows per group | Continuing instructions per group | Reached vector copies per call | Reached row-loop instructions per call |
| --- | ---: | ---: | ---: | ---: |
| Previous | 1 | 147/147 | 15,120 | 164,040 |
| Paired rows | 2 | 285/285 | 0 | 159,600 |
| Paired rows with shared addresses | 2 | 287/287 | 0 | 160,720 |
| Paired rows with signed offsets | 2 | 262/262 | 0 | 146,720 |

The work counts cover the two reached row loops, including the shorter last row in each original sweep. The scope excludes border staging, admission and publication. The grouped loops retain the original SIMD operation counts and have no stack accesses in their reached bodies. [Executed work](row-loop-work.json)

All 30 programs produced identical output bits in original and decoded form. Four independent rectangular shapes matched a scalar recurrence and the published compiler across skipped and repeated sweeps, invalid shapes, nonfinite inputs, signed zero and bounded allocation. [Qualification](qualification.json)

| Target | Measurement | Previous Mech/C | Current Mech/C | Speedup |
| --- | --- | ---: | ---: | ---: |
| 2mm | column-lane producer, complete call | 0.85939× | 0.85419× | +0.61% |
| 2mm | column-lane producer, compiled entry | 1.03469× | 1.05262× | -1.70% |
| jacobi-2d | paired rows, complete call | 0.99683× | 0.97948× | +1.77% |
| jacobi-2d | paired rows, compiled entry | 0.89066× | 0.87284× | +2.04% |
| jacobi-2d | paired rows with shared addresses, complete call | 0.98775× | 0.95970× | +2.92% |
| jacobi-2d | paired rows with shared addresses, compiled entry | 0.89056× | 0.88050× | +1.14% |
| jacobi-2d | paired rows with signed offsets, complete call | 0.97748× | 0.95887× | +1.94% |
| jacobi-2d | paired rows with signed offsets, compiled entry | 0.88195× | 0.85955× | +2.61% |
| jacobi-2d | full suite, complete call | 0.99335× | 0.97302× | +2.09% |
| jacobi-2d | full suite, compiled entry | 0.88104× | 0.87179× | +1.06% |

The 2mm trial removes the dependent lane fill in the producer. Its independent row factors require two broadcast instructions after their scalar loads. The compiler also interleaves the completed producer outputs for its consumer. The published 2mm schedule remains in use after the compiled-entry loss.

| Boundary | Previous Mech/C | Current Mech/C | Speedup | Previous wins | Current wins |
| --- | ---: | ---: | ---: | ---: | ---: |
| Complete call | 0.80436× | 0.80014× | +0.53% | 30/30 | 30/30 |
| Compiled entry | 0.83163× | 0.82940× | +0.27% | 29/30 | 30/30 |

The matched-block 95% speedup interval for Jacobi 2D is +0.68% to +4.11% for complete calls and -0.28% to +2.48% for compiled entry. The compiled-entry interval includes zero. The 2mm compiled-entry ratio has the smallest margin and its interval is 0.9499× to 1.0244×. [Intervals](confidence.json)

Every unchanged worker in this comparison used the same physical executable for both arms. Each case has the same strict C control across arms. The individual per-sweep ratios and identities are in the receipts.

| Benchmark | Previous complete | Current complete | Speedup | Previous entry | Current entry | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| jacobi-2d | 0.99335× | 0.97302× | +2.09% | 0.88104× | 0.87179× | +1.06% |
| fdtd-2d | 0.95502× | 0.95358× | +0.15% | 0.92169× | 0.93022× | -0.92% |
| gramschmidt | 0.95813× | 0.95118× | +0.73% | 0.95481× | 0.96201× | -0.75% |
| cholesky | 0.94073× | 0.94245× | -0.18% | 0.85093× | 0.84457× | +0.75% |
| floyd-warshall | 0.94233× | 0.93861× | +0.40% | 0.94676× | 0.95139× | -0.49% |
| mvt | 0.97884× | 0.93847× | +4.30% | 0.75964× | 0.72586× | +4.65% |
| durbin | 0.96695× | 0.93580× | +3.33% | 0.93627× | 0.95531× | -1.99% |
| deriche | 0.93332× | 0.93177× | +0.17% | 0.92017× | 0.92188× | -0.19% |
| seidel-2d | 0.93208× | 0.93122× | +0.09% | 0.92700× | 0.92585× | +0.12% |
| gemver | 0.93431× | 0.93028× | +0.43% | 0.80826× | 0.80592× | +0.29% |
| adi | 0.91915× | 0.91681× | +0.25% | 0.91255× | 0.91590× | -0.36% |
| nussinov | 0.89265× | 0.88094× | +1.33% | 0.83586× | 0.84717× | -1.34% |
| heat-3d | 0.86802× | 0.86864× | -0.07% | 0.82769× | 0.82291× | +0.58% |
| 2mm | 0.85263× | 0.86654× | -1.61% | 1.00189× | 0.99397× | +0.80% |
| symm | 0.88372× | 0.85487× | +3.38% | 0.84545× | 0.83142× | +1.69% |
| correlation | 0.84637× | 0.84977× | -0.40% | 0.95221× | 0.92760× | +2.65% |
| ludcmp | 0.83488× | 0.83566× | -0.09% | 0.93098× | 0.93407× | -0.33% |
| jacobi-1d | 0.74662× | 0.76271× | -2.11% | 0.86033× | 0.85512× | +0.61% |
| 3mm | 0.76234× | 0.75918× | +0.42% | 0.93791× | 0.95570× | -1.86% |
| trisolv | 0.74394× | 0.73629× | +1.04% | 0.90566× | 0.92566× | -2.16% |
| trmm | 0.70833× | 0.70290× | +0.77% | 0.60330× | 0.60875× | -0.90% |
| syr2k | 0.72315× | 0.69569× | +3.95% | 0.82616× | 0.83031× | -0.50% |
| lu | 0.69818× | 0.69278× | +0.78% | 0.68788× | 0.68986× | -0.29% |
| gesummv | 0.68849× | 0.68622× | +0.33% | 0.83293× | 0.84589× | -1.53% |
| atax | 0.68764× | 0.68528× | +0.35% | 0.86095× | 0.83019× | +3.71% |
| gemm | 0.66062× | 0.66475× | -0.62% | 0.60166× | 0.61068× | -1.48% |
| syrk | 0.66436× | 0.66011× | +0.64% | 0.75404× | 0.74857× | +0.73% |
| doitgen | 0.63722× | 0.64195× | -0.74% | 0.64424× | 0.64685× | -0.40% |
| covariance | 0.58796× | 0.59475× | -1.14% | 0.81880× | 0.80876× | +1.24% |
| bicg | 0.52591× | 0.53536× | -1.77% | 0.63458× | 0.60366× | +5.12% |

Run `python3 ../verify.py .` to verify the archived timing ratios and hashes.
