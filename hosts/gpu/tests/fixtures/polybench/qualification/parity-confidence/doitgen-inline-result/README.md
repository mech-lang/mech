# Doitgen dense product and inline result storage

The fixed dense product loads two neighboring reduction terms from each
input row and interleaves matching terms across the SIMD row pair. An
odd term uses the ordinary strided load. Each output still adds rounded
F64 products in the original order, including the initial addition to +0.

The compiler selects an 8 KiB inline result tier for a proved single
dense product that fully overwrites a result larger than the 4 KiB tier.
The compact runtime retains its checked owned allocation for occupied or
bounded storage. On Doitgen the ordinary call still accounts for one
7,680 B result, and the system allocation count moves from one to zero.
Both source forms agree with the checked output.

The reached four-row loop goes from 783 to 715 instructions per group.
The 24 half-lane loads disappear and the stack memory instructions in the
loop move from 26 to 5. Both versions execute 288 SIMD multiplies and 288
ordered SIMD additions per group.

## Ordinary release links

| Boundary | 2d6cf80 | Candidate | Candidate 95% interval |
| --- | ---: | ---: | ---: |
| compiled entry / naive LLVM | 0.746× | 0.605× | 0.582×–0.659× |
| complete call / strict C | 0.832× | 0.458× | 0.445×–0.476× |

The complete call is 0.691× the time of the
compiler before the dense-product regression with a 95% interval of
0.655×–0.722×. The ordinary comparison uses 120
matched entry blocks and 144 matched complete-call blocks. The naive LLVM
and strict C executables are the frozen references.

## Placement-controlled links

Each layout reserves equally sized slots at fixed linked addresses for
the ordinary entry and the numerical kernel. The host uses the same
runtime configuration for all arms. The harness verifies every other
byte of linked text, the entry and kernel addresses, and the runtime
within-page address of the kernel. Each boundary uses 48 matched blocks
per layout. The combined result gives equal weight to the three layout
ratios. The bootstrap resamples matched blocks within each layout.

| Linked arithmetic address | Current entry / LLVM | Candidate entry / LLVM | Current complete / C | Candidate complete / C |
| --- | ---: | ---: | ---: | ---: |
| 0x100038d00 | 0.721× | 0.557× | 0.619× | 0.481× |
| 0x10003c780 | 0.871× | 0.597× | 0.693× | 0.524× |
| 0x10003c200 | 1.008× | 0.648× | 0.726× | 0.561× |
| Combined | 0.859× | 0.599× | 0.678× | 0.521× |

The combined candidate intervals are 0.566×–0.618× for
compiled entry and 0.501×–0.537× for complete call.
The candidate improves both boundaries at every matched layout.

The 29 other native Objects and all 30 checked program images match the
predecessor byte for byte. An independently specialized 8×9 by 9×8
product verifies paired terms followed by an odd tail. The witness also
covers signed zeros, nonfinite values, dynamic shapes, and direct-output
refusals. The 43 standalone compact-runtime tests passed with the larger
inline tier, including disjoint loans, occupied storage, and release.

The receipts archive includes the measurement plans, sample rows, verified
placements, qualification evidence, and the scripts used to construct the
matched layouts. The selected Object SHA-256 is `fd9ac948de522c4ba7e8231e1e4418576c135d5a1edaf1d5c6a3133052853b11`.
