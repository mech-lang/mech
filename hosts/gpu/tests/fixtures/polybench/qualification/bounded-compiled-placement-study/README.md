# Compiler Object placement controls

This diagnostic uses the recorded Gram–Schmidt Q seed-copy and 3mm merged packed-fringe Objects. The two compiler variants and their strict C controls were frozen before timing. Each result pools two independent 24-block, balanced comparisons per boundary, including controls that compare one executable against itself.

The controlled relinks hold Object bytes, arithmetic instructions, relative backward-branch offsets, observed stack instructions, the host main address and the linked constant-section contents fixed within each arm. A compensated link-order anchor moves the protected code group 128 bytes between placements. The reports record both function and loop addresses. A preliminary 32-byte displacement failed the alignment check and was never timed.

The ordinary 3mm candidate regressed on compiled entry. At the second controlled placement its entry improved, and its complete call regressed. Moving the same 3mm candidate Object between the two controlled placements improved compiled entry by 51.14%. Moving the same Gram–Schmidt baseline Object improved compiled entry by 41.72% and slowed the complete call. The identical-worker intervals included zero at both boundaries for both programs.

The measurements establish an interaction between linked placement and the numerical schedule. The selected compiler keeps the ordinary schedules because neither candidate has a repeatable win under the production link. This host lacks the Instruments command-line tool and its system sampling utility requires administrator access. These measurements do not identify a particular hardware bottleneck.

| Program | Comparison | Boundary | Previous Mech/C | Current Mech/C | Speedup | 95% interval |
|---|---|---|---:|---:|---:|---:|
| Gram–Schmidt | Ordinary link | Complete call | 1.935× | 1.967× | -1.62% | -6.69% to +4.13% |
| Gram–Schmidt | Ordinary link | Compiled entry | 1.585× | 1.724× | -8.05% | -11.81% to -3.11% |
| Gram–Schmidt | First matched placement | Complete call | 1.919× | 1.750× | +9.63% | +2.20% to +17.01% |
| Gram–Schmidt | First matched placement | Compiled entry | 2.671× | 1.625× | +64.33% | +56.24% to +71.91% |
| Gram–Schmidt | Second matched placement | Complete call | 2.218× | 1.819× | +21.96% | +14.87% to +31.07% |
| Gram–Schmidt | Second matched placement | Compiled entry | 1.861× | 1.559× | +19.36% | +10.78% to +25.24% |
| Gram–Schmidt | Identical ordinary worker | Complete call | 1.843× | 1.896× | -2.82% | -7.04% to +2.36% |
| Gram–Schmidt | Identical ordinary worker | Compiled entry | 1.609× | 1.647× | -2.31% | -5.32% to +4.07% |
| Gram–Schmidt | Baseline Object moved | Complete call | 1.882× | 2.289× | -17.81% | -25.27% to -11.80% |
| Gram–Schmidt | Baseline Object moved | Compiled entry | 2.645× | 1.866× | +41.72% | +36.91% to +47.76% |
| Gram–Schmidt | Candidate Object moved | Complete call | 1.855× | 1.770× | +4.79% | -1.31% to +11.53% |
| Gram–Schmidt | Candidate Object moved | Compiled entry | 1.592× | 1.503× | +5.95% | +1.02% to +12.90% |
| 3mm | Ordinary link | Complete call | 0.975× | 0.997× | -2.17% | -10.39% to +4.27% |
| 3mm | Ordinary link | Compiled entry | 1.800× | 2.697× | -33.27% | -37.49% to -30.61% |
| 3mm | First matched placement | Complete call | 1.434× | 1.317× | +8.85% | +3.69% to +37.54% |
| 3mm | First matched placement | Compiled entry | 1.719× | 2.036× | -15.58% | -34.76% to +0.20% |
| 3mm | Second matched placement | Complete call | 0.974× | 1.232× | -20.91% | -25.55% to -16.87% |
| 3mm | Second matched placement | Compiled entry | 1.805× | 1.399× | +29.06% | +20.99% to +39.38% |
| 3mm | Identical ordinary worker | Complete call | 0.975× | 0.934× | +4.33% | -5.21% to +14.81% |
| 3mm | Identical ordinary worker | Compiled entry | 2.557× | 2.581× | -0.91% | -8.14% to +23.21% |
| 3mm | Baseline Object moved | Complete call | 1.456× | 1.011× | +43.95% | +35.11% to +77.54% |
| 3mm | Baseline Object moved | Compiled entry | 1.754× | 1.749× | +0.28% | -4.15% to +5.28% |
| 3mm | Candidate Object moved | Complete call | 1.334× | 1.248× | +6.91% | +2.71% to +11.43% |
| 3mm | Candidate Object moved | Compiled entry | 1.963× | 1.299× | +51.14% | +28.57% to +77.50% |

The Object, linked-worker, raw observation and per-process archives are keyed by their frozen hashes. [Apple’s CPU counter documentation](https://developer.apple.com/documentation/xcode/addressing-cpu-bottlenecks)
