# Short CRS segment dispatch preflight

The compiled short cases use straight-line ordered arithmetic. Their length dispatch and separate paths add substantial work. The native phase alone was checked from the machine instructions and the frozen offsets.

| Size | Executed instructions | Branches |
| --- | ---: | ---: |
| small | 8,828 → 11,906 | 1,472 → 2,617 |
| stock | 19,954 → 26,977 | 3,159 → 5,622 |
| large | 39,900 → 53,948 | 6,319 → 11,245 |

Passed all 30 original and decoded qualifications, 1,356 linked checks, and 631 focused tests.
Closed at preflight. No benchmark timing was collected and no holdout was opened.
