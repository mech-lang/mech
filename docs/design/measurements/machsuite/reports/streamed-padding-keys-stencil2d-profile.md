# Stencil 2D instruction profiles

Published compiler `884206a66c` on draft PR #1020, running MachSuite inputs on Apple M3.
The generated helper bytes matched the archived timed Mech binaries and the Clang function bytes matched the timed C binary.
The profiling workers were relinked at separate locations and sampled at two periods. Counts describe the warm compiled-entry execution.

| Size | Published Mech/C entry | Sample period | Mech samples | Scan and packing | Main three-row loop | Entire helper |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small | 2.257× | 173 | 1787 | 428 (24.0%) | 940 (52.6%) | 1716 (96.0%) |
| Small | 2.257× | 277 | 1173 | 317 (27.0%) | 566 (48.3%) | 1128 (96.2%) |
| Stock | 2.452× | 173 | 2226 | 665 (29.9%) | 1279 (57.5%) | 2170 (97.5%) |
| Stock | 2.452× | 277 | 1361 | 404 (29.7%) | 767 (56.4%) | 1312 (96.4%) |
| Large | 1.548× | 173 | 3572 | 1086 (30.4%) | 2243 (62.8%) | 3517 (98.5%) |
| Large | 1.548× | 277 | 2142 | 605 (28.2%) | 1393 (65.0%) | 2110 (98.5%) |

The scan checks the signed input magnitude while it builds the packed input bank. The main loop uses that bank for the window products and widens its result when it writes the Mech output.
The stock scan accounts for about 30% of warm entry samples. The main window loop accounts for about 56–58%.
The recorded C stencil accesses 32-bit input and result cells directly. Its calculation and the Mech check-and-pack stage are separate costs.
The scopes and sample counts support diagnosing packing and the main arithmetic separately in the next compiler experiment.
